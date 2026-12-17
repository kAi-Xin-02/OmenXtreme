use wmi::{Variant, WMIConnection};
pub struct System {
    pub model: String,
    pub board: String,
    pub cpu: String,
    pub gpu: String,
}
pub fn detect() -> System {
    let conn = WMIConnection::new().ok();
    let names = |sql: &str, key: &str| -> Vec<String> {
        let Some(rows) = conn.as_ref().and_then(|c| c.exec_query(sql).ok()) else {
            return vec![];
        };
        rows.flatten()
            .filter_map(|row| match row.get_property(key).ok()? {
                Variant::String(s) if !s.trim().is_empty() => Some(s.trim().to_owned()),
                _ => None,
            })
            .collect()
    };
    let first = |q, k, default: &str| {
        names(q, k)
            .into_iter()
            .next()
            .unwrap_or_else(|| default.into())
    };
    let adapters = names("SELECT Name FROM Win32_VideoController", "Name");
    let gpu = adapters
        .into_iter()
        .max_by_key(|s| {
            let s = s.to_uppercase();
            if s.contains("NVIDIA") {
                4
            } else if s.contains("RADEON RX") || s.contains("INTEL ARC") {
                3
            } else if s.contains("AMD") || s.contains("INTEL") {
                2
            } else {
                0
            }
        })
        .filter(|s| !s.to_lowercase().contains("virtual"))
        .unwrap_or_else(|| "GPU".into());
    System {
        model: first("SELECT Model FROM Win32_ComputerSystem", "Model", "PC"),
        board: first(
            "SELECT Product FROM Win32_BaseBoard",
            "Product",
            "Unknown board",
        ),
        cpu: first("SELECT Name FROM Win32_Processor", "Name", "CPU"),
        gpu,
    }
}
impl System {
    pub fn titles(&self) -> [String; 3] {
        let cpu = self
            .cpu
            .split(" w/")
            .next()
            .unwrap_or(&self.cpu)
            .replace("(R)", "")
            .replace("(TM)", "");
        let gpu = self
            .gpu
            .replace("NVIDIA GeForce ", "")
            .replace(" Laptop GPU", "");
        [cpu.to_uppercase(), gpu.to_uppercase(), "COOLING".into()]
    }
}
