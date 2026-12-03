//! What is known about the files already received (the interface keeps them, in its database),
//! what to ask the watch for again, and how a removed watch's folders and logs are erased.
use std::path::Path;
use std::time::{Duration, SystemTime};
use std::{fs, io};

use serde::Deserialize;

/// How long a saved daily summary counts as up to date.
pub const SUMMARY_MAX_AGE: Duration = Duration::from_secs(10 * 60);

/// How long after waking up a night the watch has not finished is still asked for again. After
/// that it is taken as it is: some nights never get their stages.
pub const NIGHT_PATIENCE: Duration = Duration::from_secs(24 * 60 * 60);

/// How far back files are downloaded. What is already in the database stays.
pub const DOWNLOAD_WINDOW: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Files from before this Unix time, in seconds, are not downloaded: they stay on the watch.
pub fn oldest_downloaded(now: SystemTime) -> u32 {
    let seconds = now.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().saturating_sub(DOWNLOAD_WINDOW).as_secs();
    u32::try_from(seconds).unwrap_or(u32::MAX)
}

/// A file the interface has in its database.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Stored {
    pub file_id: Vec<u8>,
    /// Unix seconds.
    pub received_at: u64,
    /// The content, only for the sleep files: it says whether the watch had finished the night.
    pub night: Option<Vec<u8>>,
}

/// What the interface tells the module: it cannot read the database, nor needs to.
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Known {
    pub files: Vec<Stored>,
    pub has_spo2: bool,
    /// For the menu bar: (time of the newest daily summary, steps).
    pub day: Option<(u32, u32)>,
    /// For the menu bar: (start of the last night, minutes asleep).
    pub night: Option<(u32, u32)>,
}

impl Stored {
    fn id(&self) -> Option<[u8; 7]> {
        self.file_id.as_slice().try_into().ok()
    }

    /// Received long enough ago to be worth asking for again.
    fn old(&self, now: SystemTime) -> bool {
        let received = SystemTime::UNIX_EPOCH + Duration::from_secs(self.received_at);
        now.duration_since(received).is_ok_and(|age| age > SUMMARY_MAX_AGE)
    }

    /// A night the watch had not finished, and may still finish. The id starts with the time
    /// the night ended and ends with the type: 0b0_01000_00 is the sleep.
    fn unfinished_night(&self, now: SystemTime) -> bool {
        let (Some(id), Some(data)) = (self.id(), &self.night) else { return false };
        let ended = SystemTime::UNIX_EPOCH + Duration::from_secs(u64::from(u32::from_le_bytes([id[0], id[1], id[2], id[3]])));
        id[6] == 0b0_01000_00 && crate::protocol::sleep::is_unfinished(data) && now.duration_since(ended).map_or(true, |age| age <= NIGHT_PATIENCE)
    }
}

/// Ids of the activity files that need not be downloaded first: all the known ones, except
/// the newest daily summary once it gets old, because the watch keeps adding to it, and a
/// night the watch had not finished, once it has had a while to do it.
pub fn saved_files(files: &[Stored], now: SystemTime) -> Vec<[u8; 7]> {
    // an id is the time (u32 LE), the time zone, the version and the type; 1 is a daily summary
    let summary_time = |id: &[u8; 7]| (id[6] == 1).then(|| u32::from_le_bytes([id[0], id[1], id[2], id[3]]));
    let today = files.iter().filter_map(|file| summary_time(&file.id()?)).max();
    files
        .iter()
        .filter_map(|file| {
            let id = file.id()?;
            let again = file.old(now) && ((summary_time(&id).is_some() && summary_time(&id) == today) || file.unfinished_night(now));
            (!again).then_some(id)
        })
        .collect()
}

/// Ids of the known nights the watch had not finished (and may still finish): the search for
/// the last night is not after them, but after the one before.
pub fn unfinished_nights(files: &[Stored], now: SystemTime) -> Vec<[u8; 7]> {
    files.iter().filter(|file| file.unfinished_night(now)).filter_map(Stored::id).collect()
}

/// Deletes the activity folders left by earlier versions and the session logs. Anything else stays.
pub fn erase(data_dir: &Path, log_dir: &Path) -> Result<(), String> {
    ignore_missing(fs::remove_dir_all(data_dir.join("atividade")))?;
    if let Ok(entries) = fs::read_dir(data_dir) {
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with("atividade.importado-") {
                ignore_missing(fs::remove_dir_all(entry.path()))?;
            }
        }
    }
    erase_logs(log_dir)
}

pub fn erase_logs(log_dir: &Path) -> Result<(), String> {
    let entries = match fs::read_dir(log_dir) {
        Ok(entries) => entries,
        Err(error) => return ignore_missing(Err(error)),
    };
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("sessao-") && name.ends_with(".log") {
            ignore_missing(fs::remove_file(entry.path()))?;
        }
    }
    Ok(())
}

fn ignore_missing(result: io::Result<()>) -> Result<(), String> {
    match result {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(format!("Não consegui apagar os dados do relógio: {error}")),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(time: u32, flags: u8) -> [u8; 7] {
        let t = time.to_le_bytes();
        [t[0], t[1], t[2], t[3], 0xf4, 1, flags]
    }

    fn at(now: SystemTime) -> u64 {
        now.duration_since(SystemTime::UNIX_EPOCH).unwrap().as_secs()
    }

    fn stored(id: [u8; 7], now: SystemTime) -> Stored {
        Stored { file_id: id.to_vec(), received_at: at(now), night: None }
    }

    #[test]
    fn saved_files_leave_out_a_daily_summary_that_is_getting_old() {
        let now = SystemTime::now();
        let (old_summary, summary, sleep) = (id(1, 1), id(2, 1), id(3, 0b0_01000_00));
        let have = [stored(old_summary, now), stored(summary, now), stored(sleep, now), Stored { file_id: vec![1, 2], received_at: 0, night: None }];

        assert_eq!(saved_files(&have, now), [old_summary, summary, sleep]);
        // today's totals keep changing on the watch: after a while they are asked for again
        assert_eq!(saved_files(&have, now + SUMMARY_MAX_AGE * 2), [old_summary, sleep]);
        assert!(saved_files(&[], now).is_empty());
    }

    /// A night of sleep that ended at `ended` (Unix seconds), version 2. Finished ones have a
    /// summary with stages; the others only the header.
    fn night(ended: u32, finished: bool) -> Vec<u8> {
        let mut data = [&ended.to_le_bytes()[..], &[0xf4, 2, 0b0_01000_00, 0, 0xff, 1], &[0; 8]].concat();
        if finished {
            let mut summary = vec![0x12];
            summary.extend([364u16, 39, 224, 61, 79].iter().flat_map(|v| v.to_be_bytes()));
            summary.extend([0x16, 0]);
            data.extend([0xfb, 0xfa, 0xfc, 0xff, 17]);
            data.extend(1_796_014_740u64.to_le_bytes());
            data.extend([0, 16]);
            data.extend((summary.len() as u16).to_be_bytes());
            data.extend(summary);
        }
        data.extend([0; 4]);
        data
    }

    /// The watch may not have worked the night out when it sent the file: it is asked for again
    /// after a while, for a day, and the last night is then the one before it.
    #[test]
    fn an_unfinished_night_is_asked_for_again_for_a_day() {
        let now = SystemTime::now();
        let ended = at(now) as u32 - 3600;
        let night_of = |data: Vec<u8>| Stored { file_id: data[..7].to_vec(), received_at: at(now), night: Some(data) };
        let have = [night_of(night(ended, false)), night_of(night(ended - 86_400, true))];
        let unfinished: [u8; 7] = have[0].file_id.clone().try_into().unwrap();
        let finished: [u8; 7] = have[1].file_id.clone().try_into().unwrap();

        // just received: not asked for again at once, but the search is not after it
        assert!(saved_files(&have, now).contains(&unfinished));
        assert_eq!(unfinished_nights(&have, now), [unfinished]);
        // a while later: asked for again
        let later = now + SUMMARY_MAX_AGE * 2;
        assert_eq!(saved_files(&have, later), [finished]);
        assert_eq!(unfinished_nights(&have, later), [unfinished]);
        // after a day the watch is taken at its word
        let much_later = now + NIGHT_PATIENCE + Duration::from_secs(7200);
        assert!(saved_files(&have, much_later).contains(&unfinished));
        assert!(unfinished_nights(&have, much_later).is_empty());
    }

    #[test]
    fn cleaning_removes_session_logs_only() {
        let root = std::env::temp_dir().join(format!("apagar-relogio-limpar-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("sessao-20261130-010101.log"), "x").unwrap();
        fs::write(root.join("outro.txt"), "x").unwrap();
        assert_eq!(erase_logs(&root), Ok(()));
        assert!(!root.join("sessao-20261130-010101.log").exists() && root.join("outro.txt").exists());
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(erase_logs(&root), Ok(()));
    }

    #[test]
    fn only_the_last_week_is_downloaded() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(10 * 86_400);
        assert_eq!(oldest_downloaded(now), 3 * 86_400);
        assert_eq!(oldest_downloaded(SystemTime::UNIX_EPOCH), 0);
    }

    #[test]
    fn removes_activity_files_and_session_logs_only() {
        let root = std::env::temp_dir().join(format!("apagar-relogio-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (data, logs) = (root.join("dados"), root.join("logs"));
        fs::create_dir_all(data.join("atividade")).unwrap();
        fs::create_dir_all(data.join("atividade.importado-5")).unwrap();
        fs::create_dir_all(&logs).unwrap();
        let gone = [data.join("atividade/1_0_00_1_v5.bin"), data.join("atividade.importado-5/a.bin"), logs.join("sessao-20260101-000000.log")];
        let kept = [data.join("alarmes.json"), logs.join("outro.txt")];
        for file in gone.iter().chain(&kept) {
            fs::write(file, "x").unwrap();
        }

        erase(&data, &logs).unwrap();

        assert!(gone.iter().all(|f| !f.exists()));
        assert!(!data.join("atividade").exists() && !data.join("atividade.importado-5").exists());
        assert!(kept.iter().all(|f| f.exists()));
        // nothing left to remove is not an error
        erase(&data, &logs).unwrap();
        erase(&root.join("nada"), &root.join("nada")).unwrap();
        fs::remove_dir_all(&root).unwrap();
    }
}
