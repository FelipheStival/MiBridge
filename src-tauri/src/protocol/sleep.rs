//! Sleep details file (version 2). Based on `SleepDetailsParser.java`, but only the
//! summary packets are read: on the Redmi Watch 5 Lite the fields before them do not
//! always follow the layout Gadgetbridge expects.

#[derive(Debug, Clone, PartialEq)]
pub struct Night {
    /// Unix time, in seconds.
    pub start: u32,
    pub end: u32,
    /// Durations in minutes; `total` does not include the time awake.
    pub total: u32,
    pub awake: u32,
    pub light: u32,
    pub rem: u32,
    pub deep: u32,
    /// (stage, minutes) in order from `start`: 0 awake, 1 light, 2 deep, 3 REM.
    pub stages: Vec<(u8, u16)>,
}

/// A night the watch has written down but not worked out yet.
#[derive(Debug, Clone, PartialEq)]
pub struct Pending {
    /// Bed time and wake time, Unix seconds, from the header of the file.
    pub start: u32,
    pub end: u32,
}

/// Whether this is a night file that only has partial summaries and no stages: the watch
/// sends it before it has worked the night out. Other versions are not judged.
pub fn is_unfinished(file: &[u8]) -> bool {
    file.get(5) == Some(&2) && file.len() >= 12 && parse(file).is_empty()
}

/// When the night was, for a file that `is_unfinished`, taken from the file header (bed time
/// and wake time, after the id, the padding, the validity byte and the awake flag).
pub fn pending(file: &[u8]) -> Option<Pending> {
    if !is_unfinished(file) || file.len() < 22 {
        return None;
    }
    let time = |at: usize| u32::from_le_bytes([file[at], file[at + 1], file[at + 2], file[at + 3]]);
    let (start, end) = (time(10), time(14));
    // from half an hour to a day: anything else is not a night
    (end > start && (30 * 60..=24 * 3600).contains(&(end - start))).then_some(Pending { start, end })
}

/// The nights in a file, each one once.
pub fn parse(file: &[u8]) -> Vec<Night> {
    // magic, header length, time (u64 LE), parity, kind, data length (u16 BE), data
    const MAGIC: [u8; 4] = [0xfb, 0xfa, 0xfc, 0xff];
    const HEADER: usize = 17;
    const SUMMARY: u8 = 16;
    const STAGES: u8 = 17;
    let mut nights: Vec<Night> = Vec::new();
    let mut timelines: Vec<(u32, Vec<(u8, u16)>)> = Vec::new();
    if file.get(5) != Some(&2) || file.len() < 12 {
        return nights;
    }
    let body = &file[..file.len() - 4];
    for packet in (0..body.len()).map(|i| &body[i..]).filter(|p| p.starts_with(&MAGIC)) {
        if packet.len() < HEADER || (packet[14] != SUMMARY && packet[14] != STAGES) {
            continue;
        }
        let length = usize::from(u16::from_be_bytes([packet[15], packet[16]]));
        let Some(data) = packet.get(HEADER..HEADER + length) else { continue };
        let mut time = [0; 8];
        time.copy_from_slice(&packet[5..13]);
        let Ok(start) = u32::try_from(u64::from_le_bytes(time)) else { continue };
        if packet[14] == STAGES {
            // u16 BE each: stage in the top 4 bits, minutes in the rest
            let list: Vec<(u8, u16)> = data
                .chunks_exact(2)
                .map(|b| u16::from_be_bytes([b[0], b[1]]))
                .map(|value| ((value >> 12) as u8, value & 0x0fff))
                .collect();
            timelines.push((start, list));
            continue;
        }
        if data.len() < 11 {
            continue;
        }
        let minutes = |index: usize| u32::from(u16::from_be_bytes([data[1 + 2 * index], data[2 + 2 * index]]));
        let (total, awake, light, rem, deep) = (minutes(0), minutes(1), minutes(2), minutes(3), minutes(4));
        // without stages it is only a provisional note
        if light + rem + deep == 0 {
            continue;
        }
        let end = start.saturating_add((total + awake) * 60);
        let night = Night { start, end, total, awake, light, rem, deep, stages: vec![] };
        match nights.iter_mut().find(|n| n.start == start) {
            Some(known) if known.total < total => *known = night,
            Some(_) => {}
            None => nights.push(night),
        }
    }
    for night in &mut nights {
        let minutes = |list: &[(u8, u16)]| list.iter().map(|&(_, m)| u32::from(m)).sum::<u32>();
        night.stages = timelines
            .iter()
            .filter(|(start, _)| *start == night.start)
            .max_by_key(|(_, list)| minutes(list))
            .map(|(_, list)| list.clone())
            .unwrap_or_default();
    }
    nights
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: u32 = 1_796_014_740;

    fn packet(kind: u8, time: u64, data: &[u8]) -> Vec<u8> {
        let mut out = vec![0xfb, 0xfa, 0xfc, 0xff, 17];
        out.extend(time.to_le_bytes());
        out.extend([0, kind]);
        out.extend((data.len() as u16).to_be_bytes());
        out.extend_from_slice(data);
        out
    }
    /// total, awake, light, REM, deep
    fn summary(values: [u16; 5]) -> Vec<u8> {
        let mut data = vec![0x12];
        data.extend(values.iter().flat_map(|v| v.to_be_bytes()));
        data.extend([0x16, 0]);
        packet(16, START.into(), &data)
    }
    fn file(version: u8, packets: &[Vec<u8>]) -> Vec<u8> {
        let mut data = vec![0x00, 0x40, 0x0c, 0x6b, 0xf4, version, 0x20, 0, 0xff, 1, 2, 3];
        data.extend(packets.concat());
        data.extend([0; 4]);
        data
    }

    #[test]
    fn summary_packet_gives_the_night() {
        // other packet kinds and unknown bytes before it are skipped
        let data = file(2, &[packet(1, 5, &[9; 20]), summary([364, 39, 224, 61, 79])]);
        let night = Night { start: START, end: START + 403 * 60, total: 364, awake: 39, light: 224, rem: 61, deep: 79, stages: vec![] };
        assert_eq!(parse(&data), [night]);
    }

    /// The watch writes partial summaries while the night goes on.
    #[test]
    fn partial_summaries_are_replaced_by_the_longest_one() {
        let data = file(2, &[summary([36, 0, 0, 0, 0]), summary([341, 23, 209, 44, 88]), summary([537, 24, 274, 102, 161])]);
        let nights = parse(&data);
        assert_eq!(nights.len(), 1);
        assert_eq!(nights[0].total, 537);
    }

    fn stages(start: u32, list: &[(u8, u16)]) -> Vec<u8> {
        let data: Vec<u8> = list.iter().flat_map(|&(stage, minutes)| (u16::from(stage) << 12 | minutes).to_be_bytes()).collect();
        packet(17, start.into(), &data)
    }

    #[test]
    fn stage_packets_describe_the_night_over_time() {
        let partial = [(1, 30), (2, 10)];
        let whole = [(1, 200), (2, 79), (0, 39), (3, 61), (1, 24)];
        // another night's packet is ignored, and the longest list of this one wins
        let data = file(2, &[stages(START, &whole), summary([364, 39, 224, 61, 79]), stages(START, &partial), stages(START + 1, &[(2, 999)])]);
        assert_eq!(parse(&data)[0].stages, whole);
    }

    /// Like `file`, with the bed and wake time in the header.
    fn night_file(version: u8, bed: u32, wake: u32, packets: &[Vec<u8>]) -> Vec<u8> {
        let mut data = vec![0x00, 0x40, 0x0c, 0x6b, 0xf4, version, 0x20, 0, 0xff, 1];
        data.extend(bed.to_le_bytes());
        data.extend(wake.to_le_bytes());
        data.extend(packets.concat());
        data.extend([0; 4]);
        data
    }

    #[test]
    fn a_night_with_only_partial_summaries_is_unfinished_and_tells_when_it_was() {
        let partial = night_file(2, START, START + 299 * 60, &[summary([75, 0, 0, 0, 0])]);
        assert!(parse(&partial).is_empty());
        assert!(is_unfinished(&partial));
        assert_eq!(pending(&partial), Some(Pending { start: START, end: START + 299 * 60 }));
    }

    #[test]
    fn a_finished_night_other_versions_and_odd_headers_are_not_pending() {
        let done = night_file(2, START, START + 400 * 60, &[summary([364, 39, 224, 61, 79])]);
        assert!(!is_unfinished(&done));
        assert_eq!(pending(&done), None);
        // other versions are not judged
        assert!(!is_unfinished(&night_file(5, START, START + 300 * 60, &[summary([75, 0, 0, 0, 0])])));
        // wake before bed, a few minutes, or more than a day: not a night
        for (bed, wake) in [(START, START - 60), (START, START + 600), (START, START + 25 * 3600)] {
            assert_eq!(pending(&night_file(2, bed, wake, &[summary([75, 0, 0, 0, 0])])), None);
        }
        assert!(!is_unfinished(&[]));
    }

    #[test]
    fn files_without_stages_other_versions_and_cut_packets_give_nothing() {
        assert_eq!(parse(&file(2, &[summary([36, 0, 0, 0, 0])])), []);
        assert_eq!(parse(&file(5, &[summary([364, 39, 224, 61, 79])])), []);
        let whole = file(2, &[summary([364, 39, 224, 61, 79])]);
        assert_eq!(parse(&whole[..whole.len() - 12]), []);
        assert_eq!(parse(&[]), []);
    }
}
