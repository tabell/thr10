use super::enums::*;
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct AmpState {
    pub model:  Option<AmpModel>,
    pub gain:   Option<u8>, // 0–100
    pub master: Option<u8>,
    pub bass:   Option<u8>,
    pub middle: Option<u8>,
    pub treble: Option<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct CabState {
    pub model: Option<CabModel>,
}

#[derive(Debug, Clone, Default)]
pub struct CompressorState {
    pub on:        Option<bool>,
    pub kind:      Option<CompressorKind>,
    pub sustain:   Option<u8>,   // Stomp only; 0–100
    // Rack and Stomp share output but rack's range is 0–600
    pub output:    Option<u16>,
    pub threshold: Option<u16>,  // Rack; 0–600
    pub attack:    Option<u8>,   // Rack; 0–100
    pub release:   Option<u8>,   // Rack; 0–100
    pub ratio:     Option<CompressorRatio>,
    pub knee:      Option<CompressorKnee>,
}

#[derive(Debug, Clone, Default)]
pub struct ModulationState {
    pub on:       Option<bool>,
    pub kind:     Option<ModulationKind>,
    pub speed:    Option<u8>, // 0–100
    pub depth:    Option<u8>,
    pub mix:      Option<u8>,   // Chorus
    pub manual:   Option<u8>,   // Flanger, Phaser
    pub feedback: Option<u8>,   // Flanger, Phaser
    pub spread:   Option<u8>,   // Flanger
    pub freq:     Option<u8>,   // Tremolo
}

#[derive(Debug, Clone, Default)]
pub struct DelayState {
    pub on:       Option<bool>,
    pub time:     Option<u16>, // 1–9999 ms
    pub feedback: Option<u8>,  // 0–100
    pub high_cut: Option<u16>, // 1000–16001 Hz
    pub low_cut:  Option<u16>, // 21–8000 Hz
    pub level:    Option<u8>,  // 0–100
}

#[derive(Debug, Clone, Default)]
pub struct ReverbState {
    pub on:         Option<bool>,
    pub kind:       Option<ReverbKind>,
    // Hall / Room / Plate
    pub time:       Option<u16>, // 3–200
    pub pre:        Option<u16>, // 1–2000
    pub low_cut:    Option<u16>, // 21–8000
    pub high_cut:   Option<u16>, // 1000–16001
    pub high_ratio: Option<u8>,  // 1–10
    pub low_ratio:  Option<u8>,  // 1–14
    pub level:      Option<u8>,  // 0–100
    // Spring only
    pub reverb:     Option<u8>,  // 0–100
    pub filter:     Option<u8>,  // 0–100
}

#[derive(Debug, Clone, Default)]
pub struct GateState {
    pub on:        Option<bool>,
    pub threshold: Option<u8>, // 0–100
    pub release:   Option<u8>, // 0–100
}

#[derive(Debug, Clone, Default)]
pub struct THR10State {
    pub name:       Option<String>,
    pub edited:     Option<bool>,
    pub stored:     Option<bool>,
    pub amp:        AmpState,
    pub cab:        CabState,
    pub compressor: CompressorState,
    pub modulation: ModulationState,
    pub delay:      DelayState,
    pub reverb:     ReverbState,
    pub gate:       GateState,
}

/// A human-readable description of a single changed field.
pub struct FieldDiff {
    pub live:   String,
    pub staged: String,
}

/// Merge `patch` on top of `live`: any `Some` field in `patch` overrides `live`.
pub fn merge_state(live: &THR10State, patch: &THR10State) -> THR10State {
    THR10State {
        name:   patch.name.clone().or_else(|| live.name.clone()),
        edited: patch.edited.or(live.edited),
        stored: patch.stored.or(live.stored),
        amp: AmpState {
            model:  patch.amp.model.or(live.amp.model),
            gain:   patch.amp.gain.or(live.amp.gain),
            master: patch.amp.master.or(live.amp.master),
            bass:   patch.amp.bass.or(live.amp.bass),
            middle: patch.amp.middle.or(live.amp.middle),
            treble: patch.amp.treble.or(live.amp.treble),
        },
        cab: CabState {
            model: patch.cab.model.or(live.cab.model),
        },
        compressor: CompressorState {
            on:        patch.compressor.on.or(live.compressor.on),
            kind:      patch.compressor.kind.or(live.compressor.kind),
            sustain:   patch.compressor.sustain.or(live.compressor.sustain),
            output:    patch.compressor.output.or(live.compressor.output),
            threshold: patch.compressor.threshold.or(live.compressor.threshold),
            attack:    patch.compressor.attack.or(live.compressor.attack),
            release:   patch.compressor.release.or(live.compressor.release),
            ratio:     patch.compressor.ratio.or(live.compressor.ratio),
            knee:      patch.compressor.knee.or(live.compressor.knee),
        },
        modulation: ModulationState {
            on:       patch.modulation.on.or(live.modulation.on),
            kind:     patch.modulation.kind.or(live.modulation.kind),
            speed:    patch.modulation.speed.or(live.modulation.speed),
            depth:    patch.modulation.depth.or(live.modulation.depth),
            mix:      patch.modulation.mix.or(live.modulation.mix),
            manual:   patch.modulation.manual.or(live.modulation.manual),
            feedback: patch.modulation.feedback.or(live.modulation.feedback),
            spread:   patch.modulation.spread.or(live.modulation.spread),
            freq:     patch.modulation.freq.or(live.modulation.freq),
        },
        delay: DelayState {
            on:       patch.delay.on.or(live.delay.on),
            time:     patch.delay.time.or(live.delay.time),
            feedback: patch.delay.feedback.or(live.delay.feedback),
            high_cut: patch.delay.high_cut.or(live.delay.high_cut),
            low_cut:  patch.delay.low_cut.or(live.delay.low_cut),
            level:    patch.delay.level.or(live.delay.level),
        },
        reverb: ReverbState {
            on:         patch.reverb.on.or(live.reverb.on),
            kind:       patch.reverb.kind.or(live.reverb.kind),
            time:       patch.reverb.time.or(live.reverb.time),
            pre:        patch.reverb.pre.or(live.reverb.pre),
            low_cut:    patch.reverb.low_cut.or(live.reverb.low_cut),
            high_cut:   patch.reverb.high_cut.or(live.reverb.high_cut),
            high_ratio: patch.reverb.high_ratio.or(live.reverb.high_ratio),
            low_ratio:  patch.reverb.low_ratio.or(live.reverb.low_ratio),
            level:      patch.reverb.level.or(live.reverb.level),
            reverb:     patch.reverb.reverb.or(live.reverb.reverb),
            filter:     patch.reverb.filter.or(live.reverb.filter),
        },
        gate: GateState {
            on:        patch.gate.on.or(live.gate.on),
            threshold: patch.gate.threshold.or(live.gate.threshold),
            release:   patch.gate.release.or(live.gate.release),
        },
    }
}

/// Return a map of field paths to (live_value, staged_value) for fields that differ.
pub fn diff_state(live: &THR10State, staged: &THR10State) -> HashMap<&'static str, FieldDiff> {
    let mut diffs = HashMap::new();

    macro_rules! chk {
        ($path:expr, $a:expr, $b:expr) => {
            if $a != $b {
                diffs.insert($path, FieldDiff {
                    live:   format!("{:?}", $a),
                    staged: format!("{:?}", $b),
                });
            }
        };
    }

    chk!("name",   live.name,   staged.name);
    chk!("amp.model",  live.amp.model,  staged.amp.model);
    chk!("amp.gain",   live.amp.gain,   staged.amp.gain);
    chk!("amp.master", live.amp.master, staged.amp.master);
    chk!("amp.bass",   live.amp.bass,   staged.amp.bass);
    chk!("amp.middle", live.amp.middle, staged.amp.middle);
    chk!("amp.treble", live.amp.treble, staged.amp.treble);
    chk!("cab.model",  live.cab.model,  staged.cab.model);
    chk!("comp.on",        live.compressor.on,        staged.compressor.on);
    chk!("comp.kind",      live.compressor.kind,      staged.compressor.kind);
    chk!("comp.sustain",   live.compressor.sustain,   staged.compressor.sustain);
    chk!("comp.output",    live.compressor.output,    staged.compressor.output);
    chk!("comp.threshold", live.compressor.threshold, staged.compressor.threshold);
    chk!("comp.attack",    live.compressor.attack,    staged.compressor.attack);
    chk!("comp.release",   live.compressor.release,   staged.compressor.release);
    chk!("comp.ratio",     live.compressor.ratio,     staged.compressor.ratio);
    chk!("comp.knee",      live.compressor.knee,      staged.compressor.knee);
    chk!("mod.on",       live.modulation.on,       staged.modulation.on);
    chk!("mod.kind",     live.modulation.kind,     staged.modulation.kind);
    chk!("mod.speed",    live.modulation.speed,    staged.modulation.speed);
    chk!("mod.depth",    live.modulation.depth,    staged.modulation.depth);
    chk!("mod.mix",      live.modulation.mix,      staged.modulation.mix);
    chk!("mod.manual",   live.modulation.manual,   staged.modulation.manual);
    chk!("mod.feedback", live.modulation.feedback, staged.modulation.feedback);
    chk!("mod.spread",   live.modulation.spread,   staged.modulation.spread);
    chk!("mod.freq",     live.modulation.freq,     staged.modulation.freq);
    chk!("delay.on",       live.delay.on,       staged.delay.on);
    chk!("delay.time",     live.delay.time,     staged.delay.time);
    chk!("delay.feedback", live.delay.feedback, staged.delay.feedback);
    chk!("delay.high_cut", live.delay.high_cut, staged.delay.high_cut);
    chk!("delay.low_cut",  live.delay.low_cut,  staged.delay.low_cut);
    chk!("delay.level",    live.delay.level,    staged.delay.level);
    chk!("reverb.on",         live.reverb.on,         staged.reverb.on);
    chk!("reverb.kind",       live.reverb.kind,       staged.reverb.kind);
    chk!("reverb.time",       live.reverb.time,       staged.reverb.time);
    chk!("reverb.pre",        live.reverb.pre,        staged.reverb.pre);
    chk!("reverb.low_cut",    live.reverb.low_cut,    staged.reverb.low_cut);
    chk!("reverb.high_cut",   live.reverb.high_cut,   staged.reverb.high_cut);
    chk!("reverb.high_ratio", live.reverb.high_ratio, staged.reverb.high_ratio);
    chk!("reverb.low_ratio",  live.reverb.low_ratio,  staged.reverb.low_ratio);
    chk!("reverb.level",      live.reverb.level,      staged.reverb.level);
    chk!("reverb.reverb",     live.reverb.reverb,     staged.reverb.reverb);
    chk!("reverb.filter",     live.reverb.filter,     staged.reverb.filter);
    chk!("gate.on",        live.gate.on,        staged.gate.on);
    chk!("gate.threshold", live.gate.threshold, staged.gate.threshold);
    chk!("gate.release",   live.gate.release,   staged.gate.release);

    diffs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_prefers_patch() {
        let live = THR10State { amp: AmpState { gain: Some(50), ..Default::default() }, ..Default::default() };
        let patch = THR10State { amp: AmpState { gain: Some(75), ..Default::default() }, ..Default::default() };
        let merged = merge_state(&live, &patch);
        assert_eq!(merged.amp.gain, Some(75));
    }

    #[test]
    fn merge_keeps_live_when_patch_is_none() {
        let live = THR10State { amp: AmpState { gain: Some(50), bass: Some(30), ..Default::default() }, ..Default::default() };
        let patch = THR10State { amp: AmpState { gain: Some(75), ..Default::default() }, ..Default::default() };
        let merged = merge_state(&live, &patch);
        assert_eq!(merged.amp.bass, Some(30));
    }

    #[test]
    fn diff_detects_change() {
        let a = THR10State { amp: AmpState { gain: Some(50), ..Default::default() }, ..Default::default() };
        let b = THR10State { amp: AmpState { gain: Some(75), ..Default::default() }, ..Default::default() };
        let d = diff_state(&a, &b);
        assert!(d.contains_key("amp.gain"));
        assert!(!d.contains_key("amp.bass"));
    }
}
