#![windows_subsystem = "windows"]
mod background;
mod charge;
mod hp;
mod osd;
mod policy;
mod sensors;
mod system;
mod tray;
mod worker;
mod zones;
use eframe::egui::{self as eg, Color32 as C, ViewportCommand as View, vec2};
use std::{
    sync::mpsc::*,
    time::{Duration, Instant},
};
use worker::*;
mod ivory;
const ICON: &[u8] = include_bytes!("../falcon.rgba");
fn main() -> eframe::Result {
    let _ = std::fs::create_dir_all(hp::data(""));
    let command = std::env::args().nth(1);
    match command.as_deref() {
        Some("--omen-listener") => {
            background::run(false);
            return Ok(());
        }
        Some("--close-dashboard") => {
            tray::signal_dashboard(true);
            return Ok(());
        }
        Some("--dashboard") => {}
        _ => {
            if !tray::existing() {
                background::run(true);
            }
            return Ok(());
        }
    }
    let options = eframe::NativeOptions {
        centered: true,
        viewport: eg::ViewportBuilder::default()
            .with_title("Omen Xtreme")
            .with_inner_size([864., 668.])
            .with_min_inner_size([648., 501.])
            .with_decorations(false)
            .with_max_inner_size([4096., 4096.])
            .with_icon(eg::IconData {
                rgba: ICON.to_vec(),
                width: 256,
                height: 256,
            }),
        ..Default::default()
    };
    eframe::run_native(
        "Omen Xtreme",
        options,
        Box::new(|cc| {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(handle) = cc.window_handle() {
                if let RawWindowHandle::Win32(win) = handle.as_raw() {
                    unsafe {
                        windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
                            win.hwnd.get() as _,
                            33,
                            &2u32 as *const _ as _,
                            4,
                        );
                    }
                }
            }
            Ok(Box::new(App::new(&cc.egui_ctx)))
        }),
    )
}
struct App {
    tx: Sender<Request>,
    updates: Receiver<Update>,
    custom: bool,
    system: system::System,
    previous_level: u8,
    mode: Option<usize>,
    max: Option<bool>,
    history: Vec<[Option<u8>; 2]>,
    ready: bool,
    charge: Option<(u8, u8)>,
    protect_charge: bool,
    sleep_delayed: bool,
    target: u8,
    rgb: bool,
    light: Light,
    preview: zones::Palette,
    thermal: bool,
    selected: Option<usize>,
    status: String,
    diagnostic: String,
    error: bool,
    omen: bool,
    exit: bool,
    details: bool,
    pending: Option<Instant>,
}
impl App {
    fn new(ctx: &eg::Context) -> Self {
        let (tx, updates) = background::dashboard_connection(ctx.clone());
        ivory::setup(ctx);
        Self::connected(tx, updates)
    }
    fn connected(tx: Sender<Request>, updates: Receiver<Update>) -> Self {
        Self {
            tx,
            updates,
            custom: false,
            system: system::detect(),
            previous_level: std::fs::read_to_string(hp::data("brightness.txt"))
                .ok()
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or(100)
                .clamp(1, 100),
            mode: None,
            max: None,
            history: vec![],
            ready: false,
            charge: None,
            protect_charge: charge::protect_sleep(),
            sleep_delayed: false,
            target: 80,
            rgb: false,
            light: Light {
                rgb: [92, 210, 255],
                zones: None,
                level: 100,
                effect: 0,
                period: 24,
            },
            preview: [[47, 66, 86]; 4],
            thermal: false,
            selected: None,
            diagnostic: String::new(),
            status: "Connecting to HP firmware...".into(),
            error: false,
            omen: true,
            exit: false,
            details: false,
            pending: None,
        }
    }
    fn close_dashboard(&mut self, ctx: &eg::Context) {
        if self.pending.is_some() {
            self.send(Request::Light(self.light));
        }
        self.exit = true;
        ctx.send_viewport_cmd(View::Close);
    }
    fn send(&mut self, r: Request) {
        self.error = false;
        self.pending = None;
        if self.tx.send(r).is_err() {
            self.status = "Hardware worker disconnected".into();
            self.error = true;
        }
    }
    fn events(&mut self, ctx: &eg::Context) {
        while let Ok(event) = self.updates.try_recv() {
            let record = !matches!(event, Update::Color(_)) && self.history.len() < 2;
            match event {
                Update::Diagnostic(info) => self.diagnostic = info,
                Update::Ready(color, m, thermal, zones) => {
                    self.thermal = thermal;
                    self.light.zones = zones;
                    self.selected = None;
                    self.ready = true;
                    self.rgb = color.is_some();
                    self.mode = m;
                    if let Some(rgb) = color {
                        self.light.rgb = rgb;
                        self.preview = zones.unwrap_or([rgb; 4]);
                        self.light.level = if self.preview == [[0; 3]; 4] { 0 } else { 100 };
                        self.light.effect = 0;
                    }
                    self.status = if !thermal {
                        "Windows profiles only. HP fan control unavailable."
                    } else if self.rgb {
                        "HP firmware connected"
                    } else {
                        "Keyboard unavailable"
                    }
                    .into();
                    self.error = false;
                }
                Update::Mode(i) => {
                    self.mode = Some(i);
                    self.status = format!("{} applied", hp::MODES[i]);
                }
                Update::Sample(values, max) => {
                    if self.history.len() == 36 {
                        self.history.remove(0);
                    }
                    self.history.push(values);
                    self.max = max;
                }
                Update::Color(rgb) => {
                    self.preview = rgb;
                    self.status = "Lighting applied".into();
                }
                Update::Error(e) => {
                    self.error = true;
                    self.status = if e.contains("80041003") {
                        "Open Omen Xtreme from the Start menu to enable HP access.".into()
                    } else {
                        e
                    };
                }
                Update::ChargeSleep(active) => self.sleep_delayed = active,
                Update::Charge(value) => {
                    self.charge = value;
                    if let Some((stop, start)) = value {
                        self.target = stop;
                        self.status = format!("Charge limit {stop}% · resumes at {start}%");
                    }
                }
                Update::ThermalFallback => {
                    self.mode = Some(1);
                    self.status =
                        "Ultra switched to Balanced. Check temperatures and sensors.".into();
                }
                Update::CloseDashboard => self.close_dashboard(ctx),
                Update::Show => {
                    ctx.send_viewport_cmd(View::Minimized(false));
                    ctx.send_viewport_cmd(View::Focus);
                }
                Update::Lighting(value) => {
                    if self.pending.is_none() {
                        if value.level > 0 {
                            self.previous_level = value.level;
                        }
                        self.light = value;
                    }
                }
                Update::OmenEnabled(enabled) => self.omen = enabled,
                Update::Disconnected => {
                    self.ready = false;
                    self.rgb = false;
                    self.error = true;
                    self.status =
                        "Background controller disconnected. Reopen Omen Xtreme to reconnect."
                            .into();
                }
                Update::Done => {
                    self.exit = true;
                    ctx.send_viewport_cmd(View::Close);
                }
            }
            if record {
                let _ = std::fs::write(
                    hp::data("rust-status.txt"),
                    format!(
                        "{} | {} | {:?} | {:?} | max {:?}",
                        self.status,
                        self.diagnostic,
                        self.mode,
                        self.history.last(),
                        self.max
                    ),
                );
            }
        }
        if self.pending.is_some_and(|t| t.elapsed().as_millis() > 140) {
            self.send(Request::Light(self.light));
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &eg::Context, _: &mut eframe::Frame) {
        self.events(ctx);
        if ctx.input(|i| i.viewport().close_requested()) && !self.exit {
            self.close_dashboard(ctx);
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(if self.pending.is_some() {
            50
        } else {
            1200
        }));
        self.dashboard(ctx);
    }
}
