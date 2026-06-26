use crate::{
    Error,
    model::enums::*,
    model::thr10::*,
    protocol::{
        constants::*,
        sysex::{decode_midi_int, encode_midi_int},
    },
};

fn on_off(byte: u8) -> bool {
    byte == 0x00
}

fn on_off_byte(on: bool) -> u8 {
    if on { 0x00 } else { 0x7f }
}

/// Decode a 256-byte SysEx payload into a THR10State.
pub fn state_from_dump(payload: &[u8; 256]) -> Result<THR10State, Error> {
    // Name: first 64 bytes, printable ASCII, null-terminated.
    let name: String = payload[OFF_NAME_START..OFF_NAME_END]
        .iter()
        .take_while(|&&b| b != 0x00)
        .filter(|&&b| (0x20..=0x7e).contains(&b))
        .map(|&b| b as char)
        .collect();

    let amp_model = AmpModel::try_from(payload[OFF_AMP])?;
    let cab_model = CabModel::try_from(payload[OFF_CAB])?;

    let comp_kind = CompressorKind::try_from(payload[OFF_COMP_TYPE])?;
    let compressor = match comp_kind {
        CompressorKind::Stomp => CompressorState {
            on:      Some(on_off(payload[OFF_COMP_ONOFF])),
            kind:    Some(CompressorKind::Stomp),
            sustain: Some(payload[OFF_STOMP_SUSTAIN]),
            output:  Some(payload[OFF_STOMP_OUTPUT] as u16),
            ..Default::default()
        },
        CompressorKind::Rack => CompressorState {
            on:        Some(on_off(payload[OFF_COMP_ONOFF])),
            kind:      Some(CompressorKind::Rack),
            threshold: Some(decode_midi_int(payload[OFF_RACK_THRESHOLD_HI], payload[OFF_RACK_THRESHOLD_LO])),
            attack:    Some(payload[OFF_RACK_ATTACK]),
            release:   Some(payload[OFF_RACK_RELEASE]),
            ratio:     CompressorRatio::try_from(payload[OFF_RACK_RATIO]).ok(),
            knee:      CompressorKnee::try_from(payload[OFF_RACK_KNEE]).ok(),
            output:    Some(decode_midi_int(payload[OFF_RACK_OUTPUT_HI], payload[OFF_RACK_OUTPUT_LO])),
            ..Default::default()
        },
    };

    let mod_kind = ModulationKind::try_from(payload[OFF_MOD_TYPE])?;
    let modulation = match mod_kind {
        ModulationKind::Chorus => ModulationState {
            on:    Some(on_off(payload[OFF_MOD_ONOFF])),
            kind:  Some(ModulationKind::Chorus),
            speed: Some(payload[OFF_CHORUS_SPEED]),
            depth: Some(payload[OFF_CHORUS_DEPTH]),
            mix:   Some(payload[OFF_CHORUS_MIX]),
            ..Default::default()
        },
        ModulationKind::Flanger => ModulationState {
            on:       Some(on_off(payload[OFF_MOD_ONOFF])),
            kind:     Some(ModulationKind::Flanger),
            speed:    Some(payload[OFF_FLANGER_SPEED]),
            manual:   Some(payload[OFF_FLANGER_MANUAL]),
            depth:    Some(payload[OFF_FLANGER_DEPTH]),
            feedback: Some(payload[OFF_FLANGER_FEEDBACK]),
            spread:   Some(payload[OFF_FLANGER_SPREAD]),
            ..Default::default()
        },
        ModulationKind::Tremelo => ModulationState {
            on:    Some(on_off(payload[OFF_MOD_ONOFF])),
            kind:  Some(ModulationKind::Tremelo),
            freq:  Some(payload[OFF_TREMOLO_FREQ]),
            depth: Some(payload[OFF_TREMOLO_DEPTH]),
            ..Default::default()
        },
        ModulationKind::Phaser => ModulationState {
            on:       Some(on_off(payload[OFF_MOD_ONOFF])),
            kind:     Some(ModulationKind::Phaser),
            speed:    Some(payload[OFF_PHASER_SPEED]),
            manual:   Some(payload[OFF_PHASER_MANUAL]),
            depth:    Some(payload[OFF_PHASER_DEPTH]),
            feedback: Some(payload[OFF_PHASER_FEEDBACK]),
            ..Default::default()
        },
    };

    let delay = DelayState {
        on:       Some(on_off(payload[OFF_DELAY_ONOFF])),
        time:     Some(decode_midi_int(payload[OFF_DELAY_TIME_HI], payload[OFF_DELAY_TIME_LO])),
        feedback: Some(payload[OFF_DELAY_FEEDBACK]),
        high_cut: Some(decode_midi_int(payload[OFF_DELAY_HICUT_HI], payload[OFF_DELAY_HICUT_LO])),
        low_cut:  Some(decode_midi_int(payload[OFF_DELAY_LOWCUT_HI], payload[OFF_DELAY_LOWCUT_LO])),
        level:    Some(payload[OFF_DELAY_LEVEL]),
    };

    let rev_kind = ReverbKind::try_from(payload[OFF_REVERB_TYPE])?;
    let reverb = match rev_kind {
        ReverbKind::Spring => ReverbState {
            on:     Some(on_off(payload[OFF_REVERB_ONOFF])),
            kind:   Some(ReverbKind::Spring),
            reverb: Some(payload[OFF_SPRING_REVERB]),
            filter: Some(payload[OFF_SPRING_FILTER]),
            ..Default::default()
        },
        kind => ReverbState {
            on:         Some(on_off(payload[OFF_REVERB_ONOFF])),
            kind:       Some(kind),
            time:       Some(decode_midi_int(payload[OFF_REVERB_TIME_HI], payload[OFF_REVERB_TIME_LO])),
            pre:        Some(decode_midi_int(payload[OFF_REVERB_PRE_HI], payload[OFF_REVERB_PRE_LO])),
            low_cut:    Some(decode_midi_int(payload[OFF_REVERB_LOWCUT_HI], payload[OFF_REVERB_LOWCUT_LO])),
            high_cut:   Some(decode_midi_int(payload[OFF_REVERB_HICUT_HI], payload[OFF_REVERB_HICUT_LO])),
            high_ratio: Some(payload[OFF_REVERB_HIRATIO]),
            low_ratio:  Some(payload[OFF_REVERB_LORATIO]),
            level:      Some(payload[OFF_REVERB_LEVEL]),
            ..Default::default()
        },
    };

    let gate = GateState {
        on:        Some(on_off(payload[OFF_GATE_ONOFF])),
        threshold: Some(payload[OFF_GATE_THRESHOLD]),
        release:   Some(payload[OFF_GATE_RELEASE]),
    };

    Ok(THR10State {
        name: Some(name),
        amp: AmpState {
            model:  Some(amp_model),
            gain:   Some(payload[OFF_GAIN]),
            master: Some(payload[OFF_MASTER]),
            bass:   Some(payload[OFF_BASS]),
            middle: Some(payload[OFF_MIDDLE]),
            treble: Some(payload[OFF_TREBLE]),
        },
        cab: CabState { model: Some(cab_model) },
        compressor,
        modulation,
        delay,
        reverb,
        gate,
        ..Default::default()
    })
}

/// Encode a THR10State into a 256-byte SysEx payload.
/// Fields that are None use 0 (minimum/off defaults).
pub fn state_to_dump(state: &THR10State) -> [u8; 256] {
    let mut d = [0u8; 256];

    // Name: write ASCII bytes into first 64 bytes, null-terminated.
    if let Some(ref name) = state.name {
        for (i, b) in name.bytes().take(NAME_SIZE - 1).enumerate() {
            d[OFF_NAME_START + i] = b;
        }
    }

    d[OFF_AMP]    = state.amp.model.map(|m| m.to_index()).unwrap_or(0);
    d[OFF_GAIN]   = state.amp.gain.unwrap_or(0);
    d[OFF_MASTER] = state.amp.master.unwrap_or(0);
    d[OFF_BASS]   = state.amp.bass.unwrap_or(0);
    d[OFF_MIDDLE] = state.amp.middle.unwrap_or(0);
    d[OFF_TREBLE] = state.amp.treble.unwrap_or(0);
    d[OFF_CAB]    = state.cab.model.map(|m| m.to_index()).unwrap_or(0);

    // Compressor
    d[OFF_COMP_ONOFF] = on_off_byte(state.compressor.on.unwrap_or(false));
    d[OFF_COMP_TYPE] = state.compressor.kind.map(|k| k.to_index()).unwrap_or(0);
    match state.compressor.kind.unwrap_or(CompressorKind::Stomp) {
        CompressorKind::Stomp => {
            d[OFF_STOMP_SUSTAIN] = state.compressor.sustain.unwrap_or(0);
            d[OFF_STOMP_OUTPUT]  = state.compressor.output.unwrap_or(0) as u8;
        }
        CompressorKind::Rack => {
            let thr = encode_midi_int(state.compressor.threshold.unwrap_or(0));
            d[OFF_RACK_THRESHOLD_HI] = thr[0];
            d[OFF_RACK_THRESHOLD_LO] = thr[1];
            d[OFF_RACK_ATTACK]   = state.compressor.attack.unwrap_or(0);
            d[OFF_RACK_RELEASE]  = state.compressor.release.unwrap_or(0);
            d[OFF_RACK_RATIO]    = state.compressor.ratio.map(|r| r.to_index()).unwrap_or(0);
            d[OFF_RACK_KNEE]     = state.compressor.knee.map(|k| k.to_index()).unwrap_or(0);
            let out = encode_midi_int(state.compressor.output.unwrap_or(0));
            d[OFF_RACK_OUTPUT_HI] = out[0];
            d[OFF_RACK_OUTPUT_LO] = out[1];
        }
    }

    // Modulation
    d[OFF_MOD_ONOFF] = on_off_byte(state.modulation.on.unwrap_or(false));
    d[OFF_MOD_TYPE]  = state.modulation.kind.map(|k| k.to_index()).unwrap_or(0);
    match state.modulation.kind.unwrap_or(ModulationKind::Chorus) {
        ModulationKind::Chorus => {
            d[OFF_CHORUS_SPEED] = state.modulation.speed.unwrap_or(0);
            d[OFF_CHORUS_DEPTH] = state.modulation.depth.unwrap_or(0);
            d[OFF_CHORUS_MIX]   = state.modulation.mix.unwrap_or(0);
        }
        ModulationKind::Flanger => {
            d[OFF_FLANGER_SPEED]    = state.modulation.speed.unwrap_or(0);
            d[OFF_FLANGER_MANUAL]   = state.modulation.manual.unwrap_or(0);
            d[OFF_FLANGER_DEPTH]    = state.modulation.depth.unwrap_or(0);
            d[OFF_FLANGER_FEEDBACK] = state.modulation.feedback.unwrap_or(0);
            d[OFF_FLANGER_SPREAD]   = state.modulation.spread.unwrap_or(0);
        }
        ModulationKind::Tremelo => {
            d[OFF_TREMOLO_FREQ]  = state.modulation.freq.unwrap_or(0);
            d[OFF_TREMOLO_DEPTH] = state.modulation.depth.unwrap_or(0);
        }
        ModulationKind::Phaser => {
            d[OFF_PHASER_SPEED]    = state.modulation.speed.unwrap_or(0);
            d[OFF_PHASER_MANUAL]   = state.modulation.manual.unwrap_or(0);
            d[OFF_PHASER_DEPTH]    = state.modulation.depth.unwrap_or(0);
            d[OFF_PHASER_FEEDBACK] = state.modulation.feedback.unwrap_or(0);
        }
    }

    // Delay
    d[OFF_DELAY_ONOFF] = on_off_byte(state.delay.on.unwrap_or(false));
    let dt = encode_midi_int(state.delay.time.unwrap_or(1));
    d[OFF_DELAY_TIME_HI] = dt[0]; d[OFF_DELAY_TIME_LO] = dt[1];
    d[OFF_DELAY_FEEDBACK] = state.delay.feedback.unwrap_or(0);
    let dhc = encode_midi_int(state.delay.high_cut.unwrap_or(1000));
    d[OFF_DELAY_HICUT_HI] = dhc[0]; d[OFF_DELAY_HICUT_LO] = dhc[1];
    let dlc = encode_midi_int(state.delay.low_cut.unwrap_or(21));
    d[OFF_DELAY_LOWCUT_HI] = dlc[0]; d[OFF_DELAY_LOWCUT_LO] = dlc[1];
    d[OFF_DELAY_LEVEL] = state.delay.level.unwrap_or(0);

    // Reverb
    d[OFF_REVERB_ONOFF] = on_off_byte(state.reverb.on.unwrap_or(false));
    d[OFF_REVERB_TYPE]  = state.reverb.kind.map(|k| k.to_index()).unwrap_or(0);
    match state.reverb.kind.unwrap_or(ReverbKind::Hall) {
        ReverbKind::Spring => {
            d[OFF_SPRING_REVERB] = state.reverb.reverb.unwrap_or(0);
            d[OFF_SPRING_FILTER] = state.reverb.filter.unwrap_or(0);
        }
        _ => {
            let rt = encode_midi_int(state.reverb.time.unwrap_or(3));
            d[OFF_REVERB_TIME_HI] = rt[0]; d[OFF_REVERB_TIME_LO] = rt[1];
            let rp = encode_midi_int(state.reverb.pre.unwrap_or(1));
            d[OFF_REVERB_PRE_HI] = rp[0]; d[OFF_REVERB_PRE_LO] = rp[1];
            let rlc = encode_midi_int(state.reverb.low_cut.unwrap_or(21));
            d[OFF_REVERB_LOWCUT_HI] = rlc[0]; d[OFF_REVERB_LOWCUT_LO] = rlc[1];
            let rhc = encode_midi_int(state.reverb.high_cut.unwrap_or(1000));
            d[OFF_REVERB_HICUT_HI] = rhc[0]; d[OFF_REVERB_HICUT_LO] = rhc[1];
            d[OFF_REVERB_HIRATIO] = state.reverb.high_ratio.unwrap_or(1);
            d[OFF_REVERB_LORATIO] = state.reverb.low_ratio.unwrap_or(1);
            d[OFF_REVERB_LEVEL]   = state.reverb.level.unwrap_or(0);
        }
    }

    // Gate
    d[OFF_GATE_ONOFF]    = on_off_byte(state.gate.on.unwrap_or(false));
    d[OFF_GATE_THRESHOLD] = state.gate.threshold.unwrap_or(0);
    d[OFF_GATE_RELEASE]   = state.gate.release.unwrap_or(0);

    d
}

#[cfg(test)]
mod tests {
    use super::*;

    fn minimal_state() -> THR10State {
        THR10State {
            name: Some("Test".to_string()),
            amp: AmpState {
                model: Some(AmpModel::Clean), gain: Some(50), master: Some(80),
                bass: Some(60), middle: Some(40), treble: Some(70),
            },
            cab: CabState { model: Some(CabModel::Us2x12) },
            compressor: CompressorState {
                on: Some(false), kind: Some(CompressorKind::Stomp),
                sustain: Some(30), output: Some(40), ..Default::default()
            },
            modulation: ModulationState {
                on: Some(false), kind: Some(ModulationKind::Chorus),
                speed: Some(20), depth: Some(10), mix: Some(15), ..Default::default()
            },
            delay: DelayState {
                on: Some(true), time: Some(500), feedback: Some(50),
                high_cut: Some(8000), low_cut: Some(200), level: Some(30),
            },
            reverb: ReverbState {
                on: Some(true), kind: Some(ReverbKind::Hall),
                time: Some(50), pre: Some(100), low_cut: Some(200),
                high_cut: Some(8000), high_ratio: Some(5), low_ratio: Some(8), level: Some(40),
                ..Default::default()
            },
            gate: GateState { on: Some(false), threshold: Some(10), release: Some(20) },
            ..Default::default()
        }
    }

    #[test]
    fn dump_roundtrip() {
        let state = minimal_state();
        let payload = state_to_dump(&state);
        let recovered = state_from_dump(&payload).unwrap();

        assert_eq!(recovered.name, state.name);
        assert_eq!(recovered.amp.model, state.amp.model);
        assert_eq!(recovered.amp.gain, state.amp.gain);
        assert_eq!(recovered.delay.time, state.delay.time);
        assert_eq!(recovered.reverb.kind, state.reverb.kind);
        assert_eq!(recovered.gate.threshold, state.gate.threshold);
    }

    #[test]
    fn dump_roundtrip_rack_compressor() {
        let mut state = minimal_state();
        state.compressor = CompressorState {
            on: Some(true), kind: Some(CompressorKind::Rack),
            threshold: Some(300), attack: Some(20), release: Some(50),
            ratio: Some(CompressorRatio::R1_4), knee: Some(CompressorKnee::Medium),
            output: Some(400), ..Default::default()
        };
        let payload = state_to_dump(&state);
        let recovered = state_from_dump(&payload).unwrap();
        assert_eq!(recovered.compressor.threshold, Some(300));
        assert_eq!(recovered.compressor.ratio, Some(CompressorRatio::R1_4));
        assert_eq!(recovered.compressor.output, Some(400));
    }

    #[test]
    fn dump_roundtrip_spring_reverb() {
        let mut state = minimal_state();
        state.reverb = ReverbState {
            on: Some(true), kind: Some(ReverbKind::Spring),
            reverb: Some(60), filter: Some(40), ..Default::default()
        };
        let payload = state_to_dump(&state);
        let recovered = state_from_dump(&payload).unwrap();
        assert_eq!(recovered.reverb.kind, Some(ReverbKind::Spring));
        assert_eq!(recovered.reverb.reverb, Some(60));
        assert_eq!(recovered.reverb.filter, Some(40));
    }
}
