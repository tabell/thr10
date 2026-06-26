/// Integration tests — no hardware required.
/// These exercise the full codec round-trip using MockMidiPort.
use thr10::{
    codec::{dump::{state_from_dump, state_to_dump}, text::{state_from_text, state_to_text}},
    io::midi_port::MockMidiPort,
    model::enums::*,
    model::thr10::*,
    ops::device::{request_settings, send_state},
    protocol::sysex::{calculate_checksum, decode_midi_int, encode_midi_int},
};

fn full_state() -> THR10State {
    THR10State {
        name: Some("Integration Test".to_string()),
        amp: AmpState {
            model: Some(AmpModel::Lead), gain: Some(80), master: Some(90),
            bass: Some(60), middle: Some(50), treble: Some(70),
        },
        cab: CabState { model: Some(CabModel::Brit4x12) },
        compressor: CompressorState {
            on: Some(true), kind: Some(CompressorKind::Rack),
            threshold: Some(200), attack: Some(30), release: Some(60),
            ratio: Some(CompressorRatio::R1_8), knee: Some(CompressorKnee::Hard),
            output: Some(300), ..Default::default()
        },
        modulation: ModulationState {
            on: Some(false), kind: Some(ModulationKind::Flanger),
            speed: Some(40), manual: Some(50), depth: Some(30),
            feedback: Some(20), spread: Some(10), ..Default::default()
        },
        delay: DelayState {
            on: Some(true), time: Some(750), feedback: Some(40),
            high_cut: Some(6000), low_cut: Some(150), level: Some(35),
        },
        reverb: ReverbState {
            on: Some(true), kind: Some(ReverbKind::Room),
            time: Some(80), pre: Some(500), low_cut: Some(300),
            high_cut: Some(10000), high_ratio: Some(7), low_ratio: Some(10), level: Some(50),
            ..Default::default()
        },
        gate: GateState { on: Some(true), threshold: Some(25), release: Some(35) },
        ..Default::default()
    }
}

#[test]
fn full_dump_roundtrip() {
    let original = full_state();
    let payload = state_to_dump(&original);
    let recovered = state_from_dump(&payload).unwrap();

    assert_eq!(recovered.name,        original.name);
    assert_eq!(recovered.amp.model,   original.amp.model);
    assert_eq!(recovered.amp.gain,    original.amp.gain);
    assert_eq!(recovered.amp.master,  original.amp.master);
    assert_eq!(recovered.cab.model,   original.cab.model);
    assert_eq!(recovered.compressor.kind,      original.compressor.kind);
    assert_eq!(recovered.compressor.threshold, original.compressor.threshold);
    assert_eq!(recovered.compressor.ratio,     original.compressor.ratio);
    assert_eq!(recovered.modulation.kind,      original.modulation.kind);
    assert_eq!(recovered.modulation.spread,    original.modulation.spread);
    assert_eq!(recovered.delay.time,      original.delay.time);
    assert_eq!(recovered.delay.high_cut,  original.delay.high_cut);
    assert_eq!(recovered.reverb.kind,      original.reverb.kind);
    assert_eq!(recovered.reverb.high_ratio, original.reverb.high_ratio);
    assert_eq!(recovered.gate.threshold,  original.gate.threshold);
}

#[test]
fn full_text_roundtrip() {
    let original = full_state();
    let lines = state_to_text(&original);
    let recovered = state_from_text(lines.iter()).unwrap();

    assert_eq!(recovered.name,       original.name);
    assert_eq!(recovered.amp.model,  original.amp.model);
    assert_eq!(recovered.amp.gain,   original.amp.gain);
    assert_eq!(recovered.cab.model,  original.cab.model);
    assert_eq!(recovered.compressor.threshold, original.compressor.threshold);
    assert_eq!(recovered.delay.time, original.delay.time);
    assert_eq!(recovered.reverb.kind, original.reverb.kind);
}

#[test]
fn mock_port_send_state() {
    let mut port = MockMidiPort::new();
    let state = THR10State {
        amp: AmpState { model: Some(AmpModel::Clean), gain: Some(50), ..Default::default() },
        ..Default::default()
    };
    send_state(&mut port, &state).unwrap();
    // Some bytes should have been written for the amp model and gain commands.
    assert!(!port.output.is_empty());
}

#[test]
fn request_settings_writes_sysex() {
    let mut port = MockMidiPort::new();
    request_settings(&mut port).unwrap();
    // Should start with SysEx start byte and Yamaha manufacturer ID.
    assert_eq!(port.output[0], 0xf0);
    assert_eq!(port.output[1], 0x43);
    // Should end with SysEx stop byte.
    assert_eq!(*port.output.last().unwrap(), 0xf7);
}

#[test]
fn checksum_known_values() {
    // Verify the Yamaha checksum algorithm against a known case.
    // An all-zero 256-byte payload: sum=0, (~0+1)&0x7f = 1.
    let zeros = [0u8; 256];
    assert_eq!(calculate_checksum(&zeros), 1);
}

#[test]
fn midi_int_known_values() {
    // From Python: convert_to_midi_int(500) should produce specific bytes.
    let [hi, lo] = encode_midi_int(500);
    let recovered = decode_midi_int(hi, lo);
    assert_eq!(recovered, 500);

    // Boundary values
    assert_eq!(decode_midi_int(encode_midi_int(0)[0], encode_midi_int(0)[1]), 0);
    assert_eq!(decode_midi_int(encode_midi_int(9999)[0], encode_midi_int(9999)[1]), 9999);
}
