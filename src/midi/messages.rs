/// Build a MIDI Note On message.
pub fn note_on(channel: u8, note: u8, velocity: u8) -> [u8; 3] {
    [0x90 | (channel & 0x0F), note & 0x7F, velocity & 0x7F]
}

/// Build a MIDI Note Off message.
pub fn note_off(channel: u8, note: u8, velocity: u8) -> [u8; 3] {
    [0x80 | (channel & 0x0F), note & 0x7F, velocity & 0x7F]
}

/// Build a MIDI Control Change message.
pub fn control_change(channel: u8, cc: u8, value: u8) -> [u8; 3] {
    [0xB0 | (channel & 0x0F), cc & 0x7F, value & 0x7F]
}

/// Build a MIDI Pitch Bend message (14-bit, center = 8192).
pub fn pitch_bend(channel: u8, value: u16) -> [u8; 3] {
    let value = value.min(0x3FFF);
    let lsb = (value & 0x7F) as u8;
    let msb = ((value >> 7) & 0x7F) as u8;
    [0xE0 | (channel & 0x0F), lsb, msb]
}

/// Build a MIDI Channel Aftertouch (Channel Pressure) message.
pub fn channel_aftertouch(channel: u8, pressure: u8) -> [u8; 2] {
    [0xD0 | (channel & 0x0F), pressure & 0x7F]
}

/// Build an All Notes Off message (CC 123).
pub fn all_notes_off(channel: u8) -> [u8; 3] {
    control_change(channel, 123, 0)
}
