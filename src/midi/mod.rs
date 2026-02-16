pub mod messages;

use midir::{MidiOutput, MidiOutputConnection};

enum MidiState {
    Disconnected(MidiOutput),
    Connected(MidiOutputConnection),
    /// Temporary state during connect/disconnect transitions
    Transitioning,
}

pub struct MidiEngine {
    state: MidiState,
}

impl MidiEngine {
    pub fn new() -> Result<Self, midir::InitError> {
        let output = MidiOutput::new("ConMIDI")?;
        Ok(Self {
            state: MidiState::Disconnected(output),
        })
    }

    pub fn list_ports(&self) -> Vec<String> {
        let output = match &self.state {
            MidiState::Disconnected(out) => out,
            _ => return Vec::new(),
        };
        output
            .ports()
            .iter()
            .filter_map(|p| output.port_name(p).ok())
            .collect()
    }

    pub fn connect(&mut self, port_idx: usize) -> Result<String, String> {
        // Take ownership of current state
        let prev = std::mem::replace(&mut self.state, MidiState::Transitioning);

        let output = match prev {
            MidiState::Disconnected(out) => out,
            MidiState::Connected(conn) => conn.close(),
            MidiState::Transitioning => return Err("Invalid state".into()),
        };

        let ports = output.ports();
        let port = ports
            .get(port_idx)
            .ok_or_else(|| "Port index out of range".to_string())?;
        let port_name = output
            .port_name(port)
            .unwrap_or_else(|_| "Unknown".into());

        match output.connect(port, "ConMIDI Output") {
            Ok(conn) => {
                self.state = MidiState::Connected(conn);
                Ok(port_name)
            }
            Err(e) => {
                let msg = format!("Failed to connect: {e}");
                self.state = MidiState::Disconnected(e.into_inner());
                Err(msg)
            }
        }
    }

    pub fn disconnect(&mut self) {
        let prev = std::mem::replace(&mut self.state, MidiState::Transitioning);
        let output = match prev {
            MidiState::Connected(conn) => conn.close(),
            MidiState::Disconnected(out) => out,
            MidiState::Transitioning => return,
        };
        self.state = MidiState::Disconnected(output);
    }

    pub fn send(&mut self, msg: &[u8]) -> Result<(), String> {
        match &mut self.state {
            MidiState::Connected(conn) => {
                conn.send(msg).map_err(|e| format!("MIDI send error: {e}"))
            }
            _ => Ok(()), // Silently ignore when disconnected
        }
    }

    #[allow(dead_code)]
    pub fn is_connected(&self) -> bool {
        matches!(self.state, MidiState::Connected(_))
    }

    /// Re-create the MidiOutput to refresh the port list.
    pub fn refresh_ports(&mut self) -> Result<Vec<String>, String> {
        let prev = std::mem::replace(&mut self.state, MidiState::Transitioning);
        // Close any existing connection
        match prev {
            MidiState::Connected(conn) => {
                let _ = conn.close();
            }
            MidiState::Disconnected(_) => {}
            MidiState::Transitioning => {}
        }
        // Create fresh MidiOutput
        let output =
            MidiOutput::new("ConMIDI").map_err(|e| format!("Failed to init MIDI: {e}"))?;
        let names: Vec<String> = output
            .ports()
            .iter()
            .filter_map(|p| output.port_name(p).ok())
            .collect();
        self.state = MidiState::Disconnected(output);
        Ok(names)
    }
}
