# ConMIDI

ConMIDI turns an Xbox-compatible game controller into a MIDI instrument. Push the right stick in a direction to play a note; rotate it clockwise to ascend the scale, counter-clockwise to descend. The left stick sends pitch bend and modulation, and the triggers send configurable MIDI CCs. Output is routed through a virtual MIDI cable (such as [loopMIDI](https://www.tobias-erichsen.de/software/loopmidi.html)) into any DAW.

## Features

- **Note input via right stick** -- monophonic, with zones arranged around the stick matching scale degrees. Rotating through a full circle advances or retreats by one octave.
- **Two-ring velocity** -- push the stick gently for soft notes, quickly for loud ones. Ring thresholds are configurable.
- **Pitch bend and modulation** on the left stick (X = mod wheel, Y = pitch bend by default, both configurable).
- **Trigger CCs** -- left and right triggers send independent MIDI CCs (default: sustain and expression).
- **Bumper octave shift** -- L1/R1 shift octave temporarily while held during a note, or permanently when no note is playing.
- **Channel aftertouch** from stick distance past the note activation ring.
- **Configurable scales** -- Chromatic, Major, Natural Minor, Harmonic Minor, Melodic Minor, Pentatonic, Blues, modes, Whole Tone, Diminished.
- **Persistent configuration** -- all settings are saved to a TOML file and restored on next launch, including automatic MIDI port reconnection.
- **Accessible UI** -- status bar is registered as a proper wxWidgets status bar for screen reader compatibility.

## Supported platforms

ConMIDI currently targets **Windows** (7 and later). The gamepad backend uses XInput, which provides background input regardless of window focus -- essential when a DAW is in the foreground. Non-Xbox controllers such as DualSense work via [DS4Windows](https://ds4-windows.com/).

The underlying libraries (wxdragon, gilrs, midir) are cross-platform, and the application code uses platform-adaptive config paths (`%LOCALAPPDATA%` on Windows, `~/.config` on Linux, `~/Library/Application Support` on macOS). Linux and macOS support would require switching the gilrs feature from `xinput` to the platform default and testing the build.

## Prerequisites

- **Rust** (1.85+ for edition 2024) -- install via [rustup](https://rustup.rs/)
- **CMake** and **Ninja** -- required by the wxdragon-sys build script to compile wxWidgets from source
- **Visual Studio Build Tools** (Windows) -- the MSVC C/C++ compiler is needed by cmake

### Installing CMake and Ninja on Windows

If you have [Scoop](https://scoop.sh/):

```
scoop install cmake ninja
```

Or with [Chocolatey](https://chocolatey.org/):

```
choco install cmake ninja
```

Or download directly from [cmake.org](https://cmake.org/download/) and [ninja-build.org](https://ninja-build.org/). Ensure both are on your PATH.

### Installing Visual Studio Build Tools

Install the "Desktop development with C++" workload from [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/).

## Building

```
cargo build --release
```

The first build takes several minutes as wxWidgets is compiled from source. Subsequent builds are fast.

The resulting binary is at `target/release/conmidi.exe`.

## Configuration

Settings are saved automatically to:

| Platform | Path |
|----------|------|
| Windows  | `%LOCALAPPDATA%\conmidi\config.toml` |
| Linux    | `~/.config/conmidi/config.toml` |
| macOS    | `~/Library/Application Support/conmidi/config.toml` |

The file is human-editable TOML. Example:

```toml
octave = 4
root_note = "C"
scale = "Major"
channel = 1
ring1 = 10
ring2 = 15
mod_y_mode = "PitchBend"
midi_port = "loopMIDI Port 1"
```

## Usage

1. Connect an Xbox controller (or a supported controller via DS4Windows).
2. Launch ConMIDI.
3. Select your virtual MIDI port from the dropdown (e.g., loopMIDI).
4. In your DAW, set the MIDI input to the same virtual port.
5. Push the right stick to play notes.

## License

See LICENSE file.
