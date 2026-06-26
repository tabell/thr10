use crate::{
    Error,
    codec::{
        command::{detect_command, detect_dump, detect_heartbeat, state_to_stream_commands, CommandResult},
        dump::state_from_dump,
    },
    io::MidiPort,
    model::{merge_state, thr10::THR10State},
    protocol::{
        constants::{thr10_settings_request, SYSEX_PAYLOAD_SIZE},
        sysex::calculate_checksum,
    },
};

use crate::model::enums::ThrModel;
use crate::protocol::constants::{dump_header, SYSEX_STOP};

/// Events emitted by the monitor loop.
/// The CLI prints them; a TUI renders them in its state panel.
#[derive(Debug)]
pub enum MonitorEvent {
    /// Device heartbeat — identifies which THR model is connected.
    Heartbeat(ThrModel),
    /// Full settings dump received (e.g. on preset switch).
    Dump(THR10State),
    /// A single parameter was changed on the amp.
    Command(CommandResult),
    /// A SysEx message that couldn't be decoded.
    Unrecognized(Vec<u8>),
    /// The MIDI device was disconnected (read returned DeviceDisconnected).
    DeviceDisconnected,
}

/// Send the settings-request SysEx to prompt the device to send its current dump.
pub fn request_settings(port: &mut dyn MidiPort) -> Result<(), Error> {
    port.write(&thr10_settings_request())
}

/// Write all stream commands for the given state to the device.
pub fn send_state(port: &mut dyn MidiPort, state: &THR10State) -> Result<(), Error> {
    let cmds = state_to_stream_commands(state);
    for cmd in &cmds {
        port.write(cmd)?;
    }
    Ok(())
}

/// Send a raw 256-byte payload back to the device as a live dump SysEx message.
/// Recalculates the checksum before sending.
pub fn send_dump_payload(port: &mut dyn MidiPort, payload: &[u8]) -> Result<(), Error> {
    if payload.len() != SYSEX_PAYLOAD_SIZE {
        return Err(Error::InvalidDumpSize { expected: SYSEX_PAYLOAD_SIZE, got: payload.len() });
    }
    let header = dump_header();
    let checksum = calculate_checksum(payload);
    let mut msg = header;
    msg.extend_from_slice(payload);
    msg.push(checksum);
    msg.push(SYSEX_STOP);
    port.write(&msg)
}

/// Block until a settings dump arrives on `port`.
/// Polls in a loop; returns `Err(DeviceDisconnected)` if the device disconnects.
pub fn read_one_dump(port: &mut dyn MidiPort) -> Result<THR10State, Error> {
    loop {
        match port.read_sysex() {
            Ok(messages) => {
                for msg in messages {
                    if let Some(dump) = detect_dump(&msg) {
                        let arr: &[u8; SYSEX_PAYLOAD_SIZE] = dump.payload
                            .as_slice()
                            .try_into()
                            .map_err(|_| Error::InvalidDumpSize {
                                expected: SYSEX_PAYLOAD_SIZE,
                                got: dump.payload.len(),
                            })?;
                        return state_from_dump(arr);
                    }
                }
            }
            Err(Error::DeviceDisconnected) => return Err(Error::DeviceDisconnected),
            Err(e) => return Err(e),
        }
    }
}

/// Read the current state, apply a name change, and write it back.
pub fn rename_current(
    in_port:  &mut dyn MidiPort,
    out_port: &mut dyn MidiPort,
    new_name: &str,
) -> Result<(), Error> {
    request_settings(out_port)?;
    let live = read_one_dump(in_port)?;
    let patch = THR10State { name: Some(new_name.to_string()), ..Default::default() };
    let updated = merge_state(&live, &patch);
    let payload = crate::codec::dump::state_to_dump(&updated);
    send_dump_payload(out_port, &payload)
}

/// Spawn a background thread that continuously reads from `port` and sends
/// `MonitorEvent` values down `tx`. The thread exits when the device disconnects
/// or the sender is dropped.
///
/// The returned `JoinHandle` can be ignored by the CLI (fire-and-forget) or
/// joined by a TUI shutdown routine.
pub fn start_monitor(
    mut port: Box<dyn MidiPort>,
    tx: std::sync::mpsc::Sender<MonitorEvent>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut context: Option<String> = None;

        loop {
            let messages = match port.read_sysex() {
                Ok(m) => m,
                Err(Error::DeviceDisconnected) => {
                    let _ = tx.send(MonitorEvent::DeviceDisconnected);
                    break;
                }
                Err(_) => continue,
            };

            for msg in messages {
                if let Some(model) = detect_heartbeat(&msg) {
                    if tx.send(MonitorEvent::Heartbeat(model)).is_err() { return; }
                    continue;
                }

                if let Some(dump) = detect_dump(&msg) {
                    let arr: [u8; SYSEX_PAYLOAD_SIZE] = match dump.payload.as_slice().try_into() {
                        Ok(a) => a,
                        Err(_) => continue,
                    };
                    if let Ok(state) = state_from_dump(&arr) {
                        if tx.send(MonitorEvent::Dump(state)).is_err() { return; }
                    }
                    continue;
                }

                if let Some(cmd) = detect_command(&msg, context.as_deref()) {
                    if let Some(ref new_ctx) = cmd.context {
                        context = Some(new_ctx.clone());
                    }
                    if tx.send(MonitorEvent::Command(cmd)).is_err() { return; }
                    continue;
                }

                if tx.send(MonitorEvent::Unrecognized(msg)).is_err() { return; }
            }
        }
    })
}
