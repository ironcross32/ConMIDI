#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModYMode {
    PitchBend,
    ControlChange(u8),
}

#[derive(Debug, Clone)]
pub struct MappingConfig {
    pub stick_swap: bool,
    pub mod_x_cc: u8,
    pub mod_y_mode: ModYMode,
    pub left_trigger_cc: u8,
    pub right_trigger_cc: u8,
    pub channel: u8,
}

impl Default for MappingConfig {
    fn default() -> Self {
        Self {
            stick_swap: false,
            mod_x_cc: 1,       // CC1 Mod Wheel
            mod_y_mode: ModYMode::PitchBend,
            left_trigger_cc: 64,  // CC64 Sustain
            right_trigger_cc: 11, // CC11 Expression
            channel: 1,  // MIDI channel 1
        }
    }
}

/// Convert a stick Y axis value (-1.0 to 1.0) to a 14-bit pitch bend value.
/// Center (0.0) = 8192, full down (-1.0) = 0, full up (1.0) = 16383.
pub fn stick_y_to_pitch_bend(y: f64) -> u16 {
    let clamped = y.clamp(-1.0, 1.0);
    ((clamped * 8191.0) + 8192.0).round() as u16
}

/// Convert a stick X axis value (-1.0 to 1.0) to a CC value (0-127).
/// Center (0.0) = 0, full deflection (±1.0) = 127.
pub fn stick_x_to_cc(x: f64) -> u8 {
    let magnitude = x.abs().clamp(0.0, 1.0);
    (magnitude * 127.0).round() as u8
}

/// Convert a trigger value (0.0 to 1.0) to a CC value (0-127).
pub fn trigger_to_cc(value: f64) -> u8 {
    let clamped = value.clamp(0.0, 1.0);
    (clamped * 127.0).round() as u8
}
