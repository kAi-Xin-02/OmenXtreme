use anyhow::{Context, Result, ensure};
use std::time::{Duration, Instant};
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};
use windows_sys::Win32::System::Power::{
    ES_CONTINUOUS, ES_SYSTEM_REQUIRED, GetSystemPowerStatus, SYSTEM_POWER_STATUS,
    SetThreadExecutionState,
};
use wmi::{Variant, WMIConnection};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Battery {
    Unknown,
    Unplugged,
    Charging(u8),
    Idle(u8),
}

impl Battery {
    fn decode(ac: u8, flags: u8, level: u8) -> Self {
        match (ac, flags, level) {
            (_, 128.., _) | (_, _, 101..) => Self::Unknown,
            (0, _, _) => Self::Unplugged,
            (1, bits, percent) if bits & 8 != 0 => Self::Charging(percent),
            (1, _, percent) => Self::Idle(percent),
            _ => Self::Unknown,
        }
    }

    pub fn read() -> Self {
        let mut p = unsafe { std::mem::zeroed::<SYSTEM_POWER_STATUS>() };
        if unsafe { GetSystemPowerStatus(&mut p) } == 0 {
            return Self::Unknown;
        }
        Self::decode(p.ACLineStatus, p.BatteryFlag, p.BatteryLifePercent)
    }

    pub fn label(self, stop: u8) -> &'static str {
        match self {
            Self::Unknown => "Status unknown",
            Self::Unplugged => "On battery",
            Self::Charging(n) if n > stop => "Charging above cap",
            Self::Charging(_) => "Charging",
            Self::Idle(_) => "Not charging",
        }
    }
}

pub fn protect_sleep() -> bool {
    !matches!(
        std::fs::read_to_string(crate::hp::data("charge-sleep.txt")).as_deref(),
        Ok("off")
    )
}

#[derive(Default)]
pub struct ChargeGuard {
    last_level: Option<(u8, Instant)>,
    active: bool,
}

impl ChargeGuard {
    fn required(&mut self, now: Instant, battery: Battery, stop: Option<u8>) -> bool {
        let level = match (battery, stop) {
            (Battery::Charging(n), Some(limit)) if n <= limit => n,
            _ => {
                self.last_level = None;
                return false;
            }
        };
        let (previous, since) = self.last_level.get_or_insert((level, now));
        if level > *previous {
            *previous = level;
            *since = now;
        }
        now.duration_since(*since) < Duration::from_secs(600)
    }

    pub fn update(&mut self, now: Instant, stop: Option<u8>) -> Result<bool> {
        let required = self.required(now, Battery::read(), stop);
        if required || self.active {
            let flags = if required {
                ES_CONTINUOUS | ES_SYSTEM_REQUIRED
            } else {
                ES_CONTINUOUS
            };
            ensure!(
                unsafe { SetThreadExecutionState(flags) } != 0,
                "Windows could not update the charging sleep request"
            );
            self.active = required;
        }
        Ok(self.active)
    }
}

impl Drop for ChargeGuard {
    fn drop(&mut self) {
        if self.active {
            unsafe {
                SetThreadExecutionState(ES_CONTINUOUS);
            }
        }
    }
}

fn command_line() -> Result<String> {
    let wmi = WMIConnection::new()?;
    let service = wmi.exec_query("SELECT PathName FROM Win32_Service WHERE Name='hp-charge-limit-rs' AND State='Running'")?
        .next().context("HP Charge Limit service is stopped or missing")??;
    match service.get_property("PathName")? {
        Variant::String(path) => Ok(path),
        _ => anyhow::bail!("Cannot read charge service configuration"),
    }
}

fn setting<'a>(line: &'a str, key: &str) -> Result<&'a str> {
    line.split_ascii_whitespace()
        .find_map(|word| {
            let (name, value) = word.split_once('=')?;
            (name == key).then_some(value)
        })
        .with_context(|| format!("Charge service is missing {key}"))
}

pub fn current() -> Result<(u8, u8)> {
    let line = command_line()?;
    let stop = setting(&line, "--stop")?.parse()?;
    let start = setting(&line, "--start")?.parse()?;
    ensure!(start < stop && stop <= 100, "Invalid charging thresholds");
    ensure!(
        matches!(setting(&line, "--run-mode")?, "inhibit" | "hold"),
        "Charge limiting is disabled"
    );
    Ok((stop, start))
}

pub fn apply(stop: u8) -> Result<(u8, u8)> {
    ensure!(
        (50..=99).contains(&stop),
        "Select a charge cap from 50 to 99%"
    );
    let line = command_line()?;
    let start = stop - 5;
    let exe = PathBuf::from(std::env::var_os("ProgramFiles").context("Program Files unavailable")?)
        .join("hp-charge-limit-rs")
        .join("hp-charge-limit-rs.exe");
    ensure!(
        line.strip_prefix('"')
            .and_then(|s| s.split_once('"'))
            .map(|(path, _)| PathBuf::from(path))
            == Some(exe.clone()),
        "Unrecognized HP Charge Limit service installation"
    );
    let mut command = Command::new(exe);
    command.args([
        "service",
        "install",
        "--stop",
        &stop.to_string(),
        "--start",
        &start.to_string(),
    ]);
    for key in [
        "--interval",
        "--run-mode",
        "--off-mode",
        "--off-min",
        "--stop-mode",
    ] {
        command.args([key, setting(&line, key)?]);
    }
    let output = command.creation_flags(0x08000000).output()?;
    ensure!(
        output.status.success(),
        "Charge service update failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let limits = current()?;
    ensure!(
        limits == (stop, start),
        "Charge service did not report the requested thresholds"
    );
    Ok(limits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_battery_flags() {
        assert_eq!(Battery::decode(1, 9, 65), Battery::Charging(65));
        assert_eq!(Battery::decode(1, 1, 90), Battery::Idle(90));
        assert_eq!(Battery::decode(0, 8, 20), Battery::Unplugged);
        for (ac, flags, n) in [(1, 255, 90), (1, 128, 90), (255, 8, 60), (1, 8, 255)] {
            assert_eq!(Battery::decode(ac, flags, n), Battery::Unknown);
        }
    }

    #[test]
    fn sleep_only_during_active_charging() {
        let mut guard = ChargeGuard::default();
        let now = Instant::now();
        for state in [
            Battery::Unplugged,
            Battery::Idle(90),
            Battery::Charging(90),
            Battery::Unknown,
        ] {
            assert!(!guard.required(now, state, Some(86)));
        }
        assert!(!guard.required(now, Battery::Charging(51), None));
        assert!(guard.required(now, Battery::Charging(51), Some(86)));
        assert!(guard.required(now, Battery::Charging(86), Some(86)));
        assert!(!guard.required(now, Battery::Idle(86), Some(86)));
        assert_eq!(Battery::Idle(90).label(86), "Not charging");
        assert_eq!(Battery::Charging(90).label(86), "Charging above cap");
    }

    #[test]
    fn stalled_reading_releases_sleep() {
        let mut guard = ChargeGuard::default();
        let now = Instant::now();
        let later = now + Duration::from_secs(601);
        assert!(guard.required(now, Battery::Charging(50), Some(86)));
        assert!(!guard.required(later, Battery::Charging(50), Some(86)));
        assert!(guard.required(later, Battery::Charging(51), Some(86)));
        assert!(!guard.required(later, Battery::Unplugged, Some(86)));
    }

    #[test]
    #[ignore]
    fn local_charge_readback() {
        let limits = current().unwrap();
        let state = Battery::read();
        println!(
            "Stop {}%, start {}%, Windows {:?}",
            limits.0, limits.1, state
        );
        assert_ne!(state, Battery::Unknown);
    }
}
