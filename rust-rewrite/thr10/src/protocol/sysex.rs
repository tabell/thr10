use super::constants::{SYSEX_START, SYSEX_STOP};

/// Yamaha checksum: two's-complement of the sum of payload bytes, masked to 7 bits.
pub fn calculate_checksum(payload: &[u8]) -> u8 {
    let sum: u16 = payload.iter().map(|&b| b as u16).sum();
    (((!sum).wrapping_add(1)) & 0x7f) as u8
}

pub fn is_valid_checksum(payload: &[u8], checksum: u8) -> bool {
    calculate_checksum(payload) == checksum
}

/// Encode a 14-bit value into two MIDI bytes (high 7 bits, low 7 bits).
/// Python: `((i & 0x3f80) << 1) | (i & 0x007f)` packed as big-endian u16.
pub fn encode_midi_int(val: u16) -> [u8; 2] {
    let encoded = ((val & 0x3f80) << 1) | (val & 0x007f);
    [((encoded >> 8) & 0xff) as u8, (encoded & 0xff) as u8]
}

/// Decode two MIDI bytes back to a 14-bit value.
pub fn decode_midi_int(hi: u8, lo: u8) -> u16 {
    let raw = ((hi as u16) << 8) | (lo as u16);
    (((raw & 0x7f00) >> 1) | (raw & 0x007f)) as u16
}

/// Extract complete SysEx messages (0xf0 … 0xf7) from a raw byte buffer.
/// Incomplete trailing frames are discarded.
pub fn extract_sysex_messages(data: &[u8]) -> Vec<Vec<u8>> {
    let mut messages = Vec::new();
    let mut i = 0;
    while i < data.len() {
        if data[i] == SYSEX_START {
            if let Some(end) = data[i..].iter().position(|&b| b == SYSEX_STOP) {
                let end_abs = i + end;
                messages.push(data[i..=end_abs].to_vec());
                i = end_abs + 1;
                continue;
            }
        }
        i += 1;
    }
    messages
}

/// If `data` starts with `prefix` and ends with SYSEX_STOP, return the bytes between.
pub fn extract_command_payload<'a>(data: &'a [u8], prefix: &[u8]) -> Option<&'a [u8]> {
    if data.starts_with(prefix) && data.last() == Some(&SYSEX_STOP) {
        Some(&data[prefix.len()..data.len() - 1])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksum_roundtrip() {
        let payload = &[0x01, 0x02, 0x03, 0x7f];
        let cs = calculate_checksum(payload);
        assert!(is_valid_checksum(payload, cs));
        assert!(!is_valid_checksum(payload, cs.wrapping_add(1)));
    }

    #[test]
    fn checksum_zero_payload() {
        // sum=0 → (~0+1) & 0x7f = 1 & 0x7f = 1
        assert_eq!(calculate_checksum(&[]), 1);
    }

    #[test]
    fn midi_int_roundtrip() {
        for val in [0u16, 1, 100, 500, 9999, 0x3fff] {
            let encoded = encode_midi_int(val);
            assert_eq!(decode_midi_int(encoded[0], encoded[1]), val, "failed for {val}");
        }
    }

    #[test]
    fn sysex_extraction() {
        let data = &[0x00, 0xf0, 0x43, 0x7d, 0xf7, 0x00, 0xf0, 0x01, 0xf7];
        let msgs = extract_sysex_messages(data);
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0], vec![0xf0, 0x43, 0x7d, 0xf7]);
        assert_eq!(msgs[1], vec![0xf0, 0x01, 0xf7]);
    }

    #[test]
    fn sysex_incomplete_frame_discarded() {
        let data = &[0xf0, 0x43, 0x7d, 0xf7, 0xf0, 0x01]; // second frame has no stop
        let msgs = extract_sysex_messages(data);
        assert_eq!(msgs.len(), 1);
    }
}
