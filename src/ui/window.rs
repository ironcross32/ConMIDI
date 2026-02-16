use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;

use wxdragon::prelude::*;

use crate::config::AppConfig;
use crate::controller::mapping::ModYMode;
use crate::music::scales::{RootNote, Scale};
use crate::ConfigMessage;

/// Friendly names for well-known MIDI CC numbers.
fn cc_label(cc: u8) -> String {
    let name = match cc {
        0 => "Bank Select",
        1 => "Mod Wheel",
        2 => "Breath",
        4 => "Foot Controller",
        5 => "Portamento Time",
        7 => "Volume",
        8 => "Balance",
        10 => "Pan",
        11 => "Expression",
        64 => "Sustain",
        65 => "Portamento",
        66 => "Sostenuto",
        67 => "Soft Pedal",
        68 => "Legato",
        71 => "Resonance",
        74 => "Frequency Cutoff",
        91 => "Reverb",
        93 => "Chorus",
        _ => "",
    };
    if name.is_empty() {
        format!("CC{cc}")
    } else {
        format!("CC{cc} {name}")
    }
}

fn build_cc_choices() -> Vec<String> {
    (0..128).map(|cc| cc_label(cc)).collect()
}

fn build_mod_y_choices() -> Vec<String> {
    let mut choices = vec!["Pitch Bend".to_string()];
    choices.extend((0..128).map(|cc| cc_label(cc)));
    choices
}

fn build_channel_choices() -> Vec<String> {
    let mut choices = vec!["All/Omni".to_string()];
    choices.extend((1..=16).map(|ch| format!("{ch}")));
    choices
}

pub struct WindowParts {
    pub frame: Frame,
    pub midi_port_choice: Choice,
    pub status_bar: StatusBar,
    pub note_label: StaticText,
    pub octave_spin: SpinCtrl,
}

pub fn build_main_window(
    config_tx: &Sender<ConfigMessage>,
    initial_config: &AppConfig,
    config: Rc<RefCell<AppConfig>>,
) -> WindowParts {
    let frame = Frame::builder()
        .with_title("ConMIDI")
        .with_size(Size::new(500, 580))
        .build();

    let panel = Panel::builder(&frame).build();
    let main_sizer = BoxSizer::builder(Orientation::Vertical).build();

    // ── MIDI Port row ──
    let port_sizer = BoxSizer::builder(Orientation::Horizontal).build();
    let port_label = StaticText::builder(&panel)
        .with_label("MIDI &Port:")
        .build();
    let midi_port_choice = Choice::builder(&panel)
        .with_choices(vec!["(none)".to_string()])
        .build();
    midi_port_choice.set_selection(0);
    let refresh_btn = Button::builder(&panel)
        .with_label("&Refresh")
        .build();

    port_sizer.add(&port_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    port_sizer.add(&midi_port_choice, 1, SizerFlag::Expand | SizerFlag::Right, 4);
    port_sizer.add(&refresh_btn, 0, SizerFlag::empty(), 0);
    main_sizer.add_sizer(&port_sizer, 0, SizerFlag::Expand | SizerFlag::All, 8);

    // ── Status bar (accessible to screen readers) ──
    let status_bar = StatusBar::builder(&frame)
        .with_fields_count(1)
        .add_initial_text(0, "No controller connected")
        .build();

    // ── Current Note label ──
    let note_label = StaticText::builder(&panel)
        .with_label("Current Note: --")
        .build();
    main_sizer.add(&note_label, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // ── Musical settings ──
    // Octave
    let oct_sizer = BoxSizer::builder(Orientation::Horizontal).build();
    let oct_label = StaticText::builder(&panel)
        .with_label("&Octave:")
        .build();
    let octave_spin = SpinCtrl::builder(&panel)
        .with_range(0, 8)
        .with_initial_value(initial_config.octave as i32)
        .build();
    oct_sizer.add(&oct_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    oct_sizer.add(&octave_spin, 1, SizerFlag::Expand, 0);
    main_sizer.add_sizer(&oct_sizer, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // Root Note
    let root_sizer = BoxSizer::builder(Orientation::Horizontal).build();
    let root_label = StaticText::builder(&panel)
        .with_label("&Root Note:")
        .build();
    let root_choices: Vec<String> = RootNote::ALL.iter().map(|r| r.to_string()).collect();
    let root_choice = Choice::builder(&panel)
        .with_choices(root_choices)
        .build();
    root_choice.set_selection(initial_config.root_note_index() as u32);
    root_sizer.add(&root_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    root_sizer.add(&root_choice, 1, SizerFlag::Expand, 0);
    main_sizer.add_sizer(&root_sizer, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // Scale
    let scale_sizer = BoxSizer::builder(Orientation::Horizontal).build();
    let scale_label = StaticText::builder(&panel)
        .with_label("&Scale:")
        .build();
    let scale_choices: Vec<String> = Scale::ALL.iter().map(|s| s.to_string()).collect();
    let scale_choice = Choice::builder(&panel)
        .with_choices(scale_choices)
        .build();
    scale_choice.set_selection(initial_config.scale_index() as u32);
    scale_sizer.add(&scale_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    scale_sizer.add(&scale_choice, 1, SizerFlag::Expand, 0);
    main_sizer.add_sizer(&scale_sizer, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // Channel
    let ch_sizer = BoxSizer::builder(Orientation::Horizontal).build();
    let ch_label = StaticText::builder(&panel)
        .with_label("C&hannel:")
        .build();
    let channel_choice = Choice::builder(&panel)
        .with_choices(build_channel_choices())
        .build();
    channel_choice.set_selection(initial_config.channel as u32);
    ch_sizer.add(&ch_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    ch_sizer.add(&channel_choice, 1, SizerFlag::Expand, 0);
    main_sizer.add_sizer(&ch_sizer, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // ── Stick swap checkbox ──
    let swap_check = CheckBox::builder(&panel)
        .with_label("S&wap sticks (notes on left, mod on right)")
        .build();
    swap_check.set_value(initial_config.stick_swap);
    main_sizer.add(&swap_check, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // ── Fixed velocity row ──
    let vel_sizer = BoxSizer::builder(Orientation::Horizontal).build();
    let fixed_vel_check = CheckBox::builder(&panel)
        .with_label("Fixed &velocity")
        .build();
    fixed_vel_check.set_value(initial_config.fixed_velocity);
    let vel_label = StaticText::builder(&panel)
        .with_label("Velocity:")
        .build();
    let velocity_spin = SpinCtrl::builder(&panel)
        .with_range(1, 127)
        .with_initial_value(initial_config.velocity_value as i32)
        .build();
    let rel_label = StaticText::builder(&panel)
        .with_label("Release:")
        .build();
    let release_vel_spin = SpinCtrl::builder(&panel)
        .with_range(1, 127)
        .with_initial_value(initial_config.release_velocity_value as i32)
        .build();
    vel_sizer.add(&fixed_vel_check, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 8);
    vel_sizer.add(&vel_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    vel_sizer.add(&velocity_spin, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 8);
    vel_sizer.add(&rel_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    vel_sizer.add(&release_vel_spin, 0, SizerFlag::AlignCenterVertical, 0);
    main_sizer.add_sizer(&vel_sizer, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // ── Channel aftertouch checkbox ──
    let aftertouch_check = CheckBox::builder(&panel)
        .with_label("Use channel &aftertouch")
        .build();
    aftertouch_check.set_value(initial_config.use_aftertouch);
    main_sizer.add(&aftertouch_check, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // ── Ring threshold row ──
    let ring_sizer = BoxSizer::builder(Orientation::Horizontal).build();
    let ring1_label = StaticText::builder(&panel)
        .with_label("Ring &1 (%):")
        .build();
    let ring1_spin = SpinCtrl::builder(&panel)
        .with_range(1, 50)
        .with_initial_value(initial_config.ring1 as i32)
        .build();
    let ring2_label = StaticText::builder(&panel)
        .with_label("Ring &2 (%):")
        .build();
    let ring2_spin = SpinCtrl::builder(&panel)
        .with_range(2, 75)
        .with_initial_value(initial_config.ring2 as i32)
        .build();
    ring_sizer.add(&ring1_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    ring_sizer.add(&ring1_spin, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 8);
    ring_sizer.add(&ring2_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    ring_sizer.add(&ring2_spin, 0, SizerFlag::AlignCenterVertical, 0);
    main_sizer.add_sizer(&ring_sizer, 0, SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // ── Mod Stick X CC ──
    let mx_sizer = BoxSizer::builder(Orientation::Horizontal).build();
    let mx_label = StaticText::builder(&panel)
        .with_label("Mod Stick &X CC:")
        .build();
    let mod_x_choice = Choice::builder(&panel)
        .with_choices(build_cc_choices())
        .build();
    mod_x_choice.set_selection(initial_config.mod_x_cc as u32);
    mx_sizer.add(&mx_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    mx_sizer.add(&mod_x_choice, 1, SizerFlag::Expand, 0);
    main_sizer.add_sizer(&mx_sizer, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // ── Mod Stick Y ──
    let my_sizer = BoxSizer::builder(Orientation::Horizontal).build();
    let my_label = StaticText::builder(&panel)
        .with_label("Mod Stick &Y:")
        .build();
    let mod_y_choice = Choice::builder(&panel)
        .with_choices(build_mod_y_choices())
        .build();
    mod_y_choice.set_selection(initial_config.mod_y_choice_index() as u32);
    my_sizer.add(&my_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    my_sizer.add(&mod_y_choice, 1, SizerFlag::Expand, 0);
    main_sizer.add_sizer(&my_sizer, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // ── Left Trigger CC ──
    let lt_sizer = BoxSizer::builder(Orientation::Horizontal).build();
    let lt_label = StaticText::builder(&panel)
        .with_label("&Left Trigger CC:")
        .build();
    let left_trigger_choice = Choice::builder(&panel)
        .with_choices(build_cc_choices())
        .build();
    left_trigger_choice.set_selection(initial_config.left_trigger_cc as u32);
    lt_sizer.add(&lt_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    lt_sizer.add(&left_trigger_choice, 1, SizerFlag::Expand, 0);
    main_sizer.add_sizer(&lt_sizer, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    // ── Right Trigger CC ──
    let rt_sizer = BoxSizer::builder(Orientation::Horizontal).build();
    let rt_label = StaticText::builder(&panel)
        .with_label("Ri&ght Trigger CC:")
        .build();
    let right_trigger_choice = Choice::builder(&panel)
        .with_choices(build_cc_choices())
        .build();
    right_trigger_choice.set_selection(initial_config.right_trigger_cc as u32);
    rt_sizer.add(&rt_label, 0, SizerFlag::AlignCenterVertical | SizerFlag::Right, 4);
    rt_sizer.add(&right_trigger_choice, 1, SizerFlag::Expand, 0);
    main_sizer.add_sizer(&rt_sizer, 0, SizerFlag::Expand | SizerFlag::Left | SizerFlag::Right | SizerFlag::Bottom, 8);

    panel.set_sizer(main_sizer, true);

    // ── Event bindings ──

    // MIDI port selection
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        let choice = midi_port_choice.clone();
        midi_port_choice.on_selection_changed(move |event| {
            if let Some(idx) = event.get_selection() {
                let idx = idx as usize;
                let _ = tx.send(ConfigMessage::SetMidiPort(idx));
                let mut c = cfg.borrow_mut();
                c.midi_port = choice.get_string_selection();
                c.save();
            }
        });
    }

    // Refresh button
    {
        let tx = config_tx.clone();
        refresh_btn.on_click(move |_| {
            let _ = tx.send(ConfigMessage::RefreshMidiPorts);
        });
    }

    // Octave
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        octave_spin.on_value_changed(move |event| {
            let val = event.get_position();
            let _ = tx.send(ConfigMessage::SetOctave(val as i8));
            let mut c = cfg.borrow_mut();
            c.octave = val as i8;
            c.save();
        });
    }

    // Root Note
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        root_choice.on_selection_changed(move |event| {
            if let Some(idx) = event.get_selection() {
                if let Some(&root) = RootNote::ALL.get(idx as usize) {
                    let _ = tx.send(ConfigMessage::SetRootNote(root));
                    let mut c = cfg.borrow_mut();
                    c.root_note = root.to_string();
                    c.save();
                }
            }
        });
    }

    // Scale
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        scale_choice.on_selection_changed(move |event| {
            if let Some(idx) = event.get_selection() {
                if let Some(&scale) = Scale::ALL.get(idx as usize) {
                    let _ = tx.send(ConfigMessage::SetScale(scale));
                    let mut c = cfg.borrow_mut();
                    c.scale = scale.to_string();
                    c.save();
                }
            }
        });
    }

    // Channel
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        channel_choice.on_selection_changed(move |event| {
            if let Some(idx) = event.get_selection() {
                // idx 0 = All/Omni (channel 0), idx 1-16 = channel 1-16
                let _ = tx.send(ConfigMessage::SetChannel(idx as u8));
                let mut c = cfg.borrow_mut();
                c.channel = idx as u8;
                c.save();
            }
        });
    }

    // Stick swap
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        swap_check.on_toggled(move |event| {
            let val = event.is_checked();
            let _ = tx.send(ConfigMessage::SetStickSwap(val));
            let mut c = cfg.borrow_mut();
            c.stick_swap = val;
            c.save();
        });
    }

    // Fixed velocity checkbox
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        fixed_vel_check.on_toggled(move |event| {
            let val = event.is_checked();
            let _ = tx.send(ConfigMessage::SetFixedVelocity(val));
            let mut c = cfg.borrow_mut();
            c.fixed_velocity = val;
            c.save();
        });
    }

    // Velocity SpinCtrl
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        velocity_spin.on_value_changed(move |event| {
            let val = event.get_position();
            let _ = tx.send(ConfigMessage::SetVelocityValue(val as u8));
            let mut c = cfg.borrow_mut();
            c.velocity_value = val as u8;
            c.save();
        });
    }

    // Release velocity SpinCtrl
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        release_vel_spin.on_value_changed(move |event| {
            let val = event.get_position();
            let _ = tx.send(ConfigMessage::SetReleaseVelocityValue(val as u8));
            let mut c = cfg.borrow_mut();
            c.release_velocity_value = val as u8;
            c.save();
        });
    }

    // Channel aftertouch checkbox
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        aftertouch_check.on_toggled(move |event| {
            let val = event.is_checked();
            let _ = tx.send(ConfigMessage::SetUseAftertouch(val));
            let mut c = cfg.borrow_mut();
            c.use_aftertouch = val;
            c.save();
        });
    }

    // Ring 1 SpinCtrl
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        ring1_spin.on_value_changed(move |event| {
            let val = event.get_position() as u8;
            let _ = tx.send(ConfigMessage::SetRing1(val));
            let mut c = cfg.borrow_mut();
            c.ring1 = val;
            c.save();
        });
    }

    // Ring 2 SpinCtrl
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        ring2_spin.on_value_changed(move |event| {
            let val = event.get_position() as u8;
            let _ = tx.send(ConfigMessage::SetRing2(val));
            let mut c = cfg.borrow_mut();
            c.ring2 = val;
            c.save();
        });
    }

    // Mod X CC
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        mod_x_choice.on_selection_changed(move |event| {
            if let Some(idx) = event.get_selection() {
                let _ = tx.send(ConfigMessage::SetModXCC(idx as u8));
                let mut c = cfg.borrow_mut();
                c.mod_x_cc = idx as u8;
                c.save();
            }
        });
    }

    // Mod Y mode
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        mod_y_choice.on_selection_changed(move |event| {
            if let Some(idx) = event.get_selection() {
                let mode = if idx == 0 {
                    ModYMode::PitchBend
                } else {
                    ModYMode::ControlChange((idx - 1) as u8)
                };
                let _ = tx.send(ConfigMessage::SetModYMode(mode));
                let mut c = cfg.borrow_mut();
                c.mod_y_mode = AppConfig::mod_y_mode_string(&mode);
                c.save();
            }
        });
    }

    // Left Trigger CC
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        left_trigger_choice.on_selection_changed(move |event| {
            if let Some(idx) = event.get_selection() {
                let _ = tx.send(ConfigMessage::SetLeftTriggerCC(idx as u8));
                let mut c = cfg.borrow_mut();
                c.left_trigger_cc = idx as u8;
                c.save();
            }
        });
    }

    // Right Trigger CC
    {
        let tx = config_tx.clone();
        let cfg = config.clone();
        right_trigger_choice.on_selection_changed(move |event| {
            if let Some(idx) = event.get_selection() {
                let _ = tx.send(ConfigMessage::SetRightTriggerCC(idx as u8));
                let mut c = cfg.borrow_mut();
                c.right_trigger_cc = idx as u8;
                c.save();
            }
        });
    }

    WindowParts {
        frame,
        midi_port_choice,
        status_bar,
        note_label,
        octave_spin,
    }
}
