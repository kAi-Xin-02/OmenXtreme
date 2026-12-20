use crate::{
    hp,
    tray::{self, Action},
    worker::{self, Request, Update},
};
use std::{
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver, Sender},
};

enum Event {
    Tray(Action),
    Hardware(Update),
    Request(u64, Request),
    Closed(u64),
}

pub fn write_message<T: serde::Serialize>(
    mut stream: impl Write,
    message: &T,
) -> std::io::Result<()> {
    serde_json::to_writer(&mut stream, message)?;
    stream.write_all(b"\n")?;
    stream.flush()
}

pub fn read_messages<T: serde::de::DeserializeOwned>(
    reader: impl std::io::Read,
    mut receive: impl FnMut(T),
) {
    for line in BufReader::new(reader).lines().map_while(Result::ok) {
        if let Ok(message) = serde_json::from_str(&line) {
            receive(message);
        }
    }
}

fn launch_dashboard(events: Sender<Event>, generation: u64) -> anyhow::Result<(Child, ChildStdin)> {
    let mut child = Command::new(std::env::current_exe()?)
        .arg("--dashboard")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .creation_flags(0x08000000)
        .spawn()?;
    let commands = child.stdout.take().unwrap();
    let input = child.stdin.take().unwrap();
    std::thread::spawn(move || {
        read_messages(commands, |request| {
            let _ = events.send(Event::Request(generation, request));
        });
        let _ = events.send(Event::Closed(generation));
    });
    Ok((child, input))
}

pub fn dashboard_connection(ctx: eframe::egui::Context) -> (Sender<Request>, Receiver<Update>) {
    let (request, requests) = mpsc::channel();
    let (updates, update) = mpsc::channel();
    std::thread::spawn(move || {
        let mut output = std::io::stdout().lock();
        for request in requests {
            if write_message(&mut output, &request).is_err() {
                break;
            }
        }
    });
    std::thread::spawn(move || {
        read_messages(std::io::stdin().lock(), |message| {
            let _ = updates.send(message);
            ctx.request_repaint();
        });
        let _ = updates.send(Update::Disconnected);
        ctx.request_repaint();
    });
    (request, update)
}

pub fn run(open: bool) {
    if !tray::claim_background() {
        if open {
            for _ in 0..20 {
                if tray::existing() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
        return;
    }
    let (events, inbox) = mpsc::channel();
    let (tray_events, actions) = mpsc::channel();
    tray::start(tray_events);
    let tray_inbox = events.clone();
    std::thread::spawn(move || {
        for action in actions {
            let _ = tray_inbox.send(Event::Tray(action));
        }
    });
    std::thread::spawn(tray::listen_for_omen_key);
    let (hardware, requests) = mpsc::channel();
    let worker_events = events.clone();
    std::thread::spawn(move || {
        worker::run(requests, |update| {
            let _ = worker_events.send(Event::Hardware(update));
        })
    });

    let mut dashboard: Option<(Child, ChildStdin)> = None;
    let mut generation = 0;
    let mut ready = None;
    let mut diagnostic = String::new();
    let mut thermal = false;
    let mut zones = None;
    let mut charge = None;
    let mut sleep_delayed = false;
    let mut light = None;
    let mut color = None;
    let mut problem = None;
    let mut mode = hp::current();
    let mut omen = !matches!(
        std::fs::read_to_string(hp::data("omen-cycle.txt")).as_deref(),
        Ok("off")
    );
    if open {
        let _ = events.send(Event::Tray(Action::Show));
    }
    for event in inbox {
        match event {
            Event::Tray(action @ (Action::Show | Action::Omen)) if dashboard.is_none() => {
                if matches!(action, Action::Omen) {
                    if let Some(i) = hp::current() {
                        tray::profile(i);
                    }
                }
                generation += 1;
                match launch_dashboard(events.clone(), generation) {
                    Ok((child, mut stream)) => {
                        let _ = write_message(&mut stream, &Update::Diagnostic(diagnostic.clone()));
                        if let Some(rgb) = ready {
                            let _ = write_message(
                                &mut stream,
                                &Update::Ready(rgb, mode, thermal, zones),
                            );
                        }
                        let _ = write_message(&mut stream, &Update::Charge(charge));
                        let _ = write_message(&mut stream, &Update::ChargeSleep(sleep_delayed));
                        let _ = write_message(&mut stream, &Update::OmenEnabled(omen));
                        if let Some(value) = light {
                            let _ = write_message(&mut stream, &Update::Lighting(value));
                        }
                        if let Some(value) = color {
                            let _ = write_message(&mut stream, &Update::Color(value));
                        }
                        if let Some(error) = problem.clone() {
                            let _ = write_message(&mut stream, &Update::Error(error));
                        }
                        dashboard = Some((child, stream));
                        let _ = hardware.send(Request::Visibility(true));
                    }
                    Err(e) => {
                        let _ = std::fs::write(hp::data("background-error.txt"), e.to_string());
                    }
                }
            }
            Event::Tray(Action::Show) => {
                if let Some((_, stream)) = dashboard.as_mut() {
                    let _ = write_message(stream, &Update::Show);
                }
            }
            Event::Tray(Action::Omen) if !omen => (),
            Event::Tray(Action::Omen | Action::Cycle) => {
                let count = if thermal && hp::power().0 { 4 } else { 2 };
                let _ = hardware.send(Request::Mode(mode.map_or(0, |i| i + 1) % count));
            }
            Event::Tray(Action::Mode(i)) => {
                let _ = hardware.send(Request::Mode(i));
            }
            Event::Tray(Action::Exit) => {
                let _ = hardware.send(Request::Exit);
            }
            Event::Tray(Action::CloseDashboard) => {
                if let Some((_, stream)) = dashboard.as_mut() {
                    let _ = write_message(stream, &Update::CloseDashboard);
                }
            }
            Event::Tray(Action::NoTray) => (),
            Event::Request(id, Request::OmenEnabled(enabled)) if id == generation => {
                omen = enabled;
                let _ = std::fs::write(
                    hp::data("omen-cycle.txt"),
                    if enabled { "on" } else { "off" },
                );
            }
            Event::Request(id, request) if id == generation => {
                let _ = hardware.send(request);
            }
            Event::Closed(id) if id == generation => {
                if let Some((mut child, _)) = dashboard.take() {
                    let _ = child.wait();
                }
                let _ = hardware.send(Request::Visibility(false));
            }
            Event::Hardware(update) => {
                match &update {
                    Update::Diagnostic(info) => diagnostic = info.clone(),
                    Update::Ready(rgb, current, full, layout) => {
                        thermal = *full;
                        tray::set_thermal(thermal);
                        zones = *layout;
                        ready = Some(*rgb);
                        mode = *current;
                        light = None;
                        color = None;
                        problem = None;
                    }
                    Update::Charge(value) => charge = *value,
                    Update::ChargeSleep(active) => sleep_delayed = *active,
                    Update::Lighting(value) => {
                        if value.level > 0 {
                            let _ =
                                std::fs::write(hp::data("brightness.txt"), value.level.to_string());
                        }
                        light = Some(*value);
                    }
                    Update::Color(value) => color = Some(*value),
                    Update::Mode(value) => {
                        mode = Some(*value);
                        tray::profile(*value);
                        problem = None;
                    }
                    Update::ThermalFallback => {
                        mode = Some(1);
                        tray::profile(1);
                    }
                    Update::Error(error) => {
                        problem = Some(error.clone());
                        let _ = std::fs::write(hp::data("background-error.txt"), error);
                    }
                    Update::Done => {
                        mode = hp::current();
                        light = None;
                        color = None;
                        problem = None;
                    }
                    _ => (),
                }
                if let Some((_, stream)) = dashboard.as_mut() {
                    let _ = write_message(stream, &update);
                }
            }
            _ => (),
        }
    }
}
