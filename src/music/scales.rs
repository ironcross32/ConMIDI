use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scale {
    Chromatic,
    Major,
    NaturalMinor,
    HarmonicMinor,
    MelodicMinor,
    MajorPentatonic,
    MinorPentatonic,
    Blues,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    Locrian,
    WholeTone,
    Diminished,
}

impl Scale {
    pub const ALL: [Scale; 15] = [
        Scale::Chromatic,
        Scale::Major,
        Scale::NaturalMinor,
        Scale::HarmonicMinor,
        Scale::MelodicMinor,
        Scale::MajorPentatonic,
        Scale::MinorPentatonic,
        Scale::Blues,
        Scale::Dorian,
        Scale::Phrygian,
        Scale::Lydian,
        Scale::Mixolydian,
        Scale::Locrian,
        Scale::WholeTone,
        Scale::Diminished,
    ];

    pub fn intervals(self) -> &'static [u8] {
        match self {
            Self::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            Self::Major => &[0, 2, 4, 5, 7, 9, 11],
            Self::NaturalMinor => &[0, 2, 3, 5, 7, 8, 10],
            Self::HarmonicMinor => &[0, 2, 3, 5, 7, 8, 11],
            Self::MelodicMinor => &[0, 2, 3, 5, 7, 9, 11],
            Self::MajorPentatonic => &[0, 2, 4, 7, 9],
            Self::MinorPentatonic => &[0, 3, 5, 7, 10],
            Self::Blues => &[0, 3, 5, 6, 7, 10],
            Self::Dorian => &[0, 2, 3, 5, 7, 9, 10],
            Self::Phrygian => &[0, 1, 3, 5, 7, 8, 10],
            Self::Lydian => &[0, 2, 4, 6, 7, 9, 11],
            Self::Mixolydian => &[0, 2, 4, 5, 7, 9, 10],
            Self::Locrian => &[0, 1, 3, 5, 6, 8, 10],
            Self::WholeTone => &[0, 2, 4, 6, 8, 10],
            Self::Diminished => &[0, 2, 3, 5, 6, 8, 9, 11],
        }
    }

    pub fn degree_count(self) -> usize {
        self.intervals().len()
    }
}

impl fmt::Display for Scale {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Chromatic => write!(f, "Chromatic"),
            Self::Major => write!(f, "Major"),
            Self::NaturalMinor => write!(f, "Natural Minor"),
            Self::HarmonicMinor => write!(f, "Harmonic Minor"),
            Self::MelodicMinor => write!(f, "Melodic Minor"),
            Self::MajorPentatonic => write!(f, "Major Pentatonic"),
            Self::MinorPentatonic => write!(f, "Minor Pentatonic"),
            Self::Blues => write!(f, "Blues"),
            Self::Dorian => write!(f, "Dorian"),
            Self::Phrygian => write!(f, "Phrygian"),
            Self::Lydian => write!(f, "Lydian"),
            Self::Mixolydian => write!(f, "Mixolydian"),
            Self::Locrian => write!(f, "Locrian"),
            Self::WholeTone => write!(f, "Whole Tone"),
            Self::Diminished => write!(f, "Diminished"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootNote {
    C,
    Cs,
    D,
    Ds,
    E,
    F,
    Fs,
    G,
    Gs,
    A,
    As,
    B,
}

impl RootNote {
    pub const ALL: [RootNote; 12] = [
        RootNote::C,
        RootNote::Cs,
        RootNote::D,
        RootNote::Ds,
        RootNote::E,
        RootNote::F,
        RootNote::Fs,
        RootNote::G,
        RootNote::Gs,
        RootNote::A,
        RootNote::As,
        RootNote::B,
    ];

    pub fn semitone_offset(self) -> u8 {
        match self {
            Self::C => 0,
            Self::Cs => 1,
            Self::D => 2,
            Self::Ds => 3,
            Self::E => 4,
            Self::F => 5,
            Self::Fs => 6,
            Self::G => 7,
            Self::Gs => 8,
            Self::A => 9,
            Self::As => 10,
            Self::B => 11,
        }
    }
}

impl fmt::Display for RootNote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::C => write!(f, "C"),
            Self::Cs => write!(f, "C#"),
            Self::D => write!(f, "D"),
            Self::Ds => write!(f, "D#"),
            Self::E => write!(f, "E"),
            Self::F => write!(f, "F"),
            Self::Fs => write!(f, "F#"),
            Self::G => write!(f, "G"),
            Self::Gs => write!(f, "G#"),
            Self::A => write!(f, "A"),
            Self::As => write!(f, "A#"),
            Self::B => write!(f, "B"),
        }
    }
}

/// Format a MIDI note number as a note name with octave (e.g. "C4", "F#5").
pub fn midi_note_name(note: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let octave = (note / 12) as i8 - 1;
    let name = NAMES[(note % 12) as usize];
    format!("{name}{octave}")
}
