use crate::Error;
use crate::protocol::sysex::extract_sysex_messages;
use std::sync::mpsc;
use std::time::Duration;

/// Abstraction over a MIDI device (or any byte stream).
/// `MidirInputPort` and `MidirOutputPort` implement this for real hardware;
/// `MockMidiPort` implements it for tests.
pub trait MidiPort: Send {
    fn write(&mut self, data: &[u8]) -> Result<(), Error>;

    /// Return any bytes currently available. Blocks briefly (≤300 ms) waiting
    /// for the first byte, then returns immediately if nothing more arrives.
    fn read_available(&mut self) -> Result<Vec<u8>, Error>;

    /// Read and return any complete SysEx messages currently available.
    fn read_sysex(&mut self) -> Result<Vec<Vec<u8>>, Error> {
        let data = self.read_available()?;
        Ok(extract_sysex_messages(&data))
    }
}

// ── Mock port (tests) ─────────────────────────────────────────────────────────

pub struct MockMidiPort {
    pub input:  std::collections::VecDeque<u8>,
    pub output: Vec<u8>,
}

impl MockMidiPort {
    pub fn new() -> Self {
        Self { input: std::collections::VecDeque::new(), output: Vec::new() }
    }

    pub fn feed(&mut self, data: &[u8]) {
        self.input.extend(data);
    }
}

impl MidiPort for MockMidiPort {
    fn write(&mut self, data: &[u8]) -> Result<(), Error> {
        self.output.extend_from_slice(data);
        Ok(())
    }

    fn read_available(&mut self) -> Result<Vec<u8>, Error> {
        Ok(self.input.drain(..).collect())
    }
}

// ── midir-backed ports ────────────────────────────────────────────────────────

/// Input port backed by midir. The midir callback thread feeds a channel;
/// `read_available` drains it with a 300 ms timeout — matching the old
/// select()-based timing without any platform-specific syscalls.
pub struct MidirInputPort {
    rx: mpsc::Receiver<Vec<u8>>,
    /// Keeps the connection alive; dropping it would stop the callback thread.
    _conn: midir::MidiInputConnection<()>,
}

impl MidiPort for MidirInputPort {
    fn write(&mut self, _data: &[u8]) -> Result<(), Error> {
        Err(Error::Io(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "cannot write to an input port",
        )))
    }

    fn read_available(&mut self) -> Result<Vec<u8>, Error> {
        let mut all = Vec::new();
        // Block up to 300 ms for the first message.
        match self.rx.recv_timeout(Duration::from_millis(300)) {
            Ok(bytes) => all.extend(bytes),
            Err(mpsc::RecvTimeoutError::Timeout) => return Ok(vec![]),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(Error::DeviceDisconnected),
        }
        // Drain any additional messages that arrived in the same batch.
        loop {
            match self.rx.try_recv() {
                Ok(bytes) => all.extend(bytes),
                Err(_) => break,
            }
        }
        Ok(all)
    }
}

pub struct MidirOutputPort {
    conn: midir::MidiOutputConnection,
}

impl MidiPort for MidirOutputPort {
    fn write(&mut self, data: &[u8]) -> Result<(), Error> {
        self.conn.send(data).map_err(|e| {
            Error::Io(std::io::Error::new(std::io::ErrorKind::BrokenPipe, e.to_string()))
        })
    }

    fn read_available(&mut self) -> Result<Vec<u8>, Error> {
        Ok(vec![])
    }
}

// ── Port enumeration and auto-detection ───────────────────────────────────────

fn midir_init_err(e: impl std::fmt::Display) -> Error {
    Error::Io(std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))
}

/// Return the names of all available MIDI input ports.
pub fn list_input_port_names() -> Result<Vec<String>, Error> {
    let midi = midir::MidiInput::new("thr10-list").map_err(midir_init_err)?;
    Ok(midi.ports().iter()
        .filter_map(|p| midi.port_name(p).ok())
        .collect())
}

/// Return the names of all available MIDI output ports.
pub fn list_output_port_names() -> Result<Vec<String>, Error> {
    let midi = midir::MidiOutput::new("thr10-list").map_err(midir_init_err)?;
    Ok(midi.ports().iter()
        .filter_map(|p| midi.port_name(p).ok())
        .collect())
}

/// Open the first MIDI input port whose name contains `name_hint` (case-insensitive).
/// If `name_hint` is None, defaults to "THR".
pub fn find_thr_input(name_hint: Option<&str>) -> Result<MidirInputPort, Error> {
    let needle = name_hint.unwrap_or("THR").to_lowercase();
    let midi = midir::MidiInput::new("thr10-input").map_err(midir_init_err)?;
    let ports = midi.ports();
    let port = ports.iter()
        .find(|p| midi.port_name(p).map(|n| n.to_lowercase().contains(&needle)).unwrap_or(false))
        .ok_or_else(|| Error::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("no MIDI input port matching {needle:?}"),
        )))?;

    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    let conn = midi.connect(port, "thr10-input", move |_ts, bytes, _| {
        let _ = tx.send(bytes.to_vec());
    }, ()).map_err(|e| midir_init_err(e))?;

    Ok(MidirInputPort { rx, _conn: conn })
}

/// Open the first MIDI output port whose name contains `name_hint` (case-insensitive).
/// If `name_hint` is None, defaults to "THR".
pub fn find_thr_output(name_hint: Option<&str>) -> Result<MidirOutputPort, Error> {
    let needle = name_hint.unwrap_or("THR").to_lowercase();
    let midi = midir::MidiOutput::new("thr10-output").map_err(midir_init_err)?;
    let ports = midi.ports();
    let port = ports.iter()
        .find(|p| midi.port_name(p).map(|n| n.to_lowercase().contains(&needle)).unwrap_or(false))
        .ok_or_else(|| Error::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("no MIDI output port matching {needle:?}"),
        )))?;

    let conn = midi.connect(port, "thr10-output").map_err(|e| midir_init_err(e))?;
    Ok(MidirOutputPort { conn })
}

/// On Linux: if PipeWire is running but the user has no MIDI ports, the likely
/// cause is that pipewire-alsa (the ALSA sequencer bridge) isn't installed or
/// active. Returns a hint string when this situation is detected.
///
/// Detection: PipeWire creates a socket at `$XDG_RUNTIME_DIR/pipewire-0`.
/// If that exists but midir finds zero MIDI input ports, the bridge is probably
/// missing.
#[cfg(target_os = "linux")]
pub fn pipewire_alsa_hint() -> Option<String> {
    let rt_dir = std::env::var("XDG_RUNTIME_DIR").ok()?;
    let pw_socket = std::path::Path::new(&rt_dir).join("pipewire-0");
    if pw_socket.exists() {
        Some(
            "PipeWire is running but no MIDI ports were found.\n\
             The ALSA sequencer bridge may not be active. Try:\n  \
             sudo apt install pipewire-alsa   # Debian/Ubuntu\n  \
             sudo dnf install pipewire-alsa   # Fedora\n  \
             systemctl --user restart wireplumber"
            .to_string(),
        )
    } else {
        None
    }
}
