//! What the app keeps about a watch on this Mac, and how it is erased.
use std::path::Path;
use std::{fs, io};

/// Deletes the downloaded activity files and the session logs. Anything else stays.
pub fn erase(data_dir: &Path, log_dir: &Path) -> Result<(), String> {
    ignore_missing(fs::remove_dir_all(data_dir.join("atividade")))?;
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
