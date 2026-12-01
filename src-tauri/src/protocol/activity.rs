//! Download of the activity files stored on the watch. Ported from
//! `XiaomiActivityFileFetcher.java` and `XiaomiActivityFileId.java`.
//! Unlike Gadgetbridge's default, nothing is ever acknowledged to the watch, so the
//! files stay there for the official app.
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use super::collect::{Requested, Wanted};
use super::manual;

/// The watch has been seen taking 50 s between the first file and the rest.
pub const FILE_TIMEOUT: Duration = Duration::from_secs(75);
/// How many times a file is requested before it is given up.
pub const MAX_ATTEMPTS: u32 = 3;
const ID_LEN: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FileId(pub [u8; ID_LEN]);

impl FileId {
    /// Unix time, in seconds.
    pub fn timestamp(&self) -> u32 {
        u32::from_le_bytes([self.0[0], self.0[1], self.0[2], self.0[3]])
    }
    /// 0 = daily activity, 1 = workout.
    pub fn kind(&self) -> u8 {
        self.0[6] >> 7
    }
    pub fn subtype(&self) -> u8 {
        (self.0[6] & 0x7f) >> 2
    }
    /// 0 = details, 1 = summary, 2 = GPS track.
    pub fn detail(&self) -> u8 {
        self.0[6] & 3
    }
    pub fn version(&self) -> u8 {
        self.0[5]
    }
    pub fn file_name(&self) -> String {
        format!("{}_{}_{:02x}_{}_v{}.bin", self.timestamp(), self.kind(), self.subtype(), self.detail(), self.version())
    }
}

#[derive(Debug, PartialEq)]
pub enum Step {
    /// Ask the watch for this file.
    Request(FileId),
    /// A complete file with a correct checksum, including id and CRC.
    File(FileId, Vec<u8>),
    Problem(String),
    /// Nothing left to download.
    Done { received: usize, failed: usize },
}

#[derive(Default)]
pub struct Fetcher {
    queue: VecDeque<FileId>,
    current: Option<FileId>,
    buffer: Vec<u8>,
    next_part: u16,
    deadline: Option<Instant>,
    /// Files this Mac already has, asked for after the missing ones.
    saved: Vec<[u8; ID_LEN]>,
    /// The newest night the watch listed.
    newest_night: Option<[u8; ID_LEN]>,
    /// No SpO2 measurement on this Mac yet.
    need_spo2: bool,
    /// Set while searching: the data that may still be asked for.
    search: Option<Wanted>,
    /// Files from before this time are left on the watch.
    oldest: u32,
    /// Requests made for the current file.
    attempts: u32,
    received: usize,
    failed: usize,
}

/// CRC-32 (IEEE), as appended to every file.
pub fn crc32(data: &[u8]) -> u32 {
    !data.iter().fold(!0u32, |mut crc, &byte| {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 != 0 { (crc >> 1) ^ 0xedb8_8320 } else { crc >> 1 };
        }
        crc
    })
}

impl Fetcher {
    /// Requests the next queued file, or reports the end.
    fn advance(&mut self, now: Instant) -> Vec<Step> {
        self.current = self.queue.pop_front();
        self.attempts = 1;
        self.deadline = self.current.map(|_| now + FILE_TIMEOUT);
        match self.current {
            Some(id) => vec![Step::Request(id)],
            None => vec![Step::Done { received: self.received, failed: self.failed }],
        }
    }

    /// The current attempt failed: asks for the same file again, or gives up on it.
    fn abandon(&mut self, problem: String, now: Instant) -> Vec<Step> {
        self.buffer.clear();
        self.next_part = 0;
        let mut steps = vec![Step::Problem(problem)];
        if let Some(id) = self.current.filter(|_| self.attempts < MAX_ATTEMPTS) {
            self.attempts += 1;
            self.deadline = Some(now + FILE_TIMEOUT);
            steps.push(Step::Request(id));
        } else if self.current.take().is_some() {
            self.failed += 1;
            steps.extend(self.advance(now));
        }
        steps
    }

    /// Sets how far back the download goes. Call before the lists arrive.
    pub fn set_oldest(&mut self, oldest: u32) {
        self.oldest = oldest;
    }

    pub fn set_need_spo2(&mut self, need: bool) {
        self.need_spo2 = need;
    }

    /// Orders the download for a search of `wanted`. Call before the lists arrive.
    pub fn search(&mut self, wanted: Wanted) {
        self.search = Some(wanted);
    }

    /// The last night and an SpO2 measurement that the watch has and this Mac does not.
    /// Meaningful once the lists have arrived.
    pub fn missing(&self) -> Wanted {
        let night = self.newest_night.is_some_and(|id| !self.saved.contains(&id));
        // only the content tells whether a file of spot readings has SpO2
        let spot = self.current.iter().chain(&self.queue).any(|id| Self::is_spot(id) && !self.saved.contains(&id.0));
        Wanted { night, spo2: self.need_spo2 && spot }
    }

    /// What a request for this file is trying to get.
    pub fn purpose(&self, id: FileId) -> Requested {
        if self.newest_night == Some(id.0) {
            Requested::Night
        } else if self.need_spo2 && Self::is_spot(&id) {
            Requested::Spot
        } else {
            Requested::Other
        }
    }

    fn is_spot(id: &FileId) -> bool {
        (id.kind(), id.subtype(), id.detail()) == (0, 6, 0)
    }

    /// Tells which files need not come first. Call before the lists arrive.
    pub fn set_saved(&mut self, saved: Vec<[u8; ID_LEN]>) {
        self.saved = saved;
    }

    /// Part of a file has arrived and the rest is on its way.
    pub fn receiving(&self) -> bool {
        self.next_part != 0
    }

    /// Queues the ids of a list answer (7 bytes each).
    pub fn add_ids(&mut self, ids: &[u8]) {
        for chunk in ids.chunks_exact(ID_LEN) {
            let mut id = FileId([0; ID_LEN]);
            id.0.copy_from_slice(chunk);
            // no timestamp and no version marks an invalid entry
            let invalid = id.timestamp() == 0 && id.version() == 0;
            if !invalid && id.timestamp() >= self.oldest && self.current != Some(id) && !self.queue.contains(&id) {
                self.queue.push_back(id);
            }
        }
        // missing files before saved ones. In each part: the newest daily summary, the last
        // night, the last spot readings, the older ones of both, the other summaries and
        // the rest; newest first in each
        let newest = |subtype: u8, detail: u8| {
            let same = |id: &&FileId| (id.kind(), id.subtype(), id.detail()) == (0, subtype, detail);
            self.queue.iter().filter(same).map(FileId::timestamp).max()
        };
        let (today, night, spot) = (newest(0, 1), newest(8, 0), newest(6, 0));
        if let Some(id) = self.queue.iter().filter(|id| (id.kind(), id.subtype(), id.detail()) == (0, 8, 0)).max_by_key(|id| id.timestamp()) {
            if self.newest_night.is_none_or(|known| FileId(known).timestamp() < id.timestamp()) {
                self.newest_night = Some(id.0);
            }
        }
        let saved = &self.saved;
        let search = self.search;
        let spo2 = search.is_some_and(|wanted| wanted.spo2) && self.need_spo2;
        self.queue.make_contiguous().sort_by_key(|id| {
            let time = Some(id.timestamp());
            let group = match (id.kind(), id.subtype(), id.detail()) {
                (0, 0, 1) if time == today => 0,
                (0, 8, 0) if time == night && search.is_none_or(|wanted| wanted.night) => 1,
                (0, 6, 0) if time == spot || spo2 => 2,
                (0, 6 | 8, 0) => 3,
                (0, 0, 1) => 4,
                _ => 5,
            };
            (saved.contains(&id.0), group, std::cmp::Reverse(id.timestamp()))
        });
    }
    /// Starts downloading what is queued.
    pub fn start(&mut self, now: Instant) -> Vec<Step> {
        if self.current.is_some() || self.queue.is_empty() {
            return vec![];
        }
        (self.received, self.failed) = (0, 0);
        self.advance(now)
    }
    /// One block from the activity channel: total u16, number u16 (from 1), data.
    pub fn chunk(&mut self, chunk: &[u8], now: Instant) -> Vec<Step> {
        let [t0, t1, n0, n1, data @ ..] = chunk else {
            return vec![Step::Problem("Bloco de atividade curto demais.".into())];
        };
        let (total, number) = (u16::from_le_bytes([*t0, *t1]), u16::from_le_bytes([*n0, *n1]));
        if number == 1 {
            self.buffer.clear();
        } else if number != self.next_part {
            // the rest of a file that already failed is ignored
            if self.next_part == 0 {
                return vec![];
            }
            return self.abandon(format!("Bloco {number} fora de ordem."), now);
        }
        self.next_part = number.saturating_add(1);
        self.buffer.extend_from_slice(data);
        if number < total {
            if self.current.is_some() {
                self.deadline = Some(now + FILE_TIMEOUT);
            }
            return vec![];
        }
        let file = std::mem::take(&mut self.buffer);
        self.next_part = 0;
        // 7 id bytes, 1 padding byte, data, CRC
        let valid = file.len() >= 12 && crc32(&file[..file.len() - 4]).to_le_bytes() == file[file.len() - 4..];
        if !valid {
            return self.abandon("Arquivo com soma de verificação inválida.".into(), now);
        }
        let mut id = FileId([0; ID_LEN]);
        id.0.copy_from_slice(&file[..ID_LEN]);
        self.saved.push(id.0);
        if (id.kind(), id.subtype(), id.detail()) == (0, 6, 0) && !manual::spo2(&file).is_empty() {
            self.need_spo2 = false;
        }
        let mut steps = vec![Step::File(id, file)];
        if self.current == Some(id) {
            self.received += 1;
            self.current = None;
            steps.extend(self.advance(now));
        } else {
            let queued = self.queue.len();
            self.queue.retain(|other| *other != id);
            self.received += queued - self.queue.len();
        }
        steps
    }
    pub fn tick(&mut self, now: Instant) -> Vec<Step> {
        if self.deadline.is_some_and(|d| now >= d) {
            return self.abandon("O relógio não enviou o arquivo a tempo.".into(), now);
        }
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2026-11-30, UTC-3, version 5, activity / daily / summary.
    const SUMMARY: [u8; 7] = [0x00, 0x40, 0x0c, 0x6b, 0xf4, 5, 0b0_00000_01];
    /// Workout, subtype 8, details, version 2.
    const WORKOUT: [u8; 7] = [0x10, 0x40, 0x0c, 0x6b, 0xf4, 2, 0b1_01000_00];

    fn file(id: [u8; 7], body: &[u8]) -> Vec<u8> {
        let mut data = id.to_vec();
        data.push(0);
        data.extend_from_slice(body);
        data.extend(crc32(&data).to_le_bytes());
        data
    }
    fn parts(data: &[u8], size: usize) -> Vec<Vec<u8>> {
        let all: Vec<_> = data.chunks(size).collect();
        all.iter()
            .enumerate()
            .map(|(i, part)| [&(all.len() as u16).to_le_bytes(), &(i as u16 + 1).to_le_bytes(), *part].concat())
            .collect()
    }
    fn started(ids: &[[u8; 7]], now: Instant) -> Fetcher {
        let mut fetcher = Fetcher::default();
        fetcher.add_ids(&ids.concat());
        fetcher.start(now);
        fetcher
    }

    /// The watch answers the first request at once and may then stay silent for minutes:
    /// today's summary takes that slot, sleep and spot readings come right after.
    #[test]
    fn today_then_last_sleep_and_last_spot_reading_are_requested_first() {
        let id = |time: u8, flags: u8| [time, 0x40, 0x0c, 0x6b, 0xf4, 1, flags];
        let (summary, details) = (id(9, 0b0_00000_01), id(9, 0b0_00000_00));
        let (sleep, manual) = (id(2, 0b0_01000_00), id(5, 0b0_00110_00));
        let (older_sleep, older_manual) = (id(1, 0b0_01000_00), id(4, 0b0_00110_00));
        let mut fetcher = Fetcher::default();
        fetcher.add_ids(&[summary, details, older_manual, sleep, older_sleep, manual].concat());
        let order: Vec<_> = fetcher.queue.iter().map(|f| f.0).collect();
        assert_eq!(order, [summary, sleep, manual, older_manual, older_sleep, details]);
    }

    #[test]
    fn tells_which_wanted_data_is_still_on_the_watch() {
        let now = Instant::now();
        let id = |time: u8, flags: u8| [time, 0x40, 0x0c, 0x6b, 0xf4, 1, flags];
        let (night, old_night, spot) = (id(8, 0b0_01000_00), id(2, 0b0_01000_00), id(7, 0b0_00110_00));
        let listed = |saved: &[[u8; 7]], need_spo2: bool, ids: &[[u8; 7]]| {
            let mut fetcher = Fetcher::default();
            fetcher.set_saved(saved.to_vec());
            fetcher.set_need_spo2(need_spo2);
            fetcher.add_ids(&ids.concat());
            fetcher
        };
        let missing = |fetcher: &Fetcher| (fetcher.missing().night, fetcher.missing().spo2);
        let all = [night, old_night, spot];
        assert_eq!(missing(&listed(&[night], false, &all)), (false, false));
        assert_eq!(missing(&listed(&[old_night], false, &all)), (true, false));
        assert_eq!(missing(&listed(&[night], true, &all)), (false, true));
        // no file left that could have it: nothing to wait for
        assert_eq!(missing(&listed(&[night, spot], true, &all)), (false, false));

        // the last night arrives, then a file with a sample: time, type 2 (SpO2), value
        let mut fetcher = listed(&[], true, &all);
        fetcher.start(now);
        fetcher.chunk(&parts(&file(night, &[1]), 100)[0], now);
        assert_eq!(missing(&fetcher), (false, true));
        fetcher.chunk(&parts(&file(spot, &[0xe0, 1, 0, 0, 0, 2, 97]), 100)[0], now);
        assert_eq!(missing(&fetcher), (false, false));
    }

    /// While searching, what is wanted comes before older nights, and a night that was
    /// given up no longer takes the single answer of the connection.
    #[test]
    fn the_search_asks_first_for_what_it_still_wants() {
        let id = |time: u8, flags: u8| [time, 0x40, 0x0c, 0x6b, 0xf4, 1, flags];
        let (summary, night, spot) = (id(9, 1), id(5, 0b0_01000_00), id(6, 0b0_00110_00));
        let (older_night, older_spot) = (id(4, 0b0_01000_00), id(3, 0b0_00110_00));
        let order = |wanted: Wanted| {
            let mut fetcher = Fetcher::default();
            fetcher.set_need_spo2(true);
            fetcher.search(wanted);
            fetcher.add_ids(&[older_spot, older_night, spot, night, summary].concat());
            fetcher.queue.iter().map(|f| f.0).collect::<Vec<_>>()
        };
        assert_eq!(order(Wanted { night: true, spo2: true }), [summary, night, spot, older_spot, older_night]);
        assert_eq!(order(Wanted { night: false, spo2: true }), [summary, spot, older_spot, night, older_night]);
    }

    /// Old files stay on the watch: downloading them again would undo the cleaning.
    #[test]
    fn files_older_than_the_limit_are_not_downloaded() {
        let id = |time: u8| [time, 0x40, 0x0c, 0x6b, 0xf4, 1, 1];
        let mut fetcher = Fetcher::default();
        fetcher.set_oldest(FileId(id(5)).timestamp());
        fetcher.add_ids(&[id(4), id(5), id(6)].concat());
        let order: Vec<_> = fetcher.queue.iter().map(|f| f.0).collect();
        assert_eq!(order, [id(6), id(5)]);
    }

    /// The watch may deliver a single file per connection: each one has to bring something new.
    #[test]
    fn files_already_saved_are_requested_last() {
        let id = |time: u8, flags: u8| [time, 0x40, 0x0c, 0x6b, 0xf4, 1, flags];
        let summary = id(9, 0b0_00000_01);
        let (sleep, manual) = (id(2, 0b0_01000_00), id(3, 0b0_00110_00));
        let mut fetcher = Fetcher::default();
        fetcher.set_saved(vec![summary, sleep]);
        fetcher.add_ids(&[summary, sleep, manual].concat());
        let order: Vec<_> = fetcher.queue.iter().map(|f| f.0).collect();
        assert_eq!(order, [manual, summary, sleep]);
    }

    #[test]
    fn crc32_check_value() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn file_id_fields() {
        let id = FileId(WORKOUT);
        assert_eq!((id.timestamp(), id.kind(), id.subtype(), id.detail(), id.version()), (0x6b0c4010, 1, 8, 0, 2));
        assert_eq!(id.file_name(), "1795964944_1_08_0_v2.bin");
    }

    #[test]
    fn files_are_requested_one_at_a_time_and_reassembled() {
        let now = Instant::now();
        let mut fetcher = Fetcher::default();
        // a repeated id and an all-zero one are ignored
        fetcher.add_ids(&[WORKOUT, SUMMARY, WORKOUT, [0; 7]].concat());
        assert_eq!(fetcher.start(now), [Step::Request(FileId(SUMMARY))]);
        assert_eq!(fetcher.start(now), []);

        let data = file(SUMMARY, &[1, 2, 3, 4, 5, 6, 7]);
        let blocks = parts(&data, 6);
        for block in &blocks[..blocks.len() - 1] {
            assert_eq!(fetcher.chunk(block, now), []);
        }
        assert_eq!(
            fetcher.chunk(blocks.last().unwrap(), now),
            [Step::File(FileId(SUMMARY), data), Step::Request(FileId(WORKOUT))]
        );
        let data = file(WORKOUT, &[9]);
        assert_eq!(
            fetcher.chunk(&parts(&data, 100)[0], now),
            [Step::File(FileId(WORKOUT), data), Step::Done { received: 2, failed: 0 }]
        );
    }

    /// The watch may stop answering after a few files: today's totals come first.
    /// The watch also pushes queued files on its own, sometimes after a long pause.
    #[test]
    fn pushed_files_count_and_a_slow_watch_is_awaited() {
        let now = Instant::now();
        let mut fetcher = started(&[SUMMARY, WORKOUT], now);
        assert_eq!(fetcher.tick(now + Duration::from_secs(55)), []);
        fetcher.chunk(&parts(&file(WORKOUT, &[9]), 100)[0], now);
        let steps = fetcher.chunk(&parts(&file(SUMMARY, &[1]), 100)[0], now);
        assert_eq!(steps.last(), Some(&Step::Done { received: 2, failed: 0 }));
    }

    #[test]
    fn newest_summary_then_sleep_then_older_summaries() {
        let now = Instant::now();
        let id = |day: u8, flags: u8| [0, day, 0, 0x6b, 0xf4, 5, flags];
        let (old_summary, new_summary) = (id(1, 1), id(2, 1));
        let (new_details, newest_sleep, old_details) = (id(2, 0), id(3, 0b0_01000_00), id(1, 0));
        let mut fetcher = Fetcher::default();
        fetcher.add_ids(&[old_details, old_summary, newest_sleep, new_details, new_summary].concat());
        let mut steps = fetcher.start(now);
        let (mut order, mut time) = (vec![], now);
        while let Some(Step::Request(next)) = steps.last() {
            if order.last() != Some(&next.0) {
                order.push(next.0);
            }
            time += FILE_TIMEOUT;
            steps = fetcher.tick(time);
        }
        assert_eq!(order, [new_summary, newest_sleep, old_summary, new_details, old_details]);
    }

    /// Sleep and spot readings come first in the queue: dropping a file on the first
    /// failure would lose exactly them while the watch is silent.
    #[test]
    fn a_silent_file_is_requested_again_before_being_given_up() {
        let now = Instant::now();
        let mut fetcher = started(&[SUMMARY, WORKOUT], now);
        let mut time = now;
        for _ in 1..MAX_ATTEMPTS {
            time += FILE_TIMEOUT;
            let steps = fetcher.tick(time);
            assert!(matches!(&steps[..], [Step::Problem(_), Step::Request(id)] if *id == FileId(SUMMARY)));
        }
        let steps = fetcher.tick(time + FILE_TIMEOUT);
        assert!(matches!(&steps[..], [Step::Problem(_), Step::Request(id)] if *id == FileId(WORKOUT)));
        // the next file starts with all its attempts
        let steps = fetcher.tick(time + FILE_TIMEOUT * 2);
        assert!(matches!(&steps[..], [Step::Problem(_), Step::Request(id)] if *id == FileId(WORKOUT)));
    }

    #[test]
    fn a_retried_file_is_received() {
        let now = Instant::now();
        let mut fetcher = started(&[SUMMARY], now);
        fetcher.tick(now + FILE_TIMEOUT);
        let data = file(SUMMARY, &[1]);
        assert_eq!(
            fetcher.chunk(&parts(&data, 100)[0], now + FILE_TIMEOUT),
            [Step::File(FileId(SUMMARY), data), Step::Done { received: 1, failed: 0 }]
        );
    }

    #[test]
    fn bad_checksum_and_missing_blocks_ask_again() {
        let now = Instant::now();
        let mut fetcher = started(&[SUMMARY, WORKOUT], now);
        let mut data = file(SUMMARY, &[1]);
        data[8] ^= 1;
        let steps = fetcher.chunk(&parts(&data, 100)[0], now);
        assert!(matches!(&steps[..], [Step::Problem(_), Step::Request(id)] if *id == FileId(SUMMARY)));

        let blocks = parts(&file(SUMMARY, &[0; 20]), 10);
        // block 3 arrives without block 2
        fetcher.chunk(&blocks[0], now);
        let steps = fetcher.chunk(&blocks[2], now);
        assert!(matches!(&steps[..], [Step::Problem(_), Step::Request(id)] if *id == FileId(SUMMARY)));
        // leftover blocks of the failed attempt do not fail the next one
        assert_eq!(fetcher.chunk(&blocks[1], now), []);
    }

    #[test]
    fn silence_times_out_and_each_block_renews_the_limit() {
        let now = Instant::now();
        let mut fetcher = started(&[SUMMARY], now);
        let blocks = parts(&file(SUMMARY, &[0; 20]), 10);
        let later = now + Duration::from_secs(4);
        fetcher.chunk(&blocks[0], later);
        assert_eq!(fetcher.tick(now + FILE_TIMEOUT), []);
        let mut time = later;
        let mut steps = vec![];
        for _ in 0..MAX_ATTEMPTS {
            time += FILE_TIMEOUT;
            steps = fetcher.tick(time);
        }
        assert!(matches!(&steps[..], [Step::Problem(_), Step::Done { received: 0, failed: 1 }]));
        assert_eq!(fetcher.tick(time + FILE_TIMEOUT * 3), []);
    }

    #[test]
    fn unrequested_complete_file_is_kept() {
        let now = Instant::now();
        let mut fetcher = Fetcher::default();
        let data = file(SUMMARY, &[1]);
        assert_eq!(fetcher.chunk(&parts(&data, 100)[0], now), [Step::File(FileId(SUMMARY), data)]);
    }
}
