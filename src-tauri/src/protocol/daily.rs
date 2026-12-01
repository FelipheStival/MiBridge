//! Daily summary file, ported from `DailySummaryParser.java` (version 5 only, the one
//! the Redmi Watch 5 Lite lists; older versions have another header size).

/// `None` means the watch flagged the field as not measured.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct DailySummary {
    pub steps: Option<u32>,
    pub active_calories: Option<u32>,
    pub calories: Option<u32>,
    pub standing_hours: Option<u32>,
    pub heart_resting: Option<u32>,
    pub heart_min: Option<u32>,
    pub heart_max: Option<u32>,
    pub heart_avg: Option<u32>,
    pub stress_avg: Option<u32>,
    pub spo2_avg: Option<u32>,
}

/// `file` is the whole download: id, padding, validity bitmap, fields and CRC.
pub fn parse(file: &[u8]) -> Option<DailySummary> {
    // 7 id bytes (version at 5), 1 padding byte, 4 bitmap bytes, 32 slots, CRC
    const SIZES: [usize; 32] = [4, 2, 1, 1, 1, 4, 1, 4, 1, 1, 1, 1, 3, 2, 2, 1, 1, 4, 1, 4, 1, 2, 2, 1, 1, 1, 1, 2, 1, 1, 2, 2];
    const FIELDS: usize = 12;
    if *file.get(5)? != 5 || file.len() < FIELDS + SIZES[..=20].iter().sum::<usize>() + 4 {
        return None;
    }
    let slot = |index: usize| {
        let flagged = file[8 + index / 8] & (0x80 >> (index % 8)) != 0;
        flagged.then(|| {
            let start = FIELDS + SIZES[..index].iter().sum::<usize>();
            file[start..start + SIZES[index]].iter().rev().fold(0u32, |value, &byte| value << 8 | u32::from(byte))
        })
    };
    // zero is the watch's "no reading" for body measurements
    let reading = |index| slot(index).filter(|&value| value > 0);
    Some(DailySummary {
        steps: slot(0),
        active_calories: slot(1),
        heart_resting: reading(3),
        heart_max: reading(4),
        heart_min: reading(6),
        heart_avg: reading(8),
        stress_avg: reading(9),
        // one bit per hour of the day
        standing_hours: slot(12).map(u32::count_ones),
        calories: slot(13),
        spo2_avg: reading(20),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Field sizes in `DailySummaryParser.SLOTS`, in order.
    const SIZES: [usize; 32] = [4, 2, 1, 1, 1, 4, 1, 4, 1, 1, 1, 1, 3, 2, 2, 1, 1, 4, 1, 4, 1, 2, 2, 1, 1, 1, 1, 2, 1, 1, 2, 2];

    fn file(values: &[(usize, u32)]) -> Vec<u8> {
        let mut header = [0u8; 4];
        let mut fields: Vec<Vec<u8>> = SIZES.iter().map(|&n| vec![0xEE; n]).collect();
        for &(slot, value) in values {
            header[slot / 8] |= 0x80 >> (slot % 8);
            fields[slot] = value.to_le_bytes()[..SIZES[slot]].to_vec();
        }
        let mut data = vec![0x00, 0x40, 0x0c, 0x6b, 0xf4, 5, 1, 0];
        data.extend(header);
        data.extend(fields.concat());
        data.extend([0; 4]);
        data
    }

    #[test]
    fn reads_each_field_from_its_slot() {
        let data = file(&[
            (0, 70_000), (1, 321), (3, 58), (4, 142), (6, 51), (8, 77), (9, 33),
            // hours 0, 9 and 23
            (12, 0x80_0201), (13, 1900), (20, 97),
        ]);
        assert_eq!(
            parse(&data),
            Some(DailySummary {
                steps: Some(70_000),
                active_calories: Some(321),
                calories: Some(1900),
                standing_hours: Some(3),
                heart_resting: Some(58),
                heart_min: Some(51),
                heart_max: Some(142),
                heart_avg: Some(77),
                stress_avg: Some(33),
                spo2_avg: Some(97),
            })
        );
    }

    /// The Redmi Watch 5 Lite sends 30 of the 32 slots (69 bytes); the last used one is 20.
    #[test]
    fn file_without_the_trailing_reserved_slots_is_read() {
        let mut data = file(&[(0, 1127), (20, 96)]);
        data.truncate(data.len() - 8);
        data.extend([0; 4]);
        assert_eq!(data.len(), 69);
        assert_eq!(parse(&data), Some(DailySummary { steps: Some(1127), spo2_avg: Some(96), ..Default::default() }));
    }

    #[test]
    fn zero_means_not_measured_for_body_readings_only() {
        let data = file(&[(0, 0), (1, 0), (3, 0), (4, 0), (6, 0), (8, 0), (9, 0), (12, 0), (20, 0)]);
        let expected = DailySummary { steps: Some(0), active_calories: Some(0), standing_hours: Some(0), ..Default::default() };
        assert_eq!(parse(&data), Some(expected));
    }

    #[test]
    fn unflagged_fields_are_absent_even_with_bytes_present() {
        assert_eq!(parse(&file(&[(0, 5)])), Some(DailySummary { steps: Some(5), ..Default::default() }));
    }

    #[test]
    fn other_versions_and_short_files_are_rejected() {
        let mut data = file(&[(0, 5)]);
        assert_eq!(parse(&data[..40]), None);
        data[5] = 4;
        assert_eq!(parse(&data), None);
    }
}
