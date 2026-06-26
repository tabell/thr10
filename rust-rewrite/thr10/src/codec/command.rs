use crate::{
    model::enums::*,
    model::thr10::*,
    protocol::{
        constants::{cmd, *},
        sysex::{encode_midi_int, extract_command_payload},
    },
};

/// The result of decoding a single SysEx stream command from the device.
#[derive(Debug, Clone)]
pub struct CommandResult {
    pub section: String,
    pub name:    String,
    pub value:   Option<CommandValue>,
    /// If set, subsequent commands should be interpreted in this sub-context
    /// (e.g., "stomp" or "rack" for compressor sub-parameters).
    pub context: Option<String>,
}

#[derive(Debug, Clone)]
pub enum CommandValue {
    Byte(u8),
    MidiInt(u16),
    Name(String),
}

impl std::fmt::Display for CommandValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Byte(v)    => write!(f, "{v}"),
            Self::MidiInt(v) => write!(f, "{v}"),
            Self::Name(s)    => write!(f, "{s}"),
        }
    }
}

/// Describes a decoded dump (either live or from file).
#[derive(Debug, Clone)]
pub struct DumpResult {
    pub kind:    DumpKind,
    pub payload: Vec<u8>, // 256-byte SYSEX_PAYLOAD_SIZE block
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DumpKind { LiveDump, YdlFile }

// ── Inbound SysEx classification ─────────────────────────────────────────────

/// Try to decode a SysEx message as a THR command (real-time parameter change).
/// `context` carries the last-seen compressor/modulation type for sub-parameter routing.
pub fn detect_command(sysex: &[u8], context: Option<&str>) -> Option<CommandResult> {
    let pfx = command_prefix();
    let payload = extract_command_payload(sysex, &pfx)?;
    if payload.is_empty() {
        return None;
    }

    let cmd_byte = payload[0];
    let rest = &payload[1..];

    // Helper closures
    let byte_val = |rest: &[u8]| rest.first().copied();
    let midi_int_val = |rest: &[u8]| {
        if rest.len() >= 2 { Some(crate::protocol::sysex::decode_midi_int(rest[0], rest[1])) }
        else { None }
    };
    let _enum_val = |rest: &[u8]| rest.get(1).copied(); // enum selects: [0x00, index]

    match cmd_byte {
        // Amp model: [0x00, 0x00, model_index]
        0x00 if rest.first() == Some(&0x00) => {
            let idx = rest.get(1).copied().unwrap_or(0);
            let name = AmpModel::try_from(idx).map(|m| m.to_string()).unwrap_or_else(|_| format!("?{idx}"));
            Some(CommandResult { section: "Amp".into(), name: "model".into(), value: Some(CommandValue::Name(name)), context: None })
        }
        0x01 => midi_int_val(rest).map(|v| CommandResult { section: "Control".into(), name: "Gain".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        0x02 => midi_int_val(rest).map(|v| CommandResult { section: "Control".into(), name: "Master".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        0x03 => midi_int_val(rest).map(|v| CommandResult { section: "Control".into(), name: "Bass".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        0x04 => midi_int_val(rest).map(|v| CommandResult { section: "Control".into(), name: "Middle".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        0x05 => midi_int_val(rest).map(|v| CommandResult { section: "Control".into(), name: "Treble".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        // Cab: [0x06, 0x00, cab_index]
        0x06 if rest.first() == Some(&0x00) => {
            let idx = rest.get(1).copied().unwrap_or(0);
            let name = CabModel::try_from(idx).map(|m| m.to_string()).unwrap_or_else(|_| format!("?{idx}"));
            Some(CommandResult { section: "Cab".into(), name: "model".into(), value: Some(CommandValue::Name(name)), context: None })
        }
        // Compressor type selection
        0x10 if rest.first() == Some(&0x00) => {
            let idx = rest.get(1).copied().unwrap_or(0);
            let kind = CompressorKind::try_from(idx).map(|k| k.to_string()).unwrap_or_else(|_| format!("?{idx}"));
            let ctx = CompressorKind::try_from(idx).ok().map(|k| k.to_string().to_lowercase());
            Some(CommandResult { section: "Compressor".into(), name: "kind".into(), value: Some(CommandValue::Name(kind)), context: ctx })
        }
        // Compressor sub-params (routed by context)
        0x11 => match context {
            Some("stomp") => midi_int_val(rest).map(|v| CommandResult { section: "Compressor".into(), name: "Sustain".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
            Some("rack")  => Some(CommandResult { section: "Compressor".into(), name: "Threshold".into(), value: midi_int_val(rest).map(CommandValue::MidiInt), context: None }),
            _ => None,
        },
        0x12 => Some(CommandResult { section: "Compressor".into(), name: "Output".into(), value: midi_int_val(rest).map(CommandValue::MidiInt), context: None }),
        0x13 => Some(CommandResult { section: "Compressor".into(), name: "Attack".into(),  value: byte_val(rest).map(CommandValue::Byte), context: None }),
        0x14 => Some(CommandResult { section: "Compressor".into(), name: "Release".into(), value: byte_val(rest).map(CommandValue::Byte), context: None }),
        0x15 => {
            let idx = byte_val(rest).unwrap_or(0);
            let name = CompressorRatio::try_from(idx).map(|r| r.to_string()).unwrap_or_else(|_| format!("?{idx}"));
            Some(CommandResult { section: "Compressor".into(), name: "Ratio".into(), value: Some(CommandValue::Name(name)), context: None })
        }
        0x16 => {
            let idx = byte_val(rest).unwrap_or(0);
            let name = CompressorKnee::try_from(idx).map(|k| k.to_string()).unwrap_or_else(|_| format!("?{idx}"));
            Some(CommandResult { section: "Compressor".into(), name: "Knee".into(), value: Some(CommandValue::Name(name)), context: None })
        }
        0x17 => Some(CommandResult { section: "Compressor".into(), name: "Output".into(), value: Some(CommandValue::MidiInt(crate::protocol::sysex::decode_midi_int(rest.first().copied().unwrap_or(0), rest.get(1).copied().unwrap_or(0)))), context: None }),
        0x1f if rest.first() == Some(&0x00) => {
            let on = rest.get(1).copied() == Some(cmd::ON_VALUE);
            Some(CommandResult { section: "Compressor".into(), name: "on".into(), value: Some(CommandValue::Name(if on { "On" } else { "Off" }.into())), context: None })
        }
        // Modulation type selection
        0x20 if rest.first() == Some(&0x00) => {
            let idx = rest.get(1).copied().unwrap_or(0);
            let kind = ModulationKind::try_from(idx).map(|k| k.to_string()).unwrap_or_else(|_| format!("?{idx}"));
            let ctx = ModulationKind::try_from(idx).ok().map(|k| k.to_string().to_lowercase());
            Some(CommandResult { section: "Modulation".into(), name: "kind".into(), value: Some(CommandValue::Name(kind)), context: ctx })
        }
        // Modulation sub-params (all modulation types share the same command bytes,
        // context tells us which field they map to)
        0x21 => Some(CommandResult { section: "Modulation".into(), name: "Speed".into(), value: byte_val(rest).map(CommandValue::Byte), context: None }),
        0x22 => {
            let name = match context { Some("flanger") | Some("phaser") => "Manual", _ => "Depth" };
            Some(CommandResult { section: "Modulation".into(), name: name.into(), value: byte_val(rest).map(CommandValue::Byte), context: None })
        }
        0x23 => {
            let name = match context { Some("chorus") => "Mix", _ => "Depth" };
            Some(CommandResult { section: "Modulation".into(), name: name.into(), value: byte_val(rest).map(CommandValue::Byte), context: None })
        }
        0x24 => Some(CommandResult { section: "Modulation".into(), name: "Feedback".into(), value: byte_val(rest).map(CommandValue::Byte), context: None }),
        0x25 => Some(CommandResult { section: "Modulation".into(), name: "Spread".into(), value: byte_val(rest).map(CommandValue::Byte), context: None }),
        0x2f if rest.first() == Some(&0x00) => {
            let on = rest.get(1).copied() == Some(cmd::ON_VALUE);
            Some(CommandResult { section: "Modulation".into(), name: "on".into(), value: Some(CommandValue::Name(if on { "On" } else { "Off" }.into())), context: None })
        }
        // Delay
        0x31 => midi_int_val(rest).map(|v| CommandResult { section: "Delay".into(), name: "Time".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        0x33 => byte_val(rest).map(|v| CommandResult { section: "Delay".into(), name: "Feedback".into(), value: Some(CommandValue::Byte(v)), context: None }),
        0x34 => midi_int_val(rest).map(|v| CommandResult { section: "Delay".into(), name: "High Cut".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        0x36 => midi_int_val(rest).map(|v| CommandResult { section: "Delay".into(), name: "Low Cut".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        0x38 => byte_val(rest).map(|v| CommandResult { section: "Delay".into(), name: "Level".into(), value: Some(CommandValue::Byte(v)), context: None }),
        0x3f if rest.first() == Some(&0x00) => {
            let on = rest.get(1).copied() == Some(cmd::ON_VALUE);
            Some(CommandResult { section: "Delay".into(), name: "on".into(), value: Some(CommandValue::Name(if on { "On" } else { "Off" }.into())), context: None })
        }
        // Reverb type selection
        0x40 if rest.first() == Some(&0x00) => {
            let idx = rest.get(1).copied().unwrap_or(0);
            let kind = ReverbKind::try_from(idx).map(|k| k.to_string()).unwrap_or_else(|_| format!("?{idx}"));
            let ctx = ReverbKind::try_from(idx).ok().map(|k| k.to_string().to_lowercase());
            Some(CommandResult { section: "Reverb".into(), name: "kind".into(), value: Some(CommandValue::Name(kind)), context: ctx })
        }
        0x41 => midi_int_val(rest).map(|v| CommandResult { section: "Reverb".into(), name: "Time".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        0x42 => byte_val(rest).map(|v| CommandResult { section: "Reverb".into(), name: "Filter".into(), value: Some(CommandValue::Byte(v)), context: None }),
        0x43 => midi_int_val(rest).map(|v| CommandResult { section: "Reverb".into(), name: "Pre".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        0x45 => midi_int_val(rest).map(|v| CommandResult { section: "Reverb".into(), name: "Low Cut".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        0x47 => midi_int_val(rest).map(|v| CommandResult { section: "Reverb".into(), name: "High Cut".into(), value: Some(CommandValue::MidiInt(v)), context: None }),
        0x49 => byte_val(rest).map(|v| CommandResult { section: "Reverb".into(), name: "High Ratio".into(), value: Some(CommandValue::Byte(v)), context: None }),
        0x4a => byte_val(rest).map(|v| CommandResult { section: "Reverb".into(), name: "Low Ratio".into(), value: Some(CommandValue::Byte(v)), context: None }),
        0x4b => byte_val(rest).map(|v| CommandResult { section: "Reverb".into(), name: "Level".into(), value: Some(CommandValue::Byte(v)), context: None }),
        0x4f if rest.first() == Some(&0x00) => {
            let on = rest.get(1).copied() == Some(cmd::ON_VALUE);
            Some(CommandResult { section: "Reverb".into(), name: "on".into(), value: Some(CommandValue::Name(if on { "On" } else { "Off" }.into())), context: None })
        }
        // Gate
        0x51 => byte_val(rest).map(|v| CommandResult { section: "Gate".into(), name: "Threshold".into(), value: Some(CommandValue::Byte(v)), context: None }),
        0x52 => byte_val(rest).map(|v| CommandResult { section: "Gate".into(), name: "Release".into(), value: Some(CommandValue::Byte(v)), context: None }),
        0x5f if rest.first() == Some(&0x00) => {
            let on = rest.get(1).copied() == Some(cmd::ON_VALUE);
            Some(CommandResult { section: "Gate".into(), name: "on".into(), value: Some(CommandValue::Name(if on { "On" } else { "Off" }.into())), context: None })
        }
        _ => None,
    }
}

/// Try to decode a SysEx message as a settings dump.
pub fn detect_dump(sysex: &[u8]) -> Option<DumpResult> {
    match sysex.len() {
        // Live dump: 276 bytes, specific header, checksum before 0xf7.
        DUMP_SIZE => {
            let header = dump_header();
            if !sysex.starts_with(&header) { return None; }
            let payload_end = sysex.len() - 2; // before [checksum, 0xf7]
            let payload = &sysex[DUMP_OFFSET..payload_end];
            let checksum_byte = sysex[sysex.len() - 2];
            if !crate::protocol::sysex::is_valid_checksum(payload, checksum_byte) {
                return None;
            }
            Some(DumpResult { kind: DumpKind::LiveDump, payload: payload.to_vec() })
        }
        // File/YDL dump: 265 bytes, shorter header prefix.
        FILE_SIZE => {
            if !sysex.starts_with(UNKNOWN_PREFIX) { return None; }
            let payload = sysex[FILE_OFFSET..].to_vec();
            Some(DumpResult { kind: DumpKind::YdlFile, payload })
        }
        _ => None,
    }
}

/// Try to identify which THR model sent this heartbeat.
pub fn detect_heartbeat(sysex: &[u8]) -> Option<ThrModel> {
    let pfx = heartbeat_prefix();
    if !sysex.starts_with(&pfx) { return None; }
    let model_byte = sysex.get(pfx.len()).copied()?;
    ThrModel::try_from(model_byte).ok()
}

// ── Outbound command generation ───────────────────────────────────────────────

fn wrap_command(payload: &[u8]) -> Vec<u8> {
    let mut v = command_prefix();
    v.extend_from_slice(payload);
    v.push(SYSEX_STOP);
    v
}

fn enum_cmd(prefix: [u8; 2], index: u8) -> Vec<u8> {
    wrap_command(&[prefix[0], prefix[1], index])
}

fn byte_cmd(cmd_byte: u8, value: u8) -> Vec<u8> {
    wrap_command(&[cmd_byte, 0x00, value])
}

fn midi_int_cmd(cmd_byte: u8, value: u16) -> Vec<u8> {
    let [hi, lo] = encode_midi_int(value);
    wrap_command(&[cmd_byte, hi, lo])
}

fn onoff_cmd(prefix: [u8; 2], on: bool) -> Vec<u8> {
    wrap_command(&[prefix[0], prefix[1], if on { cmd::ON_VALUE } else { cmd::OFF_VALUE }])
}

/// Generate all stream commands needed to fully describe `state`.
/// Commands are ordered consistently (same as Python: amp, controls, cab, …).
pub fn state_to_stream_commands(state: &THR10State) -> Vec<Vec<u8>> {
    let mut cmds = Vec::new();

    if let Some(m) = state.amp.model {
        cmds.push(enum_cmd(cmd::AMP_PREFIX, m.to_index()));
    }
    if let Some(v) = state.amp.gain   { cmds.push(midi_int_cmd(cmd::GAIN,   v as u16)); }
    if let Some(v) = state.amp.master { cmds.push(midi_int_cmd(cmd::MASTER, v as u16)); }
    if let Some(v) = state.amp.bass   { cmds.push(midi_int_cmd(cmd::BASS,   v as u16)); }
    if let Some(v) = state.amp.middle { cmds.push(midi_int_cmd(cmd::MIDDLE, v as u16)); }
    if let Some(v) = state.amp.treble { cmds.push(midi_int_cmd(cmd::TREBLE, v as u16)); }

    if let Some(m) = state.cab.model {
        cmds.push(enum_cmd(cmd::CAB_PREFIX, m.to_index()));
    }

    if let Some(on) = state.compressor.on { cmds.push(onoff_cmd(cmd::COMP_ONOFF_PREFIX, on)); }
    if let Some(k) = state.compressor.kind { cmds.push(enum_cmd(cmd::COMP_TYPE_PREFIX, k.to_index())); }
    match state.compressor.kind {
        Some(CompressorKind::Stomp) => {
            if let Some(v) = state.compressor.sustain { cmds.push(midi_int_cmd(cmd::STOMP_SUSTAIN, v as u16)); }
            if let Some(v) = state.compressor.output  { cmds.push(midi_int_cmd(cmd::STOMP_OUTPUT,  v)); }
        }
        Some(CompressorKind::Rack) => {
            if let Some(v) = state.compressor.threshold { cmds.push(midi_int_cmd(cmd::RACK_THRESHOLD, v)); }
            if let Some(v) = state.compressor.attack    { cmds.push(byte_cmd(cmd::RACK_ATTACK, v)); }
            if let Some(v) = state.compressor.release   { cmds.push(byte_cmd(cmd::RACK_RELEASE, v)); }
            if let Some(r) = state.compressor.ratio     { cmds.push(byte_cmd(cmd::RACK_RATIO, r.to_index())); }
            if let Some(k) = state.compressor.knee      { cmds.push(byte_cmd(cmd::RACK_KNEE,  k.to_index())); }
            if let Some(v) = state.compressor.output    { cmds.push(midi_int_cmd(cmd::RACK_OUTPUT, v)); }
        }
        None => {}
    }

    if let Some(on) = state.modulation.on { cmds.push(onoff_cmd(cmd::MOD_ONOFF_PREFIX, on)); }
    if let Some(k) = state.modulation.kind { cmds.push(enum_cmd(cmd::MOD_TYPE_PREFIX, k.to_index())); }
    match state.modulation.kind {
        Some(ModulationKind::Chorus) => {
            if let Some(v) = state.modulation.speed { cmds.push(byte_cmd(cmd::MOD_SPEED, v)); }
            if let Some(v) = state.modulation.depth { cmds.push(byte_cmd(cmd::MOD_DEPTH_OR_MANUAL, v)); }
            if let Some(v) = state.modulation.mix   { cmds.push(byte_cmd(cmd::MOD_MIX_OR_DEPTH, v)); }
        }
        Some(ModulationKind::Flanger) => {
            if let Some(v) = state.modulation.speed    { cmds.push(byte_cmd(cmd::MOD_SPEED, v)); }
            if let Some(v) = state.modulation.manual   { cmds.push(byte_cmd(cmd::MOD_DEPTH_OR_MANUAL, v)); }
            if let Some(v) = state.modulation.depth    { cmds.push(byte_cmd(cmd::MOD_MIX_OR_DEPTH, v)); }
            if let Some(v) = state.modulation.feedback { cmds.push(byte_cmd(cmd::MOD_FEEDBACK, v)); }
            if let Some(v) = state.modulation.spread   { cmds.push(byte_cmd(cmd::MOD_SPREAD, v)); }
        }
        Some(ModulationKind::Tremelo) => {
            if let Some(v) = state.modulation.freq  { cmds.push(byte_cmd(cmd::MOD_SPEED, v)); }
            if let Some(v) = state.modulation.depth { cmds.push(byte_cmd(cmd::MOD_DEPTH_OR_MANUAL, v)); }
        }
        Some(ModulationKind::Phaser) => {
            if let Some(v) = state.modulation.speed    { cmds.push(byte_cmd(cmd::MOD_SPEED, v)); }
            if let Some(v) = state.modulation.manual   { cmds.push(byte_cmd(cmd::MOD_DEPTH_OR_MANUAL, v)); }
            if let Some(v) = state.modulation.depth    { cmds.push(byte_cmd(cmd::MOD_MIX_OR_DEPTH, v)); }
            if let Some(v) = state.modulation.feedback { cmds.push(byte_cmd(cmd::MOD_FEEDBACK, v)); }
        }
        None => {}
    }

    if let Some(on) = state.delay.on { cmds.push(onoff_cmd(cmd::DELAY_ONOFF_PREFIX, on)); }
    if let Some(v) = state.delay.time     { cmds.push(midi_int_cmd(cmd::DELAY_TIME, v)); }
    if let Some(v) = state.delay.feedback { cmds.push(byte_cmd(cmd::DELAY_FEEDBACK, v)); }
    if let Some(v) = state.delay.high_cut { cmds.push(midi_int_cmd(cmd::DELAY_HICUT, v)); }
    if let Some(v) = state.delay.low_cut  { cmds.push(midi_int_cmd(cmd::DELAY_LOWCUT, v)); }
    if let Some(v) = state.delay.level    { cmds.push(byte_cmd(cmd::DELAY_LEVEL, v)); }

    if let Some(on) = state.reverb.on { cmds.push(onoff_cmd(cmd::REVERB_ONOFF_PREFIX, on)); }
    if let Some(k) = state.reverb.kind { cmds.push(enum_cmd(cmd::REVERB_TYPE_PREFIX, k.to_index())); }
    match state.reverb.kind {
        Some(ReverbKind::Spring) => {
            if let Some(v) = state.reverb.reverb { cmds.push(byte_cmd(cmd::REVERB_TIME, v)); }
            if let Some(v) = state.reverb.filter { cmds.push(byte_cmd(cmd::REVERB_FILTER, v)); }
        }
        Some(_) | None => {
            if let Some(v) = state.reverb.time       { cmds.push(midi_int_cmd(cmd::REVERB_TIME, v)); }
            if let Some(v) = state.reverb.pre        { cmds.push(midi_int_cmd(cmd::REVERB_PRE, v)); }
            if let Some(v) = state.reverb.low_cut    { cmds.push(midi_int_cmd(cmd::REVERB_LOWCUT, v)); }
            if let Some(v) = state.reverb.high_cut   { cmds.push(midi_int_cmd(cmd::REVERB_HICUT, v)); }
            if let Some(v) = state.reverb.high_ratio { cmds.push(byte_cmd(cmd::REVERB_HIRATIO, v)); }
            if let Some(v) = state.reverb.low_ratio  { cmds.push(byte_cmd(cmd::REVERB_LORATIO, v)); }
            if let Some(v) = state.reverb.level      { cmds.push(byte_cmd(cmd::REVERB_LEVEL, v)); }
        }
    }

    if let Some(on) = state.gate.on { cmds.push(onoff_cmd(cmd::GATE_ONOFF_PREFIX, on)); }
    if let Some(v) = state.gate.threshold { cmds.push(byte_cmd(cmd::GATE_THRESHOLD, v)); }
    if let Some(v) = state.gate.release   { cmds.push(byte_cmd(cmd::GATE_RELEASE, v)); }

    cmds
}
