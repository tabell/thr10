use crate::{
    Error,
    model::enums::*,
    model::thr10::*,
};

/// Parse text config lines into a partial THR10State.
/// Lines starting with `#` or empty lines are silently ignored.
/// Only fields present in the input are set; all others remain `None`.
pub fn state_from_text(lines: impl IntoIterator<Item = impl AsRef<str>>) -> Result<THR10State, Error> {
    let mut state = THR10State::default();
    let mut comp_kind: Option<CompressorKind> = None;
    let mut mod_kind: Option<ModulationKind> = None;
    let mut reverb_kind: Option<ReverbKind> = None;

    for (line_num, line) in lines.into_iter().enumerate() {
        let line = line.as_ref().trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let (label, values_str) = split_label(line).ok_or_else(|| Error::ParseError {
            line: line_num,
            message: format!("no colon found in {line:?}"),
        })?;

        let kvs = parse_values(values_str);

        match label.to_lowercase().as_str() {
            "name" => {
                state.name = Some(values_str.trim().to_string());
            }
            "amp" => {
                if let Some(v) = kvs.get("") {
                    state.amp.model = AmpModel::try_from(v.as_str()).ok();
                }
            }
            "control" => {
                if let Some(v) = kvs.get("gain")   { state.amp.gain   = parse_u8(v); }
                if let Some(v) = kvs.get("master") { state.amp.master = parse_u8(v); }
                if let Some(v) = kvs.get("bass")   { state.amp.bass   = parse_u8(v); }
                if let Some(v) = kvs.get("middle") { state.amp.middle = parse_u8(v); }
                if let Some(v) = kvs.get("treble") { state.amp.treble = parse_u8(v); }
            }
            "cab" => {
                if let Some(v) = kvs.get("") {
                    state.cab.model = CabModel::try_from(v.as_str()).ok();
                }
            }
            "compressor" => {
                // on/off
                if kvs.get("").map(|v| v.to_lowercase() == "on").unwrap_or(false) {
                    state.compressor.on = Some(true);
                } else if kvs.get("").map(|v| v.to_lowercase() == "off").unwrap_or(false) {
                    state.compressor.on = Some(false);
                } else {
                    // type + params
                    if let Some(v) = kvs.get("") {
                        if let Ok(k) = CompressorKind::try_from(v.as_str()) {
                            comp_kind = Some(k);
                            state.compressor.kind = Some(k);
                        }
                    }
                    if let Some(k) = comp_kind {
                        match k {
                            CompressorKind::Stomp => {
                                if let Some(v) = kvs.get("sustain") { state.compressor.sustain = parse_u8(v); }
                                if let Some(v) = kvs.get("output")  { state.compressor.output  = parse_u16(v); }
                            }
                            CompressorKind::Rack => {
                                if let Some(v) = kvs.get("threshold") { state.compressor.threshold = parse_u16(v); }
                                if let Some(v) = kvs.get("attack")    { state.compressor.attack    = parse_u8(v); }
                                if let Some(v) = kvs.get("release")   { state.compressor.release   = parse_u8(v); }
                                if let Some(v) = kvs.get("ratio")     { state.compressor.ratio     = CompressorRatio::try_from(v.as_str()).ok(); }
                                if let Some(v) = kvs.get("knee")      { state.compressor.knee      = CompressorKnee::try_from(v.as_str()).ok(); }
                                if let Some(v) = kvs.get("output")    { state.compressor.output    = parse_u16(v); }
                            }
                        }
                    }
                }
            }
            "modulation" => {
                if kvs.get("").map(|v| v.to_lowercase() == "on").unwrap_or(false) {
                    state.modulation.on = Some(true);
                } else if kvs.get("").map(|v| v.to_lowercase() == "off").unwrap_or(false) {
                    state.modulation.on = Some(false);
                } else {
                    if let Some(v) = kvs.get("") {
                        if let Ok(k) = ModulationKind::try_from(v.as_str()) {
                            mod_kind = Some(k);
                            state.modulation.kind = Some(k);
                        }
                    }
                    if let Some(k) = mod_kind {
                        match k {
                            ModulationKind::Chorus => {
                                if let Some(v) = kvs.get("speed") { state.modulation.speed = parse_u8(v); }
                                if let Some(v) = kvs.get("depth") { state.modulation.depth = parse_u8(v); }
                                if let Some(v) = kvs.get("mix")   { state.modulation.mix   = parse_u8(v); }
                            }
                            ModulationKind::Flanger => {
                                if let Some(v) = kvs.get("speed")    { state.modulation.speed    = parse_u8(v); }
                                if let Some(v) = kvs.get("manual")   { state.modulation.manual   = parse_u8(v); }
                                if let Some(v) = kvs.get("depth")    { state.modulation.depth    = parse_u8(v); }
                                if let Some(v) = kvs.get("feedback") { state.modulation.feedback = parse_u8(v); }
                                if let Some(v) = kvs.get("spread")   { state.modulation.spread   = parse_u8(v); }
                            }
                            ModulationKind::Tremelo => {
                                if let Some(v) = kvs.get("freq")  { state.modulation.freq  = parse_u8(v); }
                                if let Some(v) = kvs.get("depth") { state.modulation.depth = parse_u8(v); }
                            }
                            ModulationKind::Phaser => {
                                if let Some(v) = kvs.get("speed")    { state.modulation.speed    = parse_u8(v); }
                                if let Some(v) = kvs.get("manual")   { state.modulation.manual   = parse_u8(v); }
                                if let Some(v) = kvs.get("depth")    { state.modulation.depth    = parse_u8(v); }
                                if let Some(v) = kvs.get("feedback") { state.modulation.feedback = parse_u8(v); }
                            }
                        }
                    }
                }
            }
            "delay" => {
                if kvs.get("").map(|v| v.to_lowercase() == "on").unwrap_or(false) {
                    state.delay.on = Some(true);
                } else if kvs.get("").map(|v| v.to_lowercase() == "off").unwrap_or(false) {
                    state.delay.on = Some(false);
                } else {
                    if let Some(v) = kvs.get("time")     { state.delay.time     = parse_u16(v); }
                    if let Some(v) = kvs.get("feedback") { state.delay.feedback = parse_u8(v); }
                    if let Some(v) = kvs.get("high cut") { state.delay.high_cut = parse_u16(v); }
                    if let Some(v) = kvs.get("low cut")  { state.delay.low_cut  = parse_u16(v); }
                    if let Some(v) = kvs.get("level")    { state.delay.level    = parse_u8(v); }
                }
            }
            "reverb" => {
                if kvs.get("").map(|v| v.to_lowercase() == "on").unwrap_or(false) {
                    state.reverb.on = Some(true);
                } else if kvs.get("").map(|v| v.to_lowercase() == "off").unwrap_or(false) {
                    state.reverb.on = Some(false);
                } else {
                    if let Some(v) = kvs.get("") {
                        if let Ok(k) = ReverbKind::try_from(v.as_str()) {
                            reverb_kind = Some(k);
                            state.reverb.kind = Some(k);
                        }
                    }
                    if let Some(k) = reverb_kind {
                        match k {
                            ReverbKind::Spring => {
                                if let Some(v) = kvs.get("reverb") { state.reverb.reverb = parse_u8(v); }
                                if let Some(v) = kvs.get("filter") { state.reverb.filter = parse_u8(v); }
                            }
                            _ => {
                                if let Some(v) = kvs.get("time")       { state.reverb.time       = parse_u16(v); }
                                if let Some(v) = kvs.get("pre")        { state.reverb.pre        = parse_u16(v); }
                                if let Some(v) = kvs.get("low cut")    { state.reverb.low_cut    = parse_u16(v); }
                                if let Some(v) = kvs.get("high cut")   { state.reverb.high_cut   = parse_u16(v); }
                                if let Some(v) = kvs.get("high ratio") { state.reverb.high_ratio = parse_u8(v); }
                                if let Some(v) = kvs.get("low ratio")  { state.reverb.low_ratio  = parse_u8(v); }
                                if let Some(v) = kvs.get("level")      { state.reverb.level      = parse_u8(v); }
                            }
                        }
                    }
                }
            }
            "gate" => {
                if kvs.get("").map(|v| v.to_lowercase() == "on").unwrap_or(false) {
                    state.gate.on = Some(true);
                } else if kvs.get("").map(|v| v.to_lowercase() == "off").unwrap_or(false) {
                    state.gate.on = Some(false);
                } else {
                    if let Some(v) = kvs.get("threshold") { state.gate.threshold = parse_u8(v); }
                    if let Some(v) = kvs.get("release")   { state.gate.release   = parse_u8(v); }
                }
            }
            "edited" | "edit" => { state.edited = Some(true); }
            "stored" => { state.stored = Some(true); }
            _ => {} // Unknown labels are silently ignored for forward-compatibility.
        }
    }

    Ok(state)
}

/// Serialize a THR10State to text config lines.
pub fn state_to_text(state: &THR10State) -> Vec<String> {
    let mut lines = Vec::new();

    if let Some(ref name) = state.name {
        lines.push(format!("Name: {name}"));
    }

    if let Some(model) = state.amp.model {
        lines.push(format!("Amp: {model}"));
    }

    {
        let parts: Vec<String> = [
            state.amp.gain.map(|v| format!("Gain {v}")),
            state.amp.master.map(|v| format!("Master {v}")),
            state.amp.bass.map(|v| format!("Bass {v}")),
            state.amp.middle.map(|v| format!("Middle {v}")),
            state.amp.treble.map(|v| format!("Treble {v}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !parts.is_empty() {
            lines.push(format!("Control: {}", parts.join(", ")));
        }
    }

    if let Some(model) = state.cab.model {
        lines.push(format!("Cab: {model}"));
    }

    // Compressor
    match state.compressor.on {
        Some(true)  => lines.push("Compressor: On".to_string()),
        Some(false) => lines.push("Compressor: Off".to_string()),
        None => {}
    }
    match state.compressor.kind {
        Some(CompressorKind::Stomp) => {
            let mut parts = vec!["Stomp".to_string()];
            if let Some(v) = state.compressor.sustain { parts.push(format!("Sustain {v}")); }
            if let Some(v) = state.compressor.output  { parts.push(format!("Output {v}")); }
            lines.push(format!("Compressor: {}", parts.join(", ")));
        }
        Some(CompressorKind::Rack) => {
            let mut parts = vec!["Rack".to_string()];
            if let Some(v) = state.compressor.threshold { parts.push(format!("Threshold {v}")); }
            if let Some(v) = state.compressor.attack    { parts.push(format!("Attack {v}")); }
            if let Some(v) = state.compressor.release   { parts.push(format!("Release {v}")); }
            if let Some(v) = state.compressor.ratio     { parts.push(format!("Ratio {v}")); }
            if let Some(v) = state.compressor.knee      { parts.push(format!("Knee {v}")); }
            if let Some(v) = state.compressor.output    { parts.push(format!("Output {v}")); }
            lines.push(format!("Compressor: {}", parts.join(", ")));
        }
        None => {}
    }

    // Modulation
    match state.modulation.on {
        Some(true)  => lines.push("Modulation: On".to_string()),
        Some(false) => lines.push("Modulation: Off".to_string()),
        None => {}
    }
    match state.modulation.kind {
        Some(ModulationKind::Chorus) => {
            let mut parts = vec!["Chorus".to_string()];
            if let Some(v) = state.modulation.speed { parts.push(format!("Speed {v}")); }
            if let Some(v) = state.modulation.depth { parts.push(format!("Depth {v}")); }
            if let Some(v) = state.modulation.mix   { parts.push(format!("Mix {v}")); }
            lines.push(format!("Modulation: {}", parts.join(", ")));
        }
        Some(ModulationKind::Flanger) => {
            let mut parts = vec!["Flanger".to_string()];
            if let Some(v) = state.modulation.speed    { parts.push(format!("Speed {v}")); }
            if let Some(v) = state.modulation.manual   { parts.push(format!("Manual {v}")); }
            if let Some(v) = state.modulation.depth    { parts.push(format!("Depth {v}")); }
            if let Some(v) = state.modulation.feedback { parts.push(format!("Feedback {v}")); }
            if let Some(v) = state.modulation.spread   { parts.push(format!("Spread {v}")); }
            lines.push(format!("Modulation: {}", parts.join(", ")));
        }
        Some(ModulationKind::Tremelo) => {
            let mut parts = vec!["Tremelo".to_string()];
            if let Some(v) = state.modulation.freq  { parts.push(format!("Freq {v}")); }
            if let Some(v) = state.modulation.depth { parts.push(format!("Depth {v}")); }
            lines.push(format!("Modulation: {}", parts.join(", ")));
        }
        Some(ModulationKind::Phaser) => {
            let mut parts = vec!["Phaser".to_string()];
            if let Some(v) = state.modulation.speed    { parts.push(format!("Speed {v}")); }
            if let Some(v) = state.modulation.manual   { parts.push(format!("Manual {v}")); }
            if let Some(v) = state.modulation.depth    { parts.push(format!("Depth {v}")); }
            if let Some(v) = state.modulation.feedback { parts.push(format!("Feedback {v}")); }
            lines.push(format!("Modulation: {}", parts.join(", ")));
        }
        None => {}
    }

    // Delay
    match state.delay.on {
        Some(true)  => lines.push("Delay: On".to_string()),
        Some(false) => lines.push("Delay: Off".to_string()),
        None => {}
    }
    {
        let parts: Vec<String> = [
            state.delay.time.map(|v| format!("Time {v}")),
            state.delay.feedback.map(|v| format!("Feedback {v}")),
            state.delay.high_cut.map(|v| format!("High Cut {v}")),
            state.delay.low_cut.map(|v| format!("Low Cut {v}")),
            state.delay.level.map(|v| format!("Level {v}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !parts.is_empty() {
            lines.push(format!("Delay: {}", parts.join(", ")));
        }
    }

    // Reverb
    match state.reverb.on {
        Some(true)  => lines.push("Reverb: On".to_string()),
        Some(false) => lines.push("Reverb: Off".to_string()),
        None => {}
    }
    match state.reverb.kind {
        Some(ReverbKind::Spring) => {
            let mut parts = vec!["Spring".to_string()];
            if let Some(v) = state.reverb.reverb { parts.push(format!("Reverb {v}")); }
            if let Some(v) = state.reverb.filter { parts.push(format!("Filter {v}")); }
            lines.push(format!("Reverb: {}", parts.join(", ")));
        }
        Some(kind) => {
            let mut parts = vec![kind.to_string()];
            if let Some(v) = state.reverb.time       { parts.push(format!("Time {v}")); }
            if let Some(v) = state.reverb.pre        { parts.push(format!("Pre {v}")); }
            if let Some(v) = state.reverb.low_cut    { parts.push(format!("Low Cut {v}")); }
            if let Some(v) = state.reverb.high_cut   { parts.push(format!("High Cut {v}")); }
            if let Some(v) = state.reverb.high_ratio { parts.push(format!("High Ratio {v}")); }
            if let Some(v) = state.reverb.low_ratio  { parts.push(format!("Low Ratio {v}")); }
            if let Some(v) = state.reverb.level      { parts.push(format!("Level {v}")); }
            lines.push(format!("Reverb: {}", parts.join(", ")));
        }
        None => {}
    }

    // Gate
    match state.gate.on {
        Some(true)  => lines.push("Gate: On".to_string()),
        Some(false) => lines.push("Gate: Off".to_string()),
        None => {}
    }
    {
        let parts: Vec<String> = [
            state.gate.threshold.map(|v| format!("Threshold {v}")),
            state.gate.release.map(|v| format!("Release {v}")),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !parts.is_empty() {
            lines.push(format!("Gate: {}", parts.join(", ")));
        }
    }

    lines
}

// ── Parsing helpers ──────────────────────────────────────────────────────────

/// Split "Label: rest" into ("Label", "rest"). Returns None if no colon found.
fn split_label(line: &str) -> Option<(&str, &str)> {
    let idx = line.find(':')?;
    Some((line[..idx].trim(), line[idx + 1..].trim()))
}

/// Parse comma-separated "Name Value" pairs from the values portion of a config line.
/// A bare word with no preceding name gets key "".
/// Key names are lowercased; values keep their original case.
///
/// Examples:
///   "Clean"                → {"": "Clean"}
///   "Gain 50, Master 100"  → {"gain": "50", "master": "100"}
///   "High Cut 1000"        → {"high cut": "1000"}
fn parse_values(values_str: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    for token in values_str.split(',') {
        let token = token.trim();
        if token.is_empty() { continue; }
        // Split on the LAST space to handle multi-word keys like "High Cut 1000".
        // If there is no space, the whole token is treated as a bare value ("Clean").
        match token.rsplit_once(' ') {
            Some((name, value)) => {
                // Verify the value looks like a number or a word; if the "value" part is
                // purely alphabetic and the "name" part contains digits, it's a bare word.
                if value.chars().all(|c| c.is_ascii_alphanumeric() || c == ':' || c == '.') {
                    map.insert(name.trim().to_lowercase(), value.trim().to_string());
                } else {
                    map.insert(String::new(), token.to_string());
                }
            }
            None => {
                map.insert(String::new(), token.to_string());
            }
        }
    }
    map
}

fn parse_u8(s: &str) -> Option<u8> { s.trim().parse().ok() }
fn parse_u16(s: &str) -> Option<u16> { s.trim().parse().ok() }

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_CONFIG: &str = "\
Name: My Preset
Amp: Clean
Control: Gain 50, Master 100, Bass 75, Middle 50, Treble 75
Cab: US2x12
Compressor: Off
Compressor: Stomp, Sustain 50, Output 50
Modulation: Off
Modulation: Chorus, Speed 50, Depth 30, Mix 20
Delay: On
Delay: Time 500, Feedback 50, High Cut 5000, Low Cut 100, Level 30
Reverb: On
Reverb: Hall, Time 50, Pre 1000, Low Cut 200, High Cut 8000, High Ratio 5, Low Ratio 8, Level 40
Gate: Off
Gate: Threshold 10, Release 20
";

    #[test]
    fn parse_full_config() {
        let state = state_from_text(FULL_CONFIG.lines()).unwrap();
        assert_eq!(state.name, Some("My Preset".to_string()));
        assert_eq!(state.amp.model, Some(AmpModel::Clean));
        assert_eq!(state.amp.gain, Some(50));
        assert_eq!(state.cab.model, Some(CabModel::Us2x12));
        assert_eq!(state.compressor.kind, Some(CompressorKind::Stomp));
        assert_eq!(state.compressor.sustain, Some(50));
        assert_eq!(state.modulation.kind, Some(ModulationKind::Chorus));
        assert_eq!(state.modulation.mix, Some(20));
        assert_eq!(state.delay.on, Some(false)); // last Delay: Off wins
        assert_eq!(state.delay.time, Some(500));
        assert_eq!(state.delay.high_cut, Some(5000));
        assert_eq!(state.reverb.kind, Some(ReverbKind::Hall));
        assert_eq!(state.reverb.high_ratio, Some(5));
        assert_eq!(state.gate.threshold, Some(10));
    }

    #[test]
    fn text_roundtrip() {
        let state = state_from_text(FULL_CONFIG.lines()).unwrap();
        let lines = state_to_text(&state);
        let recovered = state_from_text(lines.iter()).unwrap();
        assert_eq!(recovered.amp.gain, state.amp.gain);
        assert_eq!(recovered.delay.time, state.delay.time);
        assert_eq!(recovered.reverb.high_ratio, state.reverb.high_ratio);
    }

    #[test]
    fn comment_and_blank_lines_ignored() {
        let config = "# comment\n\nAmp: Lead\n";
        let state = state_from_text(config.lines()).unwrap();
        assert_eq!(state.amp.model, Some(AmpModel::Lead));
    }

    #[test]
    fn spring_reverb_text() {
        let config = "Reverb: Spring, Reverb 60, Filter 40\n";
        let state = state_from_text(config.lines()).unwrap();
        assert_eq!(state.reverb.kind, Some(ReverbKind::Spring));
        assert_eq!(state.reverb.reverb, Some(60));
        assert_eq!(state.reverb.filter, Some(40));
    }

    #[test]
    fn rack_compressor_text() {
        let config = "Compressor: Rack, Threshold 300, Attack 20, Release 50, Ratio 1:4, Knee Medium, Output 400\n";
        let state = state_from_text(config.lines()).unwrap();
        assert_eq!(state.compressor.kind, Some(CompressorKind::Rack));
        assert_eq!(state.compressor.threshold, Some(300));
        assert_eq!(state.compressor.ratio, Some(CompressorRatio::R1_4));
        assert_eq!(state.compressor.knee, Some(CompressorKnee::Medium));
    }
}
