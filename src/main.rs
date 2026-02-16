#![windows_subsystem = "windows"]

mod config;
mod controller;
mod midi;
mod music;
mod ui;
mod ui_wake;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::Arc;

use wxdragon::prelude::*;

use config::AppConfig;
use controller::mapping::ModYMode;
use music::scales::{RootNote, Scale};
use ui_wake::{StatusSender, UiWaker};

// ── Message types ──

pub enum ConfigMessage {
    SetMidiPort(usize),
    SetOctave(i8),
    SetRootNote(RootNote),
    SetScale(Scale),
    SetChannel(u8),
    SetStickSwap(bool),
    SetModXCC(u8),
    SetModYMode(ModYMode),
    SetLeftTriggerCC(u8),
    SetRightTriggerCC(u8),
    SetFixedVelocity(bool),
    SetVelocityValue(u8),
    SetReleaseVelocityValue(u8),
    SetUseAftertouch(bool),
    SetRing1(u8),
    SetRing2(u8),
    SetMidiPortByName(String),
    RefreshMidiPorts,
    Shutdown,
}

pub enum StatusMessage {
    ControllerConnected(String),
    ControllerDisconnected,
    CurrentNote(Option<String>),
    MidiPortList(Vec<String>),
    MidiPortError(String),
    MidiPortConnected(String),
    OctaveChanged(i8),
    MidiPortAutoConnected { name: String, index: usize },
}

fn main() {
    let _ = wxdragon::main(|_| {
        // Create channels
        let (config_tx, config_rx) = mpsc::channel::<ConfigMessage>();
        let (status_tx, status_rx) = mpsc::channel::<StatusMessage>();

        // Load persistent config
        let initial_config = AppConfig::load();
        let config = Rc::new(RefCell::new(AppConfig::load()));

        // Build UI
        let parts = ui::window::build_main_window(&config_tx, &initial_config, config.clone());
        let frame = parts.frame;

        wxdragon::app::set_top_window(&frame);

        // Create alive flag and UI waker
        let alive = Arc::new(AtomicBool::new(true));
        let waker = UiWaker::new(&frame, alive.clone());
        let status_sender = StatusSender::new(status_tx, waker.clone());

        // Spawn background thread
        std::thread::spawn(move || {
            controller::background_loop(config_rx, status_sender);
        });

        // Send initial config to background thread
        let _ = config_tx.send(ConfigMessage::SetOctave(initial_config.octave));
        let _ = config_tx.send(ConfigMessage::SetRootNote(initial_config.parse_root_note()));
        let _ = config_tx.send(ConfigMessage::SetScale(initial_config.parse_scale()));
        let _ = config_tx.send(ConfigMessage::SetChannel(initial_config.channel));
        let _ = config_tx.send(ConfigMessage::SetStickSwap(initial_config.stick_swap));
        let _ = config_tx.send(ConfigMessage::SetModXCC(initial_config.mod_x_cc));
        let _ = config_tx.send(ConfigMessage::SetModYMode(initial_config.parse_mod_y_mode()));
        let _ = config_tx.send(ConfigMessage::SetLeftTriggerCC(initial_config.left_trigger_cc));
        let _ = config_tx.send(ConfigMessage::SetRightTriggerCC(initial_config.right_trigger_cc));
        let _ = config_tx.send(ConfigMessage::SetRing1(initial_config.ring1));
        let _ = config_tx.send(ConfigMessage::SetRing2(initial_config.ring2));
        let _ = config_tx.send(ConfigMessage::SetFixedVelocity(initial_config.fixed_velocity));
        let _ = config_tx.send(ConfigMessage::SetVelocityValue(initial_config.velocity_value));
        let _ = config_tx.send(ConfigMessage::SetReleaseVelocityValue(initial_config.release_velocity_value));
        let _ = config_tx.send(ConfigMessage::SetUseAftertouch(initial_config.use_aftertouch));
        if let Some(ref port_name) = initial_config.midi_port {
            let _ = config_tx.send(ConfigMessage::SetMidiPortByName(port_name.clone()));
        }

        // Bind ID_UI_WAKE handler to drain status messages
        let midi_port_choice = parts.midi_port_choice;
        let status_bar = parts.status_bar;
        let note_label = parts.note_label;
        let octave_spin = parts.octave_spin;
        let is_shutting_down = Rc::new(Cell::new(false));

        // Track controller and MIDI port state for composite status bar text
        let controller_name: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        let midi_port_name: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));

        let shutdown_flag = is_shutting_down.clone();
        let ctrl_name = controller_name.clone();
        let port_name = midi_port_name.clone();
        frame.bind_with_id_internal(
            EventType::MENU,
            ui::ids::ID_UI_WAKE,
            move |_| {
                if shutdown_flag.get() {
                    return;
                }
                waker.reset();

                let update_status = |ctrl: &Option<String>, port: &Option<String>| {
                    let text = match (ctrl, port) {
                        (None, _) => "No controller connected".to_string(),
                        (Some(c), None) => format!("{c} | No MIDI port"),
                        (Some(c), Some(p)) => format!("{c} | {p}"),
                    };
                    status_bar.set_status_text(&text, 0);
                };

                while let Ok(msg) = status_rx.try_recv() {
                    match msg {
                        StatusMessage::ControllerConnected(name) => {
                            *ctrl_name.borrow_mut() = Some(name);
                            update_status(&ctrl_name.borrow(), &port_name.borrow());
                        }
                        StatusMessage::ControllerDisconnected => {
                            *ctrl_name.borrow_mut() = None;
                            update_status(&ctrl_name.borrow(), &port_name.borrow());
                        }
                        StatusMessage::CurrentNote(Some(name)) => {
                            note_label.set_label(&format!("Current Note: {name}"));
                        }
                        StatusMessage::CurrentNote(None) => {
                            note_label.set_label("Current Note: --");
                        }
                        StatusMessage::MidiPortList(ports) => {
                            midi_port_choice.clear();
                            if ports.is_empty() {
                                midi_port_choice.append("(no ports found)");
                            } else {
                                for port in &ports {
                                    midi_port_choice.append(port);
                                }
                            }
                            midi_port_choice.set_selection(0);
                        }
                        StatusMessage::MidiPortError(err) => {
                            *port_name.borrow_mut() = Some(format!("MIDI error - {err}"));
                            update_status(&ctrl_name.borrow(), &port_name.borrow());
                        }
                        StatusMessage::MidiPortConnected(name) => {
                            *port_name.borrow_mut() = Some(name);
                            update_status(&ctrl_name.borrow(), &port_name.borrow());
                        }
                        StatusMessage::OctaveChanged(oct) => {
                            octave_spin.set_value(oct as i32);
                        }
                        StatusMessage::MidiPortAutoConnected { name, index } => {
                            midi_port_choice.set_selection(index as u32);
                            *port_name.borrow_mut() = Some(name);
                            update_status(&ctrl_name.borrow(), &port_name.borrow());
                        }
                    }
                }
            },
        );

        // Close handler
        let shutdown_close = is_shutting_down.clone();
        let alive_close = alive.clone();
        let config_tx_close = config_tx.clone();
        frame.on_close(move |event| {
            if !shutdown_close.get() {
                shutdown_close.set(true);
                let _ = config_tx_close.send(ConfigMessage::Shutdown);
            }
            alive_close.store(false, Ordering::SeqCst);
            event.skip(true);
        });

        frame.show(true);
        frame.centre();
    });
}
