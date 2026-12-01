//! Spot measurements taken on the watch, ported from `ManualSamplesParser.java`
//! (version 1 only, the one the Redmi Watch 5 Lite lists).

/// `(unix seconds, percent)` of each SpO2 measurement in the file.
pub fn spo2(file: &[u8]) -> Vec<(u32, u32)> {
    // 7 id bytes (version at 5), 1 padding byte, 1 header byte, 6-byte samples, CRC
    const SAMPLES: usize = 9;
    const SPO2: u8 = 2;
    if file.len() < SAMPLES + 4 || file[5] != 1 || !matches!(file[8], 0xe0 | 0xff) {
        return vec![];
    }
    file[SAMPLES..file.len() - 4]
        .chunks_exact(6)
        .filter(|s| s[4] == SPO2 && (1..=100).contains(&s[5]))
        .map(|s| (u32::from_le_bytes([s[0], s[1], s[2], s[3]]), u32::from(s[5])))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(version: u8, samples: &[(u32, u8, u8)]) -> Vec<u8> {
        let mut data = vec![0x39, 0xcd, 0x0d, 0x6b, 0xf4, version, 0x18, 0x00, 0xe0];
        for &(time, kind, value) in samples {
            data.extend(time.to_le_bytes());
            data.extend([kind, value]);
        }
        data.extend([0; 4]);
        data
    }

    #[test]
    fn reads_only_the_spo2_samples() {
        let data = file(1, &[(100, 1, 80), (200, 2, 96), (300, 3, 40), (400, 2, 99)]);
        assert_eq!(spo2(&data), vec![(200, 96), (400, 99)]);
    }

    #[test]
    fn ignores_impossible_values() {
        assert_eq!(spo2(&file(1, &[(100, 2, 0), (200, 2, 101)])), vec![]);
    }

    #[test]
    fn rejects_other_versions_headers_and_short_files() {
        assert_eq!(spo2(&file(2, &[(100, 2, 96)])), vec![]);
        let mut data = file(1, &[(100, 2, 96)]);
        data[8] = 0x01;
        assert_eq!(spo2(&data), vec![]);
        assert_eq!(spo2(&data[..10]), vec![]);
    }
}
