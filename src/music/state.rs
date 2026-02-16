use std::f64::consts::TAU;
use std::time::Instant;

use super::scales::{RootNote, Scale};

/// Radial hysteresis: once inside a ring, must pull back this much further to exit.
const RING_HYSTERESIS: f64 = 0.03;
/// Angular offset: rotate zone origin so root note starts at ~11 o'clock instead of noon.
/// TAU/12 = 30 degrees counter-clockwise.
const ANGLE_OFFSET: f64 = TAU / 12.0;
/// Angular hysteresis in radians (~3 degrees)
const ZONE_HYSTERESIS: f64 = 0.052;

/// Minimum transit time (seconds) for max velocity (127).
const VELOCITY_TIME_MIN: f64 = 0.005;
/// Maximum transit time (seconds) for min velocity (1).
const VELOCITY_TIME_MAX: f64 = 0.200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MidiAction {
    NoteOff { note: u8, velocity: u8, channel: u8 },
    NoteOn { note: u8, velocity: u8, channel: u8 },
    ChannelAftertouch { pressure: u8, channel: u8 },
}

/// Map a transit time (seconds between two ring crossings) to a MIDI velocity 1-127.
/// Faster crossing = higher velocity.
fn time_to_velocity(seconds: f64) -> u8 {
    if seconds <= VELOCITY_TIME_MIN {
        return 127;
    }
    if seconds >= VELOCITY_TIME_MAX {
        return 1;
    }
    // Linear interpolation: min_time -> 127, max_time -> 1
    let t = (seconds - VELOCITY_TIME_MIN) / (VELOCITY_TIME_MAX - VELOCITY_TIME_MIN);
    let vel = 127.0 - t * 126.0;
    (vel as u8).clamp(1, 127)
}

pub struct NoteState {
    pub scale: Scale,
    pub root: RootNote,
    pub base_octave: i8,
    pub channel: u8,
    octave_shift: i8,
    l1_was_pressed: bool,
    r1_was_pressed: bool,
    prev_angle: Option<f64>,
    current_zone: Option<usize>,
    /// Octave offset accumulated from zone wrapping (last->first = +1, first->last = -1)
    rotation_offset: i8,
    /// Whether a note was playing when L1/R1 was pressed (for temp vs permanent shift)
    note_playing_on_l1: bool,
    note_playing_on_r1: bool,
    /// Currently sounding MIDI note (monophonic)
    current_midi_note: Option<u8>,

    // ── Two-ring velocity & aftertouch fields ──

    /// Timestamp when stick crossed Ring 1 outward (for onset velocity measurement)
    ring1_enter_time: Option<Instant>,
    /// Timestamp when stick crossed Ring 2 inward (for release velocity measurement)
    ring2_exit_time: Option<Instant>,
    /// Velocity from last note-on (reused for legato zone changes)
    onset_velocity: u8,
    /// Whether stick is currently in Ring 2+ (note active zone)
    in_ring2: bool,
    /// Latched Ring 1 state for hysteresis
    past_ring1: bool,

    // ── Configurable ring thresholds ──

    /// Inner ring boundary (fraction 0..1): below this is deadzone.
    pub ring1: f64,
    /// Outer ring boundary (fraction 0..1): at or above this a note is active.
    pub ring2: f64,

    // ── Configurable fields set from UI ──

    pub use_fixed_velocity: bool,
    pub fixed_velocity: u8,
    pub fixed_release_velocity: u8,
    pub use_aftertouch: bool,
    /// Previous aftertouch value (for change detection)
    prev_aftertouch: u8,
}

impl NoteState {
    pub fn new() -> Self {
        Self {
            scale: Scale::Major,
            root: RootNote::C,
            base_octave: 4,
            channel: 1,
            octave_shift: 0,
            l1_was_pressed: false,
            r1_was_pressed: false,
            prev_angle: None,
            current_zone: None,
            rotation_offset: 0,
            note_playing_on_l1: false,
            note_playing_on_r1: false,
            current_midi_note: None,
            ring1_enter_time: None,
            ring2_exit_time: None,
            onset_velocity: 64,
            in_ring2: false,
            past_ring1: false,
            ring1: 0.10,
            ring2: 0.15,
            use_fixed_velocity: false,
            fixed_velocity: 64,
            fixed_release_velocity: 64,
            use_aftertouch: false,
            prev_aftertouch: 0,
        }
    }

    pub fn reset(&mut self) {
        self.octave_shift = 0;
        self.prev_angle = None;
        self.current_zone = None;
        self.rotation_offset = 0;
        self.l1_was_pressed = false;
        self.r1_was_pressed = false;
        self.note_playing_on_l1 = false;
        self.note_playing_on_r1 = false;
        self.current_midi_note = None;
        self.ring1_enter_time = None;
        self.ring2_exit_time = None;
        self.onset_velocity = 64;
        self.in_ring2 = false;
        self.past_ring1 = false;
        self.prev_aftertouch = 0;
    }

    /// Silence the current note, returning a NoteOff action if one was playing.
    pub fn silence(&mut self) -> Vec<MidiAction> {
        let mut actions = Vec::new();
        if let Some(note) = self.current_midi_note.take() {
            actions.push(MidiAction::NoteOff {
                note,
                velocity: 64,
                channel: self.channel,
            });
        }
        self.prev_angle = None;
        self.current_zone = None;
        self.in_ring2 = false;
        self.past_ring1 = false;
        self.ring1_enter_time = None;
        self.ring2_exit_time = None;
        self.prev_aftertouch = 0;
        actions
    }

    /// Compute the onset velocity for a note-on event.
    fn compute_onset_velocity(&self) -> u8 {
        if self.use_fixed_velocity {
            return self.fixed_velocity;
        }
        match self.ring1_enter_time {
            Some(t) => time_to_velocity(t.elapsed().as_secs_f64()),
            None => 127, // jumped past both rings in one frame
        }
    }

    /// Compute the release velocity for a note-off event.
    fn compute_release_velocity(&self) -> u8 {
        if self.use_fixed_velocity {
            return self.fixed_release_velocity;
        }
        match self.ring2_exit_time {
            Some(t) => time_to_velocity(t.elapsed().as_secs_f64()),
            None => 127, // jumped past both rings in one frame
        }
    }

    /// Compute aftertouch pressure from stick distance (only meaningful in Ring 2+).
    fn compute_aftertouch(&self, distance: f64) -> u8 {
        let pressure = ((distance - self.ring2) / (1.0 - self.ring2)) * 127.0;
        (pressure as u8).clamp(0, 127)
    }

    /// Update note state from controller input. Returns MIDI actions to send.
    ///
    /// `rx`, `ry`: note stick X/Y (-1.0 to 1.0)
    /// `l1`, `r1`: bumper button states
    pub fn update(&mut self, rx: f64, ry: f64, l1: bool, r1: bool) -> Vec<MidiAction> {
        let mut actions = Vec::new();
        let degree_count = self.scale.degree_count();

        let distance = (rx * rx + ry * ry).sqrt();

        // Determine which ring zone the stick is in (with hysteresis)
        let was_in_ring2 = self.in_ring2;
        let was_past_ring1 = self.past_ring1;

        let now_past_ring1 = if self.past_ring1 {
            distance >= (self.ring1 - RING_HYSTERESIS)
        } else {
            distance >= self.ring1
        };
        let now_in_ring2 = if self.in_ring2 {
            distance >= (self.ring2 - RING_HYSTERESIS)
        } else {
            distance >= self.ring2
        };
        self.past_ring1 = now_past_ring1;

        // ── Ring 1 transitions ──
        if now_past_ring1 && !was_past_ring1 {
            // Crossed Ring 1 outward: start timing for velocity
            self.ring1_enter_time = Some(Instant::now());
        }
        if !now_past_ring1 && was_past_ring1 && !was_in_ring2 {
            // Fell back below Ring 1 without reaching Ring 2: cancel timing
            self.ring1_enter_time = None;
        }

        // ── Ring 2 outward transition (note on) ──
        if now_in_ring2 && !was_in_ring2 {
            self.in_ring2 = true;
            // Compute velocity from Ring 1→Ring 2 transit time
            self.onset_velocity = self.compute_onset_velocity();
            self.ring1_enter_time = None; // consumed
        }

        // ── Ring 2 inward transition (start release timing) ──
        if !now_in_ring2 && was_in_ring2 {
            self.in_ring2 = false;
            self.ring2_exit_time = Some(Instant::now());
        }

        // ── Ring 1 inward transition (note off) ──
        if !now_past_ring1 && was_in_ring2 {
            // Fast snap-back: jumped from Ring 2+ to below Ring 1 in one frame
            // ring2_exit_time was just set above (or might be None if truly instant)
            // Either way, this is the fastest possible release
            if let Some(note) = self.current_midi_note.take() {
                let release_vel = self.compute_release_velocity();
                actions.push(MidiAction::NoteOff {
                    note,
                    velocity: release_vel,
                    channel: self.channel,
                });
            }
            self.ring2_exit_time = None;
            self.prev_angle = None;
            self.current_zone = None;
            self.prev_aftertouch = 0;
        } else if !now_past_ring1 && !was_in_ring2 && was_past_ring1 {
            // Was between Ring 1 and Ring 2 (release traversal), now crossed Ring 1 inward
            if let Some(note) = self.current_midi_note.take() {
                let release_vel = self.compute_release_velocity();
                actions.push(MidiAction::NoteOff {
                    note,
                    velocity: release_vel,
                    channel: self.channel,
                });
            }
            self.ring2_exit_time = None;
            self.prev_angle = None;
            self.current_zone = None;
            self.prev_aftertouch = 0;
        }

        // ── Note selection (only when in Ring 2+) ──
        let note_playing = self.in_ring2;

        if !note_playing && !now_past_ring1 {
            // Fully in deadzone: ensure state is clean
            // (note-off already handled above)
        }

        if self.in_ring2 {
            // Angle: atan2(x, -y) gives 0 at top (12 o'clock), increasing clockwise
            let angle = rx.atan2(-ry);
            // Normalize to 0..TAU, then apply offset so root note is centered at ~11 o'clock.
            // Half a zone width centers zone 0 on noon; ANGLE_OFFSET then rotates to 11 o'clock.
            let angle = if angle < 0.0 { angle + TAU } else { angle };
            let zone_size = TAU / degree_count as f64;
            let angle = (angle + ANGLE_OFFSET + zone_size / 2.0) % TAU;
            let raw_zone = (angle / zone_size).floor() as usize % degree_count;

            // Save previous zone for wrap detection
            let prev_zone = self.current_zone;

            let zone = if let Some(prev_z) = prev_zone {
                // Check if we're solidly in a new zone (past hysteresis boundary)
                let zone_center = (raw_zone as f64 + 0.5) * zone_size;
                let dist_to_center = {
                    let d = (angle - zone_center).abs();
                    d.min(TAU - d)
                };
                if raw_zone != prev_z && dist_to_center < (zone_size / 2.0 - ZONE_HYSTERESIS) {
                    raw_zone
                } else {
                    prev_z
                }
            } else {
                raw_zone
            };

            self.current_zone = Some(zone);

            // Octave wrapping: detect zone transitions that cross the scale boundary.
            if let Some(prev_z) = prev_zone {
                if prev_z == degree_count - 1 && zone == 0 {
                    // Clockwise wrap: last zone -> first zone = octave up
                    self.rotation_offset = (self.rotation_offset + 1).min(8);
                } else if prev_z == 0 && zone == degree_count - 1 {
                    // Counter-clockwise wrap: first zone -> last zone = octave down
                    self.rotation_offset = (self.rotation_offset - 1).max(-8);
                }
            }

            self.prev_angle = Some(angle);

            // Compute MIDI note
            let effective_octave =
                (self.base_octave + self.octave_shift + self.rotation_offset).clamp(0, 8);
            // Normalize rotation_offset so it never accumulates beyond the clamped octave.
            // Without this, hitting the ceiling requires many reverse rotations to "unwind".
            self.rotation_offset = effective_octave - self.base_octave - self.octave_shift;
            let intervals = self.scale.intervals();
            let interval = intervals[zone % intervals.len()] as i16;
            let midi_note =
                (12 + effective_octave as i16 * 12 + self.root.semitone_offset() as i16 + interval)
                    .clamp(12, 108) as u8;

            // If note changed (zone change while in Ring 2), do legato transition
            if self.current_midi_note != Some(midi_note) {
                if let Some(old_note) = self.current_midi_note.take() {
                    // Legato release: use fixed 64 for zone transitions
                    actions.push(MidiAction::NoteOff {
                        note: old_note,
                        velocity: 64,
                        channel: self.channel,
                    });
                }
                actions.push(MidiAction::NoteOn {
                    note: midi_note,
                    velocity: self.onset_velocity,
                    channel: self.channel,
                });
                self.current_midi_note = Some(midi_note);
            }

            // ── Channel aftertouch ──
            if self.use_aftertouch {
                let at = self.compute_aftertouch(distance);
                if at != self.prev_aftertouch {
                    actions.push(MidiAction::ChannelAftertouch {
                        pressure: at,
                        channel: self.channel,
                    });
                    self.prev_aftertouch = at;
                }
            }
        }

        // L1/R1 -> octave shifting (edge-triggered)
        // L1 press edge
        if l1 && !self.l1_was_pressed {
            self.note_playing_on_l1 = note_playing;
            if note_playing {
                self.octave_shift -= 1;
            } else {
                self.base_octave = (self.base_octave - 1).max(0);
            }
        }
        // L1 release edge
        if !l1 && self.l1_was_pressed && self.note_playing_on_l1 {
            self.octave_shift += 1;
        }

        // R1 press edge
        if r1 && !self.r1_was_pressed {
            self.note_playing_on_r1 = note_playing;
            if note_playing {
                self.octave_shift += 1;
            } else {
                self.base_octave = (self.base_octave + 1).min(8);
            }
        }
        // R1 release edge
        if !r1 && self.r1_was_pressed && self.note_playing_on_r1 {
            self.octave_shift -= 1;
        }

        self.l1_was_pressed = l1;
        self.r1_was_pressed = r1;

        actions
    }

    pub fn current_note(&self) -> Option<u8> {
        self.current_midi_note
    }

    pub fn base_octave(&self) -> i8 {
        self.base_octave
    }
}
