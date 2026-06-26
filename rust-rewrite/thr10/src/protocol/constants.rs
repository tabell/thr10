/// MIDI standard framing bytes.
pub const SYSEX_START: u8 = 0xf0;
pub const SYSEX_STOP: u8 = 0xf7;

// Yamaha manufacturer / device IDs.
pub const YAMAHA_MIDI_ID: u8 = 0x43;
pub const YAMAHA_DEVICE_ID: u8 = 0x7d;

// Yamaha THR model byte identifiers.
pub const MODEL_THR5: u8 = 0x30;
pub const MODEL_THR10: u8 = 0x31;
pub const MODEL_THR10X: u8 = 0x32;
pub const MODEL_THR10C: u8 = 0x33;
pub const MODEL_THR5A: u8 = 0x34;

// Empirical sizes for THR data blocks.
pub const DUMP_SIZE: usize = 276;
pub const FILE_SIZE: usize = 265;
pub const SYSEX_PAYLOAD_SIZE: usize = 256;
pub const DUMP_OFFSET: usize = 18;
pub const FILE_OFFSET: usize = 9;
pub const NAME_SIZE: usize = 64;

// Unknown bytes that appear in THR protocol frames — reverse-engineered from observation.
pub const UNKNOWN_DUMP_PREFIX: &[u8] = &[0x02, 0x0c];
pub const UNKNOWN_DUMP_POSTFIX: &[u8] = &[0x00, 0x00, 0x7f, 0x7f];
pub const UNKNOWN_COMMAND_PREFIX: &[u8] = &[0x41, 0x30];
pub const UNKNOWN_PREFIX: &[u8] = &[0x44, 0x54, 0x41];
pub const UNKNOWN_POSTFIX: &[u8] = &[0x41, 0x6c, 0x6c, 0x50];

// Message type byte (position after device ID).
const MSG_DUMP: u8 = 0x00;
const MSG_COMMAND: u8 = 0x10;
const MSG_REQUEST: u8 = 0x20;
const MSG_SYSTEM: u8 = 0x30;
const MSG_HEARTBEAT: u8 = 0x60;

// Sysex frame prefixes, built from the above components.
fn sysex_base() -> Vec<u8> {
    vec![SYSEX_START, YAMAHA_MIDI_ID, YAMAHA_DEVICE_ID]
}

pub fn dump_header_prefix() -> Vec<u8> {
    let mut v = sysex_base();
    v.push(MSG_DUMP);
    v.extend_from_slice(UNKNOWN_DUMP_PREFIX);
    v
}

pub fn command_prefix() -> Vec<u8> {
    let mut v = sysex_base();
    v.push(MSG_COMMAND);
    v.extend_from_slice(UNKNOWN_COMMAND_PREFIX);
    v.push(0x01);
    v
}

pub fn settings_request_prefix() -> Vec<u8> {
    let mut v = sysex_base();
    v.push(MSG_REQUEST);
    v.extend_from_slice(UNKNOWN_PREFIX);
    v
}

pub fn system_command_prefix() -> Vec<u8> {
    let mut v = sysex_base();
    v.push(MSG_SYSTEM);
    v.extend_from_slice(UNKNOWN_COMMAND_PREFIX);
    v
}

pub fn heartbeat_prefix() -> Vec<u8> {
    let mut v = sysex_base();
    v.push(MSG_HEARTBEAT);
    v.extend_from_slice(UNKNOWN_PREFIX);
    v
}

pub fn dump_header() -> Vec<u8> {
    let mut v = dump_header_prefix();
    v.extend_from_slice(UNKNOWN_PREFIX);
    v.push(0x31);
    v.extend_from_slice(UNKNOWN_POSTFIX);
    v.extend_from_slice(UNKNOWN_DUMP_POSTFIX);
    v
}

/// Full SysEx bytes to request current settings from a THR10.
pub fn thr10_settings_request() -> Vec<u8> {
    let mut v = settings_request_prefix();
    v.push(MODEL_THR10);
    v.extend_from_slice(UNKNOWN_POSTFIX);
    v.push(SYSEX_STOP);
    v
}

pub fn heartbeat(model_byte: u8) -> Vec<u8> {
    let mut v = heartbeat_prefix();
    v.push(model_byte);
    v.push(SYSEX_STOP);
    v
}

// Byte offsets into the 256-byte SYSEX_PAYLOAD_SIZE data block.
pub const OFF_NAME_START: usize = 0;
pub const OFF_NAME_END: usize = NAME_SIZE; // exclusive: 0..64
pub const OFF_AMP: usize = 128;
pub const OFF_GAIN: usize = 129;
pub const OFF_MASTER: usize = 130;
pub const OFF_BASS: usize = 131;
pub const OFF_MIDDLE: usize = 132;
pub const OFF_TREBLE: usize = 133;
pub const OFF_CAB: usize = 134;

pub const OFF_COMP_TYPE: usize = 144;
// Stomp params
pub const OFF_STOMP_SUSTAIN: usize = 145;
pub const OFF_STOMP_OUTPUT: usize = 146;
// Rack params
pub const OFF_RACK_THRESHOLD_HI: usize = 146;
pub const OFF_RACK_THRESHOLD_LO: usize = 147;
pub const OFF_RACK_ATTACK: usize = 148;
pub const OFF_RACK_RELEASE: usize = 149;
pub const OFF_RACK_RATIO: usize = 150;
pub const OFF_RACK_KNEE: usize = 151;
pub const OFF_RACK_OUTPUT_HI: usize = 152;
pub const OFF_RACK_OUTPUT_LO: usize = 153;
pub const OFF_COMP_ONOFF: usize = 159;

pub const OFF_MOD_TYPE: usize = 160;
// Chorus
pub const OFF_CHORUS_SPEED: usize = 161;
pub const OFF_CHORUS_DEPTH: usize = 162;
pub const OFF_CHORUS_MIX: usize = 163;
// Flanger
pub const OFF_FLANGER_SPEED: usize = 161;
pub const OFF_FLANGER_MANUAL: usize = 162;
pub const OFF_FLANGER_DEPTH: usize = 163;
pub const OFF_FLANGER_FEEDBACK: usize = 164;
pub const OFF_FLANGER_SPREAD: usize = 165;
// Tremolo
pub const OFF_TREMOLO_FREQ: usize = 161;
pub const OFF_TREMOLO_DEPTH: usize = 162;
// Phaser
pub const OFF_PHASER_SPEED: usize = 161;
pub const OFF_PHASER_MANUAL: usize = 162;
pub const OFF_PHASER_DEPTH: usize = 163;
pub const OFF_PHASER_FEEDBACK: usize = 164;
pub const OFF_MOD_ONOFF: usize = 175;

pub const OFF_DELAY_TIME_HI: usize = 177;
pub const OFF_DELAY_TIME_LO: usize = 178;
pub const OFF_DELAY_FEEDBACK: usize = 179;
pub const OFF_DELAY_HICUT_HI: usize = 180;
pub const OFF_DELAY_HICUT_LO: usize = 181;
pub const OFF_DELAY_LOWCUT_HI: usize = 182;
pub const OFF_DELAY_LOWCUT_LO: usize = 183;
pub const OFF_DELAY_LEVEL: usize = 184;
pub const OFF_DELAY_ONOFF: usize = 191;

pub const OFF_REVERB_TYPE: usize = 192;
// Hall / Room / Plate
pub const OFF_REVERB_TIME_HI: usize = 193;
pub const OFF_REVERB_TIME_LO: usize = 194;
pub const OFF_REVERB_PRE_HI: usize = 195;
pub const OFF_REVERB_PRE_LO: usize = 196;
pub const OFF_REVERB_LOWCUT_HI: usize = 197;
pub const OFF_REVERB_LOWCUT_LO: usize = 198;
pub const OFF_REVERB_HICUT_HI: usize = 199;
pub const OFF_REVERB_HICUT_LO: usize = 200;
pub const OFF_REVERB_HIRATIO: usize = 201;
pub const OFF_REVERB_LORATIO: usize = 202;
pub const OFF_REVERB_LEVEL: usize = 203;
// Spring
pub const OFF_SPRING_REVERB: usize = 193;
pub const OFF_SPRING_FILTER: usize = 194;
pub const OFF_REVERB_ONOFF: usize = 207;

pub const OFF_GATE_THRESHOLD: usize = 209;
pub const OFF_GATE_RELEASE: usize = 210;
pub const OFF_GATE_ONOFF: usize = 223;

// MIDI stream command bytes for each setting (from THR10/CONSTANTS.py).
// Format: the bytes that follow THR_COMMAND_PREFIX to identify a parameter.
// 3-byte entry = enum selection (no variable value).
// 2-byte entry = single MIDI byte value.
// 1-byte entry = 14-bit MIDI int value (two bytes follow in the stream).

pub mod cmd {
    // Amp model selection: [0x00, 0x00, model_index]
    pub const AMP_PREFIX: [u8; 2] = [0x00, 0x00];

    // Controls: [cmd_byte, 0x00] followed by MIDI int
    pub const GAIN: u8 = 0x01;
    pub const MASTER: u8 = 0x02;
    pub const BASS: u8 = 0x03;
    pub const MIDDLE: u8 = 0x04;
    pub const TREBLE: u8 = 0x05;

    // Cab selection: [0x06, 0x00, cab_index]
    pub const CAB_PREFIX: [u8; 2] = [0x06, 0x00];

    // Compressor type: [0x10, 0x00, type_index]
    pub const COMP_TYPE_PREFIX: [u8; 2] = [0x10, 0x00];
    pub const COMP_ONOFF_PREFIX: [u8; 2] = [0x1f, 0x00]; // value 0x00=on, 0x7f=off
    pub const STOMP_SUSTAIN: u8 = 0x11;
    pub const STOMP_OUTPUT: u8 = 0x12;
    pub const RACK_THRESHOLD: u8 = 0x11;
    pub const RACK_ATTACK: u8 = 0x13;
    pub const RACK_RELEASE: u8 = 0x14;
    pub const RACK_RATIO: u8 = 0x15;
    pub const RACK_KNEE: u8 = 0x16;
    pub const RACK_OUTPUT: u8 = 0x17;

    // Modulation type: [0x20, 0x00, type_index]
    pub const MOD_TYPE_PREFIX: [u8; 2] = [0x20, 0x00];
    pub const MOD_ONOFF_PREFIX: [u8; 2] = [0x2f, 0x00]; // value 0x00=on, 0x7f=off
    pub const MOD_SPEED: u8 = 0x21;
    pub const MOD_DEPTH_OR_MANUAL: u8 = 0x22;
    pub const MOD_MIX_OR_DEPTH: u8 = 0x23;
    pub const MOD_FEEDBACK: u8 = 0x24;
    pub const MOD_SPREAD: u8 = 0x25;

    // Delay
    pub const DELAY_ONOFF_PREFIX: [u8; 2] = [0x3f, 0x00]; // value 0x00=on, 0x7f=off
    pub const DELAY_TIME: u8 = 0x31;
    pub const DELAY_FEEDBACK: u8 = 0x33;
    pub const DELAY_HICUT: u8 = 0x34;
    pub const DELAY_LOWCUT: u8 = 0x36;
    pub const DELAY_LEVEL: u8 = 0x38;

    // Reverb type: [0x40, 0x00, type_index]
    pub const REVERB_TYPE_PREFIX: [u8; 2] = [0x40, 0x00];
    pub const REVERB_ONOFF_PREFIX: [u8; 2] = [0x4f, 0x00]; // value 0x00=on, 0x7f=off
    pub const REVERB_TIME: u8 = 0x41;
    pub const REVERB_FILTER: u8 = 0x42; // also used for Spring filter
    pub const REVERB_PRE: u8 = 0x43;
    pub const REVERB_LOWCUT: u8 = 0x45;
    pub const REVERB_HICUT: u8 = 0x47;
    pub const REVERB_HIRATIO: u8 = 0x49;
    pub const REVERB_LORATIO: u8 = 0x4a;
    pub const REVERB_LEVEL: u8 = 0x4b;

    // Gate
    pub const GATE_ONOFF_PREFIX: [u8; 2] = [0x5f, 0x00]; // value 0x00=on, 0x7f=off
    pub const GATE_THRESHOLD: u8 = 0x51;
    pub const GATE_RELEASE: u8 = 0x52;

    // System commands (use system_command_prefix, not command_prefix)
    pub const WIDE_ON: [u8; 2] = [0x00, 0x00];
    pub const WIDE_OFF: [u8; 2] = [0x00, 0x01];
    pub const LAMP_ON: [u8; 2] = [0x01, 0x00];
    pub const LAMP_OFF: [u8; 2] = [0x01, 0x01];

    // on/off encoding in the stream
    pub const ON_VALUE: u8 = 0x00;
    pub const OFF_VALUE: u8 = 0x7f;
}
