use crate::{hp::*, sensors::*};
use anyhow::{Result, ensure};
use std::{
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Light {
    pub rgb: [u8; 3],
    pub zones: Option<crate::zones::Palette>,
    pub level: u8,
    pub effect: usize,
    pub period: u8,
}
impl Light {
    pub fn palette(self, t: f32) -> crate::zones::Palette {
        let colors = self.zones.unwrap_or([self.rgb; 4]);
        std::array::from_fn(|i| {
            let offset = if self.zones.is_some() && self.effect == 1 {
                i as f32 * self.period as f32 / 4.
            } else {
                0.
            };
            Self {
                rgb: colors[i],
                ..self
            }
            .color(t + offset)
        })
    }
    pub fn color(self, t: f32) -> [u8; 3] {
        let phase = (t / self.period as f32).fract();
        if self.effect == 0 {
            return self
                .rgb
                .map(|v| ((v as u32 * self.level as u32 + 50) / 100) as u8);
        }
        let mut base = self.rgb;
        let mut level = self.level as f32 / 100.;
        if self.effect == 1 {
            let h = phase * 6.;
            let x = (255. * (1. - (h % 2. - 1.).abs())) as u8;
            base = match h as usize {
                0 => [255, x, 0],
                1 => [x, 255, 0],
                2 => [0, 255, x],
                3 => [0, x, 255],
                4 => [x, 0, 255],
                _ => [255, 0, x],
            };
        } else if self.effect == 2 {
            level *= 0.54 + 0.46 * (phase * std::f32::consts::TAU).cos();
        }
        base.map(|v| (v as f32 * level).round() as u8)
    }
}
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Request {
    Mode(usize),
    Light(Light),
    Reset,
    Exit,
    Refresh,
    Charge(u8),
    ChargeSleep(bool),
    Visibility(bool),
    OmenEnabled(bool),
}
#[derive(serde::Serialize, serde::Deserialize)]
pub enum Update {
    Ready(
        Option<[u8; 3]>,
        Option<usize>,
        bool,
        Option<crate::zones::Palette>,
    ),
    Mode(usize),
    Color(crate::zones::Palette),
    Sample([Option<u8>; 2], Option<bool>),
    Error(String),
    Done,
    Charge(Option<(u8, u8)>),
    ChargeSleep(bool),
    Diagnostic(String),
    ThermalFallback,
    Lighting(Light),
    OmenEnabled(bool),
    Show,
    Disconnected,
    CloseDashboard,
}
fn clear() -> Result<()> {
    let c = wmi::WMIConnection::new()?;
    ensure!(
        c.exec_query(
            "SELECT Name FROM Win32_Process WHERE Name='OmenMon.exe' OR Name='OmenCore.exe'"
        )?
        .next()
        .is_none(),
        "Close OmenMon or OmenCore first"
    );
    Ok(())
}
pub fn run(rx: Receiver<Request>, send: impl Fn(Update)) {
    let mut hp: Option<Hp> = None;
    let mut visible = false;
    let mut sensor_session = false;
    let mut effect: Option<Light> = None;
    let mut report_lighting = false;
    let mut start = Instant::now();
    let mut last = start;
    let mut poll = start;
    let mut check = start;
    let mut mode = current();
    let mut on_ac = power().0;
    let mut cpu: Option<Cpu> = None;
    let mut gpu: Option<Gpu> = None;
    let mut guard = crate::charge::ChargeGuard::default();
    let mut guard_active = false;
    let mut protect = crate::charge::protect_sleep();
    let mut limits = None;
    let mut service_check = start;
    let mut guard_check = start;
    let mut request = Some(Request::Refresh);
    loop {
        let now = Instant::now();
        if now >= service_check {
            service_check = now + Duration::from_secs(30);
            if hp.as_ref().is_some_and(Hp::gaming) {
                let current = crate::charge::current().ok();
                if current != limits {
                    limits = current;
                    send(Update::Charge(limits));
                }
            }
        }
        if now >= guard_check {
            guard_check = now + Duration::from_secs(2);
            let stop = limits.filter(|_| protect).map(|(stop, _)| stop);
            match guard.update(now, stop) {
                Ok(active) if active != guard_active => {
                    guard_active = active;
                    send(Update::ChargeSleep(active));
                }
                Err(error) => {
                    guard_check = now + Duration::from_secs(10);
                    send(Update::Error(error.to_string()));
                }
                _ => {}
            }
        }
        let result = (|| -> Result<()> {
            match request.take() {
                Some(Request::Visibility(show)) => {
                    visible = show;
                    poll = now;
                }
                Some(Request::Refresh) => {
                    clear()?;
                    if let Some(h) = hp.as_mut() {
                        effect = None;
                        h.reset()?;
                    }
                    let next = Hp::connect()?;
                    limits = if next.gaming() {
                        crate::charge::current().ok()
                    } else {
                        None
                    };
                    send(Update::Charge(limits));
                    guard_check = now;
                    hp = Some(next);
                    cpu = None;
                    gpu = None;
                    sensor_session = false;
                    mode = current();
                    if let Some(h) = hp.as_ref() {
                        report_ready(h, mode, &send);
                        sync_saver(mode)?;
                    }
                    poll = now;
                }
                Some(Request::Charge(stop)) => {
                    ensure!(hp.as_ref().is_some_and(Hp::gaming), "Unsupported firmware");
                    service_check = now;
                    guard_check = now;
                    limits = Some(crate::charge::apply(stop)?);
                    send(Update::Charge(limits));
                }
                Some(Request::ChargeSleep(enabled)) => {
                    std::fs::write(data("charge-sleep.txt"), if enabled { "on" } else { "off" })?;
                    protect = enabled;
                    guard_check = now;
                }
                Some(Request::Exit) => {
                    if let Some(h) = hp.as_mut() {
                        clear()?;
                        h.restore()?;
                    }
                    effect = None;
                    mode = current();
                    send(Update::Done);
                    return Ok(());
                }
                Some(Request::Mode(i)) => {
                    clear()?;
                    let Some(h) = hp.as_ref() else { return Ok(()) };
                    ensure!(
                        h.thermal() || i < 2,
                        "This model supports Windows profiles only"
                    );
                    ensure!(i < MODES.len(), "Unknown mode");
                    if i == 3 {
                        if !sensor_session {
                            cpu = if h.ec() { Cpu::open() } else { None };
                            gpu = Gpu::open();
                            sensor_session = true;
                        }
                        ensure!(
                            cpu.as_ref()
                                .and_then(Cpu::read)
                                .or_else(|| h.temperature(1))
                                .is_some_and(|t| t < 95)
                                && gpu
                                    .as_ref()
                                    .and_then(Gpu::read)
                                    .or_else(|| h.temperature(2))
                                    .is_some_and(|t| t < 87),
                            "Ultra needs both sensors below the thermal limits"
                        );
                    }
                    h.apply(i)?;
                    mode = Some(i);
                    send(Update::Mode(i));
                    poll = now;
                }
                Some(Request::Reset) => {
                    effect = None;
                    clear()?;
                    if let Some(h) = hp.as_mut() {
                        h.reset()?;
                        report_ready(h, mode, &send);
                    }
                }
                Some(Request::Light(l)) => {
                    ensure!(
                        hp.as_ref().is_some_and(
                            |h| h.rgb().is_some() && h.zones().is_some() == l.zones.is_some()
                        ),
                        "Keyboard layout changed. Reconnect first."
                    );
                    if effect.map(|v| v.effect) != Some(l.effect) {
                        start = now;
                    }
                    ensure!(
                        l.level <= 100 && l.effect <= 2 && (8..=60).contains(&l.period),
                        "Invalid lighting settings"
                    );
                    effect = Some(l);
                    report_lighting = true;
                    last = now;
                }
                Some(Request::OmenEnabled(_)) | None => {}
            }
            let Some(h) = hp.as_mut() else {
                if visible && now >= poll {
                    poll = now + Duration::from_secs(5);
                    if !sensor_session {
                        gpu = Gpu::open();
                        sensor_session = true;
                    }
                    send(Update::Sample(
                        [None, gpu.as_ref().and_then(Gpu::read)],
                        None,
                    ));
                }
                if !visible {
                    gpu = None;
                    sensor_session = false;
                }
                return Ok(());
            };
            if now >= check && (effect.is_some() || now >= poll) {
                if effect.is_some() || matches!(mode, Some(2 | 3)) {
                    clear()?;
                }
                check = now + Duration::from_secs(2);
            }
            if now >= poll {
                poll = now + Duration::from_secs(5);
                let ac = power().0;
                if on_ac != ac {
                    on_ac = ac;
                    mode = current();
                    sync_saver(mode)?;
                }
                let needs_sensors = visible || mode == Some(3);
                if needs_sensors && !sensor_session {
                    cpu = if h.ec() { Cpu::open() } else { None };
                    gpu = Gpu::open();
                    sensor_session = true;
                } else if !needs_sensors {
                    cpu = None;
                    gpu = None;
                    sensor_session = false;
                }
                let temps = if needs_sensors {
                    [
                        cpu.as_ref()
                            .and_then(Cpu::read)
                            .or_else(|| h.temperature(1)),
                        gpu.as_ref()
                            .and_then(Gpu::read)
                            .or_else(|| h.temperature(2)),
                    ]
                } else {
                    [None, None]
                };
                let max = if visible || mode == Some(3) {
                    h.max().ok()
                } else {
                    None
                };
                if visible {
                    send(Update::Sample(temps, max));
                }
                if h.thermal() && mode == Some(3) && !ultra_healthy(temps, max) {
                    clear()?;
                    h.apply(1)?;
                    mode = Some(1);
                    send(Update::ThermalFallback);
                }
                if matches!(mode, Some(2 | 3)) && !power().0 {
                    clear()?;
                    h.apply(1)?;
                    mode = Some(1);
                    send(Update::Mode(1));
                }
            }
            if let Some(l) = effect.filter(|_| now >= last) {
                let rgb = l.palette((now - start).as_secs_f32());
                h.light(rgb)?;
                if report_lighting {
                    send(Update::Lighting(l));
                    report_lighting = false;
                }
                if visible {
                    send(Update::Color(rgb));
                }
                last = now + Duration::from_millis(250);
                if l.effect == 0 || l.level == 0 {
                    effect = None;
                }
            }
            Ok(())
        })();
        if let Err(e) = result {
            effect = None;
            poll = now + Duration::from_secs(5);
            send(Update::Error(e.to_string()));
        }
        match rx.recv_timeout(Duration::from_millis(if effect.is_some() {
            50
        } else {
            500
        })) {
            Ok(r) => request = Some(r),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            _ => {}
        }
    }
}
#[test]
fn dim_matches_original() {
    for v in 0..=255 {
        for level in 0..=100 {
            let c = Light {
                rgb: [v; 3],
                zones: None,
                level,
                effect: 0,
                period: 8,
            }
            .color(0.);
            assert_eq!(c[0], ((v as u32 * level as u32 + 50) / 100) as u8);
        }
    }
}

fn report_ready(h: &Hp, mode: Option<usize>, send: &impl Fn(Update)) {
    send(Update::Diagnostic(h.diagnostic()));
    send(Update::Ready(h.rgb(), mode, h.thermal(), h.zones()));
    if let Some(rgb) = h.rgb().filter(|_| h.is_off()) {
        send(Update::Lighting(Light {
            rgb,
            zones: h.zones(),
            level: 0,
            effect: 0,
            period: 24,
        }));
        send(Update::Color([[0; 3]; 4]));
    }
}

fn ultra_healthy(temps: [Option<u8>; 2], max: Option<bool>) -> bool {
    max == Some(true) && temps[0].is_some_and(|t| t < 95) && temps[1].is_some_and(|t| t < 87)
}
#[test]
fn cooling_watchdog() {
    assert!(ultra_healthy([Some(94), Some(86)], Some(true)));
    for temps in [
        [None, Some(30)],
        [Some(50), None],
        [Some(95), Some(40)],
        [Some(50), Some(87)],
    ] {
        assert!(!ultra_healthy(temps, Some(true)));
    }
    for fan in [None, Some(false)] {
        assert!(!ultra_healthy([Some(40), Some(45)], fan));
    }
}
