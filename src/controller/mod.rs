pub mod mapping;

use std::sync::mpsc::Receiver;
use std::thread;
use std::time::Duration;

use gilrs::{Button, EventType, Gilrs};

use crate::midi::messages;
use crate::midi::MidiEngine;
use crate::music::scales::midi_note_name;
use crate::music::state::{MidiAction, NoteState};
use crate::{ConfigMessage, StatusMessage, StatusSender};

use mapping::{
    stick_x_to_cc, stick_y_to_pitch_bend, trigger_to_cc, MappingConfig, ModYMode,
};

struct ControllerState {
    left_stick_x: f64,
    left_stick_y: f64,
    right_stick_x: f64,
    right_stick_y: f64,
    left_trigger: f64,
    right_trigger: f64,
    l1: bool,
    r1: bool,
}

impl ControllerState {
    fn new() -> Self {
        Self {
            left_stick_x: 0.0,
            left_stick_y: 0.0,
            right_stick_x: 0.0,
            right_stick_y: 0.0,
            left_trigger: 0.0,
            right_trigger: 0.0,
            l1: false,
            r1: false,
        }
    }
}

/// Send all-notes-off on all 16 channels (or just the current channel).
fn send_all_notes_off(midi: &mut MidiEngine, channel: u8) {
    if channel == 0 {
        // "All/Omni" mode: send on all channels
        for ch in 0..16u8 {
            let _ = midi.send(&messages::all_notes_off(ch));
        }
    } else {
        let _ = midi.send(&messages::all_notes_off(channel - 1));
    }
}

/// Send a MIDI message, optionally on all channels or a specific one.
/// Channel 0 means "All/Omni" (send on all 16), otherwise channel 1-16 maps to MIDI 0-15.
fn send_on_channel(midi: &mut MidiEngine, channel: u8, build: impl Fn(u8) -> [u8; 3]) {
    if channel == 0 {
        for ch in 0..16u8 {
            let _ = midi.send(&build(ch));
        }
    } else {
        let _ = midi.send(&build(channel - 1));
    }
}

fn send_midi_action(midi: &mut MidiEngine, action: &MidiAction, omni_channel: u8) {
    match action {
        MidiAction::NoteOff {
            note,
            velocity,
            channel: _,
        } => {
            if omni_channel == 0 {
                for ch in 0..16u8 {
                    let _ = midi.send(&messages::note_off(ch, *note, *velocity));
                }
            } else {
                let _ = midi.send(&messages::note_off(omni_channel - 1, *note, *velocity));
            }
        }
        MidiAction::NoteOn {
            note,
            velocity,
            channel: _,
        } => {
            if omni_channel == 0 {
                for ch in 0..16u8 {
                    let _ = midi.send(&messages::note_on(ch, *note, *velocity));
                }
            } else {
                let _ = midi.send(&messages::note_on(omni_channel - 1, *note, *velocity));
            }
        }
        MidiAction::ChannelAftertouch {
            pressure,
            channel: _,
        } => {
            if omni_channel == 0 {
                for ch in 0..16u8 {
                    let _ = midi.send(&messages::channel_aftertouch(ch, *pressure));
                }
            } else {
                let _ =
                    midi.send(&messages::channel_aftertouch(omni_channel - 1, *pressure));
            }
        }
    }
}

pub fn background_loop(config_rx: Receiver<ConfigMessage>, status_tx: StatusSender) {
    let mut gilrs = match Gilrs::new() {
        Ok(g) => g,
        Err(e) => {
            let _ = status_tx.send(StatusMessage::MidiPortError(format!(
                "Failed to init gamepad: {e}"
            )));
            return;
        }
    };

    let mut midi = match MidiEngine::new() {
        Ok(m) => m,
        Err(e) => {
            let _ = status_tx.send(StatusMessage::MidiPortError(format!(
                "Failed to init MIDI: {e}"
            )));
            return;
        }
    };

    // Send initial port list
    let ports = midi.list_ports();
    let _ = status_tx.send(StatusMessage::MidiPortList(ports));

    let mut note_state = NoteState::new();
    let mut mapping = MappingConfig::default();
    let mut controller = ControllerState::new();
    let mut active_gamepad: Option<gilrs::GamepadId> = None;

    // Scan for already-connected gamepads at startup
    for (id, gp) in gilrs.gamepads() {
        if gp.is_connected() {
            active_gamepad = Some(id);
            let name = gp.name().to_string();
            let _ = status_tx.send(StatusMessage::ControllerConnected(name));
            break;
        }
    }

    // Track previous CC/pitch values for change detection
    let mut prev_pitch_bend: u16 = 8192;
    let mut prev_mod_x_cc: u8 = 0;
    let mut prev_mod_y_cc: Option<u8> = None;
    let mut prev_left_trigger_cc: u8 = 0;
    let mut prev_right_trigger_cc: u8 = 0;

    loop {
        // Drain config messages
        while let Ok(msg) = config_rx.try_recv() {
            match msg {
                ConfigMessage::Shutdown => {
                    // Silence and disconnect
                    let actions = note_state.silence();
                    for a in &actions {
                        send_midi_action(&mut midi, a, mapping.channel);
                    }
                    send_all_notes_off(&mut midi, mapping.channel);
                    midi.disconnect();
                    return;
                }
                ConfigMessage::SetMidiPort(idx) => {
                    // Silence first
                    let actions = note_state.silence();
                    for a in &actions {
                        send_midi_action(&mut midi, a, mapping.channel);
                    }
                    send_all_notes_off(&mut midi, mapping.channel);

                    match midi.connect(idx) {
                        Ok(name) => {
                            let _ = status_tx.send(StatusMessage::MidiPortConnected(name));
                        }
                        Err(e) => {
                            let _ = status_tx.send(StatusMessage::MidiPortError(e));
                        }
                    }
                }
                ConfigMessage::SetOctave(oct) => {
                    note_state.base_octave = oct;
                }
                ConfigMessage::SetRootNote(root) => {
                    let actions = note_state.silence();
                    for a in &actions {
                        send_midi_action(&mut midi, a, mapping.channel);
                    }
                    note_state.root = root;
                }
                ConfigMessage::SetScale(scale) => {
                    let actions = note_state.silence();
                    for a in &actions {
                        send_midi_action(&mut midi, a, mapping.channel);
                    }
                    note_state.scale = scale;
                    note_state.reset();
                }
                ConfigMessage::SetChannel(ch) => {
                    let actions = note_state.silence();
                    for a in &actions {
                        send_midi_action(&mut midi, a, mapping.channel);
                    }
                    send_all_notes_off(&mut midi, mapping.channel);
                    mapping.channel = ch;
                    note_state.channel = ch;
                }
                ConfigMessage::SetStickSwap(swap) => {
                    let actions = note_state.silence();
                    for a in &actions {
                        send_midi_action(&mut midi, a, mapping.channel);
                    }
                    mapping.stick_swap = swap;
                }
                ConfigMessage::SetModXCC(cc) => {
                    mapping.mod_x_cc = cc;
                }
                ConfigMessage::SetModYMode(mode) => {
                    // Reset pitch bend to center when switching modes
                    if mapping.mod_y_mode != mode {
                        send_on_channel(&mut midi, mapping.channel, |ch| {
                            messages::pitch_bend(ch, 8192)
                        });
                    }
                    mapping.mod_y_mode = mode;
                }
                ConfigMessage::SetLeftTriggerCC(cc) => {
                    mapping.left_trigger_cc = cc;
                }
                ConfigMessage::SetRightTriggerCC(cc) => {
                    mapping.right_trigger_cc = cc;
                }
                ConfigMessage::SetFixedVelocity(enabled) => {
                    note_state.use_fixed_velocity = enabled;
                }
                ConfigMessage::SetVelocityValue(vel) => {
                    note_state.fixed_velocity = vel;
                }
                ConfigMessage::SetReleaseVelocityValue(vel) => {
                    note_state.fixed_release_velocity = vel;
                }
                ConfigMessage::SetUseAftertouch(enabled) => {
                    note_state.use_aftertouch = enabled;
                }
                ConfigMessage::SetRing1(pct) => {
                    note_state.ring1 = pct as f64 / 100.0;
                }
                ConfigMessage::SetRing2(pct) => {
                    note_state.ring2 = pct as f64 / 100.0;
                }
                ConfigMessage::SetMidiPortByName(name) => {
                    // Silence first
                    let actions = note_state.silence();
                    for a in &actions {
                        send_midi_action(&mut midi, a, mapping.channel);
                    }
                    send_all_notes_off(&mut midi, mapping.channel);

                    let ports = midi.list_ports();
                    if let Some(idx) = ports.iter().position(|p| *p == name) {
                        match midi.connect(idx) {
                            Ok(connected_name) => {
                                let _ = status_tx.send(StatusMessage::MidiPortAutoConnected {
                                    name: connected_name,
                                    index: idx,
                                });
                            }
                            Err(e) => {
                                let _ = status_tx.send(StatusMessage::MidiPortError(e));
                            }
                        }
                    }
                }
                ConfigMessage::RefreshMidiPorts => {
                    match midi.refresh_ports() {
                        Ok(ports) => {
                            let _ = status_tx.send(StatusMessage::MidiPortList(ports));
                        }
                        Err(e) => {
                            let _ = status_tx.send(StatusMessage::MidiPortError(e));
                        }
                    }
                }
            }
        }

        // Process gilrs events
        while let Some(event) = gilrs.next_event() {
            match event.event {
                EventType::Connected => {
                    active_gamepad = Some(event.id);
                    let name = gilrs
                        .gamepad(event.id)
                        .name()
                        .to_string();

                    let _ = status_tx.send(StatusMessage::ControllerConnected(name));
                }
                EventType::Disconnected => {
                    if active_gamepad == Some(event.id) {
                        // Silence on disconnect
                        let actions = note_state.silence();
                        for a in &actions {
                            send_midi_action(&mut midi, a, mapping.channel);
                        }
                        send_all_notes_off(&mut midi, mapping.channel);
                        // Reset pitch bend
                        send_on_channel(&mut midi, mapping.channel, |ch| {
                            messages::pitch_bend(ch, 8192)
                        });
                        active_gamepad = None;

                        note_state.reset();
                        let _ = status_tx.send(StatusMessage::ControllerDisconnected);
                        let _ = status_tx.send(StatusMessage::CurrentNote(None));
                    }
                }
                _ => {}
            }
        }

        // Read current gamepad state
        if let Some(id) = active_gamepad {
            let gp = gilrs.gamepad(id);

            controller.left_stick_x =
                gp.value(gilrs::Axis::LeftStickX) as f64;
            controller.left_stick_y =
                gp.value(gilrs::Axis::LeftStickY) as f64;
            controller.right_stick_x =
                gp.value(gilrs::Axis::RightStickX) as f64;
            controller.right_stick_y =
                gp.value(gilrs::Axis::RightStickY) as f64;
            // XInput maps triggers as buttons (not axes) in gilrs default mapping,
            // so read via button_data which gives 0.0-1.0.
            controller.left_trigger = gp
                .button_data(Button::LeftTrigger2)
                .map(|d| d.value() as f64)
                .unwrap_or(0.0);
            controller.right_trigger = gp
                .button_data(Button::RightTrigger2)
                .map(|d| d.value() as f64)
                .unwrap_or(0.0);
            controller.l1 = gp.is_pressed(Button::LeftTrigger);
            controller.r1 = gp.is_pressed(Button::RightTrigger);

            // Apply stick swap
            let (note_x, note_y, mod_x, mod_y) = if mapping.stick_swap {
                (
                    controller.left_stick_x,
                    controller.left_stick_y,
                    controller.right_stick_x,
                    controller.right_stick_y,
                )
            } else {
                (
                    controller.right_stick_x,
                    controller.right_stick_y,
                    controller.left_stick_x,
                    controller.left_stick_y,
                )
            };

            // Note state update
            let prev_octave = note_state.base_octave();
            // Negate Y: gilrs uses up=positive, but the ported contest note logic
            // expects up=negative (screen coords) so that clockwise = ascending.
            let actions = note_state.update(note_x, -note_y, controller.l1, controller.r1);

            for action in &actions {
                send_midi_action(&mut midi, action, mapping.channel);
            }

            // Report current note to UI
            if !actions.is_empty() {
                let note_name = note_state.current_note().map(midi_note_name);
                let _ = status_tx.send(StatusMessage::CurrentNote(note_name));
            }

            // Report octave change from bumper
            if note_state.base_octave() != prev_octave {
                let _ = status_tx.send(StatusMessage::OctaveChanged(note_state.base_octave()));
            }

            // Mod stick Y: pitch bend or CC
            match mapping.mod_y_mode {
                ModYMode::PitchBend => {
                    let pb = stick_y_to_pitch_bend(mod_y);
                    if pb != prev_pitch_bend {
                        send_on_channel(&mut midi, mapping.channel, |ch| {
                            messages::pitch_bend(ch, pb)
                        });
                        prev_pitch_bend = pb;
                    }
                }
                ModYMode::ControlChange(cc) => {
                    let val = trigger_to_cc(mod_y.abs());
                    if prev_mod_y_cc != Some(val) {
                        send_on_channel(&mut midi, mapping.channel, |ch| {
                            messages::control_change(ch, cc, val)
                        });
                        prev_mod_y_cc = Some(val);
                    }
                }
            }

            // Mod stick X: CC
            let mod_x_val = stick_x_to_cc(mod_x);
            if mod_x_val != prev_mod_x_cc {
                send_on_channel(&mut midi, mapping.channel, |ch| {
                    messages::control_change(ch, mapping.mod_x_cc, mod_x_val)
                });
                prev_mod_x_cc = mod_x_val;
            }

            // Left trigger CC
            let lt_val = trigger_to_cc(controller.left_trigger);
            if lt_val != prev_left_trigger_cc {
                send_on_channel(&mut midi, mapping.channel, |ch| {
                    messages::control_change(ch, mapping.left_trigger_cc, lt_val)
                });
                prev_left_trigger_cc = lt_val;
            }

            // Right trigger CC
            let rt_val = trigger_to_cc(controller.right_trigger);
            if rt_val != prev_right_trigger_cc {
                send_on_channel(&mut midi, mapping.channel, |ch| {
                    messages::control_change(ch, mapping.right_trigger_cc, rt_val)
                });
                prev_right_trigger_cc = rt_val;
            }
        }

        thread::sleep(Duration::from_millis(5));
    }
}
