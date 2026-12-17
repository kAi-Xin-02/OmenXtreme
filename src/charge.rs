use anyhow::{Context, Result, ensure};
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command};
use wmi::{Variant, WMIConnection};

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
    Ok((
        setting(&line, "--stop")?.parse()?,
        setting(&line, "--start")?.parse()?,
    ))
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
