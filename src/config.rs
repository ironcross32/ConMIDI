use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::controller::mapping::ModYMode;
use crate::music::scales::{RootNote, Scale};

#[derive(Debug, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub midi_port: Option<String>,
    #[serde(default = "default_octave")]
    pub octave: i8,
    #[serde(default = "default_root_note")]
    pub root_note: String,
    #[serde(default = "default_scale")]
    pub scale: String,
    #[serde(default = "default_channel")]
    pub channel: u8,
    #[serde(default)]
    pub stick_swap: bool,
    #[serde(default = "default_mod_x_cc")]
    pub mod_x_cc: u8,
    #[serde(default = "default_mod_y_mode")]
    pub mod_y_mode: String,
    #[serde(default = "default_left_trigger_cc")]
    pub left_trigger_cc: u8,
    #[serde(default = "default_right_trigger_cc")]
    pub right_trigger_cc: u8,
    #[serde(default = "default_ring1")]
    pub ring1: u8,
    #[serde(default = "default_ring2")]
    pub ring2: u8,
    #[serde(default)]
    pub fixed_velocity: bool,
    #[serde(default = "default_velocity")]
    pub velocity_value: u8,
    #[serde(default = "default_velocity")]
    pub release_velocity_value: u8,
    #[serde(default)]
    pub use_aftertouch: bool,
}

fn default_octave() -> i8 { 4 }
fn default_root_note() -> String { "C".to_string() }
fn default_scale() -> String { "Major".to_string() }
fn default_channel() -> u8 { 1 }
fn default_mod_x_cc() -> u8 { 1 }
fn default_mod_y_mode() -> String { "PitchBend".to_string() }
fn default_left_trigger_cc() -> u8 { 64 }
fn default_right_trigger_cc() -> u8 { 11 }
fn default_ring1() -> u8 { 10 }
fn default_ring2() -> u8 { 15 }
fn default_velocity() -> u8 { 64 }

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            midi_port: None,
            octave: 4,
            root_note: "C".to_string(),
            scale: "Major".to_string(),
            channel: 1,
            stick_swap: false,
            mod_x_cc: 1,
            mod_y_mode: "PitchBend".to_string(),
            left_trigger_cc: 64,
            right_trigger_cc: 11,
            ring1: 10,
            ring2: 15,
            fixed_velocity: false,
            velocity_value: 64,
            release_velocity_value: 64,
            use_aftertouch: false,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        let base = if cfg!(windows) {
            dirs::config_local_dir()
        } else {
            dirs::config_dir()
        };
        base.map(|d| d.join("conmidi").join("config.toml"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(contents) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        toml::from_str(&contents).unwrap_or_default()
    }

    pub fn save(&self) {
        let Some(path) = Self::config_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(s) = toml::to_string_pretty(self) {
            let _ = std::fs::write(&path, s);
        }
    }

    pub fn parse_root_note(&self) -> RootNote {
        match self.root_note.as_str() {
            "C" => RootNote::C,
            "C#" => RootNote::Cs,
            "D" => RootNote::D,
            "D#" => RootNote::Ds,
            "E" => RootNote::E,
            "F" => RootNote::F,
            "F#" => RootNote::Fs,
            "G" => RootNote::G,
            "G#" => RootNote::Gs,
            "A" => RootNote::A,
            "A#" => RootNote::As,
            "B" => RootNote::B,
            _ => RootNote::C,
        }
    }

    pub fn parse_scale(&self) -> Scale {
        match self.scale.as_str() {
            "Chromatic" => Scale::Chromatic,
            "Major" => Scale::Major,
            "Natural Minor" => Scale::NaturalMinor,
            "Harmonic Minor" => Scale::HarmonicMinor,
            "Melodic Minor" => Scale::MelodicMinor,
            "Major Pentatonic" => Scale::MajorPentatonic,
            "Minor Pentatonic" => Scale::MinorPentatonic,
            "Blues" => Scale::Blues,
            "Dorian" => Scale::Dorian,
            "Phrygian" => Scale::Phrygian,
            "Lydian" => Scale::Lydian,
            "Mixolydian" => Scale::Mixolydian,
            "Locrian" => Scale::Locrian,
            "Whole Tone" => Scale::WholeTone,
            "Diminished" => Scale::Diminished,
            _ => Scale::Major,
        }
    }

    pub fn parse_mod_y_mode(&self) -> ModYMode {
        if self.mod_y_mode == "PitchBend" {
            return ModYMode::PitchBend;
        }
        // Try parsing "CC<n>" pattern
        if let Some(rest) = self.mod_y_mode.strip_prefix("CC") {
            // Take only leading digits
            let num_str: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(cc) = num_str.parse::<u8>() {
                return ModYMode::ControlChange(cc);
            }
        }
        ModYMode::PitchBend
    }

    pub fn root_note_index(&self) -> usize {
        RootNote::ALL
            .iter()
            .position(|r| r.to_string() == self.root_note)
            .unwrap_or(0)
    }

    pub fn scale_index(&self) -> usize {
        Scale::ALL
            .iter()
            .position(|s| s.to_string() == self.scale)
            .unwrap_or(1) // Major is at index 1
    }

    pub fn mod_y_choice_index(&self) -> usize {
        match self.parse_mod_y_mode() {
            ModYMode::PitchBend => 0,
            ModYMode::ControlChange(cc) => (cc as usize) + 1,
        }
    }

    /// Encode a ModYMode to the string stored in config.
    pub fn mod_y_mode_string(mode: &ModYMode) -> String {
        match mode {
            ModYMode::PitchBend => "PitchBend".to_string(),
            ModYMode::ControlChange(cc) => format!("CC{cc}"),
        }
    }
}
