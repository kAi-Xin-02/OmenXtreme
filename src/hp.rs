use anyhow::{Context, Result, ensure};
use std::{fs, os::windows::process::CommandExt, path::PathBuf, process::Command};
use windows_sys::Win32::System::Power::*;
use wmi::{Variant, WMIConnection};
pub const MODES: [&str; 4] = ["Eco", "Balanced", "Performance", "Ultra"];
pub fn data(name: &str) -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
        .join("VictusControl")
        .join(name)
}
pub fn power() -> (bool, u8) {
    let mut p = unsafe { std::mem::zeroed::<SYSTEM_POWER_STATUS>() };
    unsafe { GetSystemPowerStatus(&mut p) };
    (p.ACLineStatus == 1, p.BatteryLifePercent)
}
fn plan(i: usize) -> String {
    format!("5a278bd0-eae1-4946-bcb0-042ed870a30{}", i + 1)
}
fn cfg(args: &[&str]) -> Result<String> {
    let result = Command::new(r"C:\Windows\System32\powercfg.exe")
        .args(args)
        .creation_flags(0x08000000)
        .output()?;
    ensure!(result.status.success(), "Windows refused {}", args[0]);
    Ok(String::from_utf8_lossy(&result.stdout).into_owned())
}
fn valid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, c)| {
            if [8, 13, 18, 23].contains(&i) {
                c == b'-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
}
fn active() -> Result<String> {
    cfg(&["/getactivescheme"])?
        .split_whitespace()
        .find(|s| valid(s))
        .map(str::to_lowercase)
        .context("Cannot read Windows power plan")
}
pub fn current() -> Option<usize> {
    let id = active().ok()?;
    (0..4).find(|&i| plan(i) == id)
}
fn saver_state() -> Result<u32> {
    use windows_sys::Win32::System::Registry::*;
    let mut value = 0u32;
    let mut size = 4;
    let result = unsafe {
        RegGetValueA(
            HKEY_LOCAL_MACHINE,
            c"SYSTEM\\CurrentControlSet\\Control\\Power".as_ptr().cast(),
            c"EnergySaverState".as_ptr().cast(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            (&mut value as *mut u32).cast(),
            &mut size,
        )
    };
    ensure!(result == 0, "Cannot read Windows Energy Saver");
    Ok(value)
}

fn energy_saver(enabled: bool) -> Result<()> {
    let value: u32 = if enabled { 1 } else { 2 };
    if saver_state()? == value {
        return Ok(());
    }
    type Publish = unsafe extern "system" fn(u64, *const (), *const u32, u32, *const ()) -> i32;
    let status = unsafe {
        let library = libloading::Library::new(r"C:\Windows\System32\ntdll.dll")?;
        let publish = library.get::<Publish>(b"RtlPublishWnfStateData\0")?;
        publish(
            0x41C6013DA3BC3075,
            std::ptr::null(),
            &value,
            4,
            std::ptr::null(),
        )
    };
    ensure!(status == 0, "Windows refused Energy Saver");
    for _ in 0..20 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        if saver_state()? == value {
            return Ok(());
        }
    }
    anyhow::bail!("Energy Saver switch unconfirmed")
}

fn overlay_limits() -> Result<[u32; 2]> {
    let result = cfg(&["/qh", "OVERLAY_SCHEME_MIN", "SUB_PROCESSOR", "PROCFREQMAX"])?;
    let mut lines = result.lines().rev().filter(|line| !line.trim().is_empty());
    let mut read = || {
        let hex = lines
            .next()?
            .split_whitespace()
            .last()?
            .strip_prefix("0x")?;
        u32::from_str_radix(hex, 16).ok()
    };
    let dc = read().context("Cannot read DC overlay frequency")?;
    let ac = read().context("Cannot read AC overlay frequency")?;
    Ok([ac, dc])
}

fn adjust_overlay(eco: bool) -> Result<()> {
    let path = data("eco-overlay.json");
    if !eco && !path.exists() {
        return Ok(());
    }
    let current = overlay_limits()?;
    let saved: [u32; 2] = if path.exists() {
        serde_json::from_slice(&fs::read(&path)?)?
    } else {
        fs::write(&path, serde_json::to_vec(&current)?)?;
        current
    };
    let mut target = current;
    for (index, flag) in ["/setacvalueindex", "/setdcvalueindex"].iter().enumerate() {
        let original = saved[index];
        if eco && (current[index] == 0 || current[index] > 2000) {
            target[index] = 2000;
        } else if !eco && current[index] == 2000 {
            target[index] = original;
        }
        if target[index] != current[index] {
            cfg(&[
                flag,
                "OVERLAY_SCHEME_MIN",
                "SUB_PROCESSOR",
                "PROCFREQMAX",
                &target[index].to_string(),
            ])?;
        }
    }
    ensure!(overlay_limits()? == target, "Power overlay readback failed");
    if !eco {
        fs::remove_file(path)?;
    }
    Ok(())
}

pub fn sync_saver(mode: Option<usize>) -> Result<()> {
    if let Some(i) = mode {
        adjust_overlay(i == 0)?;
        energy_saver(i == 0)?;
    } else if data("eco-overlay.json").exists() {
        adjust_overlay(false)?;
        energy_saver(false)?;
    }
    Ok(())
}

fn prepare(i: usize) -> Result<String> {
    let id = plan(i);
    let name = format!("Victus Control - {}", MODES[i]);
    let old = active()?;
    let saved = data("previous-power-plan.txt");
    if !saved.exists() && !(0..4).any(|j| plan(j) == old) {
        fs::write(saved, old)?;
    }
    let list = cfg(&["/list"])?;
    if let Some(line) = list.lines().find(|line| line.contains(&id)) {
        ensure!(
            line.contains(&format!("({name})")),
            "Plan ID already in use"
        );
    } else {
        cfg(&[
            "/duplicatescheme",
            "381b4222-f694-41f0-9685-ff5bb260df2e",
            &id,
        ])?;
        cfg(&["/changename", &id, &name])?;
    }
    for arg in ["/setacvalueindex", "/setdcvalueindex"] {
        cfg(&[arg, &id, "SUB_PROCESSOR", "PROCTHROTTLEMIN", "5"])?;
        cfg(&[arg, &id, "SUB_PROCESSOR", "PROCTHROTTLEMAX", "100"])?;
        cfg(&[
            arg,
            &id,
            "SUB_ENERGYSAVER",
            "ESBATTTHRESHOLD",
            if i == 0 { "100" } else { "0" },
        ])?;
    }
    if i == 0 {
        for setting in ["/setacvalueindex", "/setdcvalueindex"] {
            cfg(&[setting, &id, "SUB_PROCESSOR", "PERFBOOSTMODE", "0"])?;
            cfg(&[setting, &id, "SUB_ENERGYSAVER", "ESPOLICY", "1"])?;
            for key in ["PROCFREQMAX", "PROCFREQMAX1"] {
                cfg(&[setting, &id, "SUB_PROCESSOR", key, "2000"])?;
            }
        }
        for profile in [
            "PROFILE_CONSTRAINED",
            "PROFILE_BACKGROUND",
            "PROFILE_ECO",
            "PROFILE_MULTIMEDIA",
            "PROFILE_GAMEMODE",
            "PROFILE_LOWLATENCY",
        ] {
            for setting in ["/setacprofileindex", "/setdcprofileindex"] {
                cfg(&[setting, &id, profile, "PROCFREQMAX", "2000"])?;
            }
        }
    }
    Ok(id)
}
fn first(c: &WMIConnection, q: &str) -> Result<wmi::IWbemClassWrapper> {
    Ok(c.exec_query(q)?.next().context("HP device unavailable")??)
}

use crate::zones::*;
pub struct Hp {
    interface: Option<(WMIConnection, String)>,
    policy: Option<crate::policy::Policy>,
    ec: bool,
    original: Option<(Vec<u8>, u8)>,
    count: usize,
    lit: bool,
    dirty: bool,
}
impl Hp {
    pub fn connect() -> Result<Self> {
        let c = WMIConnection::new()?;
        let Variant::String(maker) = first(&c, "SELECT Manufacturer FROM Win32_ComputerSystem")?
            .get_property("Manufacturer")?
        else {
            anyhow::bail!("Manufacturer unavailable")
        };
        ensure!(
            matches!(
                maker.trim().to_ascii_lowercase().as_str(),
                "hp" | "hewlett-packard" | "hp inc." | "hewlett packard"
            ),
            "Monitoring only on non-HP systems"
        );
        let info = crate::system::detect();
        let model = info.model.to_lowercase();
        let gaming = crate::policy::gaming_laptop(&model);
        let board = info.board.to_ascii_uppercase();
        let interface = if gaming {
            WMIConnection::with_namespace_path(r"ROOT\WMI")
                .ok()
                .and_then(|c| {
                    let path = first(&c, "SELECT * FROM hpqBIntM").ok()?.path().ok()?;
                    Some((c, path))
                })
        } else {
            None
        };
        let mut hp = Self {
            interface,
            policy: None,
            ec: board == "8E5F" && model.contains("15-fb3"),
            original: None,
            count: 0,
            lit: false,
            dirty: false,
        };
        if hp.interface.is_some() {
            hp.policy = hp.thermal_policy(&board, &model).ok();
            if hp.thermal() && !matches!((hp.max(),hp.max()),(Ok(a),Ok(b)) if a==b) {
                hp.policy = None;
            }
            if let Ok((table, brightness, count)) = hp.backup() {
                hp.original = Some((table, brightness));
                hp.count = count;
            }
        }
        Ok(hp)
    }
    pub fn thermal(&self) -> bool {
        self.policy.is_some()
    }

    pub fn ec(&self) -> bool {
        self.ec && self.thermal()
    }
    pub fn gaming(&self) -> bool {
        self.interface.is_some()
    }
    pub fn diagnostic(&self) -> String {
        let policy = self
            .policy
            .map(|p| format!("{p:?}"))
            .unwrap_or_else(|| "Windows only".into());
        format!(
            "Thermal policy: {policy}  |  RGB zones: {}  |  EC sensor: {}",
            self.count,
            if self.ec() { "enabled" } else { "disabled" }
        )
    }
    pub fn temperature(&self, index: u8) -> Option<u8> {
        if !self.gaming() || !matches!(index, 1 | 2) {
            return None;
        }
        let t = self.call(0x23, &[index, 0, 0, 0], 4).ok()?[0];
        (1..110).contains(&t).then_some(t)
    }
    fn thermal_policy(&self, board: &str, model: &str) -> Result<crate::policy::Policy> {
        let a = self.call(0x28, &[], 128)?;
        let b = self.call(0x28, &[], 128)?;
        crate::policy::Policy::detect(board, model, &a, &b).context("No matching HP profile")
    }
    fn backup(&self) -> Result<(Vec<u8>, u8, usize)> {
        let kind = self.call(0x2b, &[0], 4)?[0];
        let count = zone_count(kind).context("Unsupported keyboard")?;
        ensure!(
            self.call(0x2b, &[0], 4)?[0] == kind,
            "Unstable keyboard type"
        );
        let brightness = self.call(4, &[0], 4)?[0];
        ensure!(matches!(brightness, 0x64 | 0xe4), "Unknown backlight state");
        let colors = self.call(2, &[0; 4], 128)?;
        ensure!(
            colors[0] == 3 && colors == self.call(2, &[0; 4], 128)?,
            "Unstable colour table"
        );
        Ok((colors, brightness, count))
    }
    pub fn zones(&self) -> Option<Palette> {
        self.original
            .as_ref()
            .filter(|_| self.count == 4)
            .map(|(table, _)| decode(table))
    }
    fn call(&self, kind: u32, bytes: &[u8], size: usize) -> Result<Vec<u8>> {
        let (con, path) = self.interface.as_ref().context("No HP WMI interface")?;
        let input = con.get_object("hpqBDataIn")?.spawn_instance()?;
        let array = |v: &[u8]| Variant::Array(v.iter().copied().map(Variant::UI1).collect());
        input.put_property("Sign", array(b"SECU"))?;
        input.put_property(
            "Command",
            Variant::I4(if kind <= 5 { 0x20009 } else { 0x20008 }),
        )?;
        input.put_property("CommandType", Variant::I4(kind as i32))?;
        input.put_property("Size", Variant::I4(bytes.len() as i32))?;
        if !bytes.is_empty() {
            input.put_property("hpqBData", array(bytes))?;
        }
        let method = format!("hpqBIOSInt{size}");
        let args = con
            .get_object("hpqBIntM")?
            .get_method(&method)?
            .context("Missing HP method")?
            .spawn_instance()?;
        args.put_property("InData", Variant::Object(input))?;
        let output = con
            .exec_method(path, &method, Some(&args))?
            .context("No firmware reply")?;
        let Variant::Object(obj) = output.get_property("OutData")? else {
            anyhow::bail!("Missing BIOS response")
        };
        let code: u32 = obj.get_property("rwReturnCode")?.try_into()?;
        ensure!(code == 0, "Firmware refused command {kind:x} ({code})");
        if size == 0 {
            return Ok(vec![]);
        }
        let data: Vec<u8> = obj.get_property("Data")?.try_into()?;
        ensure!(data.len() == size, "Incomplete BIOS reply");
        Ok(data)
    }
    pub fn is_off(&self) -> bool {
        self.original.as_ref().is_some_and(|(_, v)| *v == 0x64)
    }
    pub fn rgb(&self) -> Option<[u8; 3]> {
        self.original.as_ref().map(|(t, _)| [t[25], t[26], t[27]])
    }
    pub fn max(&self) -> Result<bool> {
        ensure!(self.thermal(), "No fan control");
        let v = self.call(0x26, &[0; 4], 4)?[0];
        ensure!(v <= 1, "Invalid fan state");
        Ok(v == 1)
    }
    fn firmware(&self, i: usize) -> Result<()> {
        let policy = self.policy.context("Unknown fan protocol")?.command(i);
        self.call(0x27, &[0; 4], 0)?;
        self.call(0x1a, &[255, policy, 0, 0], 0)?;
        if i == 3 {
            self.call(0x27, &[1, 0, 0, 0], 0)?;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        ensure!(self.max()? == (i == 3), "Cooling mode unconfirmed");
        Ok(())
    }
    pub fn apply(&self, i: usize) -> Result<()> {
        ensure!(i < 2 || power().0, "Connect AC power first");
        ensure!(
            self.thermal() || i < 2,
            "Performance and Ultra require verified HP firmware"
        );
        let previous_id = active()?;
        let previous = (0..4).find(|&j| plan(j) == previous_id);
        let id = prepare(i)?;
        ensure!(i < 2 || power().0, "Connect AC power first");
        if self.thermal() {
            fs::write(data("firmware-changed.txt"), "rust")?;
            if let Err(e) = self.firmware(i) {
                let _ = self.firmware(1);
                return Err(e);
            }
        }
        if let Err(e) = adjust_overlay(i == 0)
            .and_then(|_| cfg(&["/setactive", &id]))
            .and_then(|_| active())
            .and_then(|v| {
                ensure!(v == id, "Power plan unconfirmed");
                energy_saver(i == 0)
            })
        {
            let _ = cfg(&["/setactive", &previous_id]);
            let _ = sync_saver(previous);
            if self.thermal() {
                let _ = self.firmware(1);
            }
            return Err(e);
        }
        Ok(())
    }
    pub fn light(&mut self, colors: Palette) -> Result<()> {
        let (table, _) = self.original.as_ref().context("RGB unavailable")?;
        self.dirty = true;
        if colors[..self.count].iter().all(|c| *c == [0; 3]) {
            self.call(5, &[0x64], 4)?;
            self.lit = false;
            return Ok(());
        }
        if !self.lit {
            self.call(5, &[0xe4], 4)?;
            self.lit = true;
        }
        let payload = encode(table, colors, self.count);

        self.call(3, &payload, 128)?;
        ensure!(
            decode(&self.call(2, &[0; 4], 128)?)[..self.count] == colors[..self.count],
            "Keyboard readback mismatch"
        );
        Ok(())
    }
    pub fn reset(&mut self) -> Result<()> {
        if self.dirty {
            let (table, b) = self
                .original
                .as_ref()
                .context("Missing original lighting")?;
            self.call(3, table, 128)?;
            self.call(5, &[*b], 4)?;
            self.dirty = false;
            self.lit = false;
        }
        Ok(())
    }
    pub fn restore(&mut self) -> Result<()> {
        self.reset()?;
        let marker = data("firmware-changed.txt");
        if self.thermal() && marker.exists() {
            self.firmware(1)?;
            fs::remove_file(marker)?;
        }
        sync_saver(None)?;
        let saved = data("previous-power-plan.txt");
        if saved.exists() {
            let id = fs::read_to_string(&saved)?;
            let id = id.trim();
            ensure!(valid(id), "Invalid recovery plan");
            cfg(&["/setactive", id])?;
            ensure!(active()? == id, "Restore failed");
            fs::remove_file(saved)?;
        }
        Ok(())
    }
}
