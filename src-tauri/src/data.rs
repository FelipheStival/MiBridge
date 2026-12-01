//! What the app keeps about a watch on this Mac, and how it is erased.
use std::path::Path;
use std::time::{Duration, SystemTime};
use std::{fs, io};

/// How long a saved daily summary counts as up to date.
// longer than the quick reconnections together, so they fetch what is missing, and shorter
// than the periodic one, so that one brings today's totals up to date
pub const SUMMARY_MAX_AGE: Duration = Duration::from_secs(12 * 60);

/// How much history is kept when the watch is disconnected.
pub const KEEP: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Files from before this Unix time, in seconds, are old: not kept nor downloaded.
pub fn oldest_kept(now: SystemTime) -> u32 {
    let seconds = now.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().saturating_sub(KEEP).as_secs();
    u32::try_from(seconds).unwrap_or(u32::MAX)
}

/// Ids of the activity files that need not be downloaded first: all the saved ones, except
/// the newest daily summary once it gets old, because the watch keeps adding to it.
pub fn saved_files(data_dir: &Path, now: SystemTime) -> Vec<[u8; 7]> {
    let Ok(entries) = fs::read_dir(data_dir.join("atividade")) else { return vec![] };
    let files: Vec<([u8; 7], SystemTime)> = entries
        .flatten()
        .filter_map(|entry| {
            let data = fs::read(entry.path()).ok()?;
            let id = data.get(..7)?.try_into().ok()?;
            Some((id, entry.metadata().ok()?.modified().ok()?))
        })
        .collect();
    // an id is the time (u32 LE), the time zone, the version and the type; 1 is a daily summary
    let summary_time = |id: &[u8; 7]| (id[6] == 1).then(|| u32::from_le_bytes([id[0], id[1], id[2], id[3]]));
    let today = files.iter().filter_map(|(id, _)| summary_time(id)).max();
    files
        .into_iter()
        .filter(|(id, modified)| {
            let old = now.duration_since(*modified).is_ok_and(|age| age > SUMMARY_MAX_AGE);
            !(old && summary_time(id).is_some() && summary_time(id) == today)
        })
        .map(|(id, _)| id)
        .collect()
}

/// Whether any saved file of spot readings has an SpO2 measurement.
pub fn has_spo2(data_dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(data_dir.join("atividade")) else { return false };
    entries.flatten().filter_map(|entry| fs::read(entry.path()).ok()).any(|data| {
        // the type byte of the id: daily activity, spot readings, details
        data.get(6) == Some(&0b0_00110_00) && !crate::protocol::manual::spo2(&data).is_empty()
    })
}

/// Deletes the downloaded activity files and the session logs. Anything else stays.
pub fn erase(data_dir: &Path, log_dir: &Path) -> Result<(), String> {
    ignore_missing(fs::remove_dir_all(data_dir.join("atividade")))?;
    erase_logs(log_dir)
}

/// Deletes the session logs and the activity files from before `before`.
pub fn clean(data_dir: &Path, log_dir: &Path, before: u32) -> Result<(), String> {
    match fs::read_dir(data_dir.join("atividade")) {
        Ok(entries) => {
            for entry in entries {
                let path = entry.map_err(|e| e.to_string())?.path();
                let Ok(data) = fs::read(&path) else { continue };
                // the file starts with its id, and the id with the time
                let time = data.get(..4).and_then(|bytes| bytes.try_into().ok()).map(u32::from_le_bytes);
                if time.is_some_and(|time| time < before) {
                    ignore_missing(fs::remove_file(path))?;
                }
            }
        }
        Err(error) => ignore_missing(Err(error))?,
    }
    erase_logs(log_dir)
}

fn erase_logs(log_dir: &Path) -> Result<(), String> {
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

    #[test]
    fn saved_files_leave_out_a_daily_summary_that_is_getting_old() {
        let root = std::env::temp_dir().join(format!("apagar-relogio-salvos-{}", std::process::id()));
        let dir = root.join("atividade");
        fs::create_dir_all(&dir).unwrap();
        let id = |time: u8, flags: u8| [time, 0x40, 0x0c, 0x6b, 0xf4, 1, flags];
        let (old_summary, summary, sleep) = (id(1, 1), id(2, 1), id(3, 0b0_01000_00));
        for (name, id) in [("a.bin", old_summary), ("b.bin", summary), ("c.bin", sleep)] {
            fs::write(dir.join(name), [&id[..], &[0; 9]].concat()).unwrap();
        }
        fs::write(dir.join("curto.bin"), [1, 2]).unwrap();
        let sorted = |mut ids: Vec<[u8; 7]>| {
            ids.sort();
            ids
        };

        let now = SystemTime::now();
        assert_eq!(sorted(saved_files(&root, now)), [old_summary, summary, sleep]);
        // today's totals keep changing on the watch: after a while they are asked for again
        assert_eq!(sorted(saved_files(&root, now + SUMMARY_MAX_AGE * 2)), [old_summary, sleep]);
        // fresh through the reconnections in seconds, old again at the periodic one
        use crate::protocol::schedule::{BURST, QUICK_LIMIT, SLOW};
        assert!(SUMMARY_MAX_AGE > BURST * QUICK_LIMIT * 2 && SUMMARY_MAX_AGE < SLOW);
        fs::remove_dir_all(&root).unwrap();
        assert!(saved_files(&root, now).is_empty());
    }

    #[test]
    fn knows_whether_a_saved_file_has_spo2() {
        let root = std::env::temp_dir().join(format!("apagar-relogio-spo2-{}", std::process::id()));
        let dir = root.join("atividade");
        fs::create_dir_all(&dir).unwrap();
        // id of a spot readings file, padding, header, one sample (time, type, value), CRC
        let spot = |kind: u8| [&[1, 0, 0, 0, 0xf4, 1, 0b0_00110_00, 0, 0xe0, 1, 0, 0, 0, kind, 97][..], &[0; 4]].concat();
        fs::write(dir.join("batimento.bin"), spot(1)).unwrap();
        assert!(!has_spo2(&root));
        fs::write(dir.join("spo2.bin"), spot(2)).unwrap();
        assert!(has_spo2(&root));
        fs::remove_dir_all(&root).unwrap();
        assert!(!has_spo2(&root));
    }

    #[test]
    fn cleaning_removes_session_logs_and_old_activity_files() {
        let root = std::env::temp_dir().join(format!("apagar-relogio-limpar-{}", std::process::id()));
        let (data, logs) = (root.join("dados"), root.join("logs"));
        fs::create_dir_all(data.join("atividade")).unwrap();
        fs::create_dir_all(&logs).unwrap();
        let file = |time: u32| [&time.to_le_bytes()[..], &[0xf4, 5, 1, 0, 0]].concat();
        let (old, limit, new) = (data.join("atividade/old.bin"), data.join("atividade/limit.bin"), data.join("atividade/new.bin"));
        fs::write(&old, file(999)).unwrap();
        fs::write(&limit, file(1000)).unwrap();
        fs::write(&new, file(5000)).unwrap();
        fs::write(data.join("alarmes.json"), "x").unwrap();
        fs::write(logs.join("sessao-20261130-010101.log"), "x").unwrap();
        fs::write(logs.join("outro.txt"), "x").unwrap();

        assert_eq!(clean(&data, &logs, 1000), Ok(()));
        assert!(!old.exists() && limit.exists() && new.exists());
        assert!(!logs.join("sessao-20261130-010101.log").exists());
        assert!(data.join("alarmes.json").exists() && logs.join("outro.txt").exists());

        fs::remove_dir_all(&root).unwrap();
        assert_eq!(clean(&data, &logs, 1000), Ok(()));
    }

    #[test]
    fn old_files_are_the_ones_from_more_than_a_week_ago() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(10 * 86_400);
        assert_eq!(oldest_kept(now), 3 * 86_400);
        assert_eq!(oldest_kept(SystemTime::UNIX_EPOCH), 0);
    }

    #[test]
    fn removes_activity_files_and_session_logs_only() {
        let root = std::env::temp_dir().join(format!("apagar-relogio-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (data, logs) = (root.join("dados"), root.join("logs"));
        fs::create_dir_all(data.join("atividade")).unwrap();
        fs::create_dir_all(&logs).unwrap();
        let gone = [data.join("atividade/1_0_00_1_v5.bin"), logs.join("sessao-20260101-000000.log")];
        let kept = [data.join("alarmes.json"), logs.join("outro.txt")];
        for file in gone.iter().chain(&kept) {
            fs::write(file, "x").unwrap();
        }

        erase(&data, &logs).unwrap();

        assert!(gone.iter().all(|f| !f.exists()));
        assert!(!data.join("atividade").exists());
        assert!(kept.iter().all(|f| f.exists()));
        // nothing left to remove is not an error
        erase(&data, &logs).unwrap();
        erase(&root.join("nada"), &root.join("nada")).unwrap();
        fs::remove_dir_all(&root).unwrap();
    }
}
