//! Os dados que estão em pastas, interpretados e entregues à interface, que os grava no banco.

use std::path::Path;
use std::time::SystemTime;
use std::{fs, io};

use serde::Serialize;

use crate::face::library;
use crate::protocol::activity::{safe_to_acknowledge, FileId};
use crate::protocol::{daily, manual, sleep, workout};

#[derive(Serialize, Debug, PartialEq)]
pub struct Night {
    pub start: u32,
    pub end: u32,
    pub total: u32,
    pub awake: u32,
    pub light: u32,
    pub rem: u32,
    pub deep: u32,
    pub stages: Vec<(u8, u16)>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Data {
    Day {
        steps: Option<u32>,
        active_calories: Option<u32>,
        calories: Option<u32>,
        standing_hours: Option<u32>,
        heart_resting: Option<u32>,
        heart_min: Option<u32>,
        heart_max: Option<u32>,
        heart_avg: Option<u32>,
        stress_avg: Option<u32>,
        spo2_avg: Option<u32>,
    },
    /// `pending`: uma noite que o relógio ainda não calculou.
    Sleep { nights: Vec<Night>, pending: Option<Span> },
    Spo2 { readings: Vec<(u32, u32)> },
    Workout { start: u32, end: u32, sport: u8, heart: Vec<u8> },
    WorkoutSummary {
        start: u32,
        end: u32,
        sport: u8,
        sport_code: u16,
        active_seconds: u32,
        calories: u16,
        calories_total: u16,
        heart_avg: u8,
        heart_max: u8,
        heart_min: u8,
    },
    /// Tipo ou versão que o app ainda não lê: o original é guardado mesmo assim.
    Unknown,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ActivityFile {
    pub file_id: Vec<u8>,
    pub recorded_at: u32,
    pub received_at: u64,
    pub content: Vec<u8>,
    /// `false`: o relógio ainda não terminou este arquivo.
    pub ready: bool,
    pub data: Data,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Face {
    pub id: String,
    pub name: String,
    pub created_at: u64,
    pub bin: Vec<u8>,
    pub preview: Vec<u8>,
}

fn read_data(id: FileId, content: &[u8]) -> Data {
    let found = match (id.kind(), id.subtype(), id.detail()) {
        (1, _, 0) => workout::parse_details(content).map(|workout::Workout { start, end, sport, heart }| Data::Workout { start, end, sport, heart }),
        (1, _, 1) => workout::parse_summary(content).map(|s| Data::WorkoutSummary {
            start: s.start,
            end: s.end,
            sport: s.sport,
            sport_code: s.sport_code,
            active_seconds: s.active_seconds,
            calories: s.calories,
            calories_total: s.calories_total,
            heart_avg: s.heart_avg,
            heart_max: s.heart_max,
            heart_min: s.heart_min,
        }),
        (0, 0, 1) => daily::parse(content).map(|d| Data::Day {
            steps: d.steps,
            active_calories: d.active_calories,
            calories: d.calories,
            standing_hours: d.standing_hours,
            heart_resting: d.heart_resting,
            heart_min: d.heart_min,
            heart_max: d.heart_max,
            heart_avg: d.heart_avg,
            stress_avg: d.stress_avg,
            spo2_avg: d.spo2_avg,
        }),
        (0, 6, 0) => Some(Data::Spo2 { readings: manual::spo2(content) }),
        (0, 8, 0) => {
            let nights: Vec<Night> = sleep::parse(content)
                .into_iter()
                .map(|sleep::Night { start, end, total, awake, light, rem, deep, stages }| Night { start, end, total, awake, light, rem, deep, stages })
                .collect();
            let pending = nights.is_empty().then(|| sleep::pending(content)).flatten().map(|p| Span { start: p.start, end: p.end });
            Some(Data::Sleep { nights, pending })
        }
        _ => None,
    };
    found.unwrap_or(Data::Unknown)
}

/// Arquivos entregues à interface que ainda podem ser confirmados ao relógio.
#[derive(Default)]
pub struct Awaiting(Vec<FileId>);

impl Awaiting {
    /// Um arquivo que o relógio ainda não terminou não entra: confirmá-lo o apagaria pela metade.
    pub fn expect(&mut self, file: &ActivityFile) {
        let Ok(id) = file.file_id.as_slice().try_into().map(FileId) else { return };
        if file.ready && !self.0.contains(&id) {
            self.0.push(id);
        }
    }

    /// O arquivo, se podia mesmo ser confirmado. Só uma vez.
    pub fn take(&mut self, file_id: &[u8]) -> Option<FileId> {
        let at = self.0.iter().position(|id| id.0 == file_id)?;
        Some(self.0.remove(at))
    }
}

/// Renomeia a pasta depois que o conteúdo foi para o banco: nada é apagado.
pub fn archive(dir: &Path) -> Result<(), String> {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let name = dir.file_name().and_then(|n| n.to_str()).ok_or("Pasta inválida.")?;
    match fs::rename(dir, dir.with_file_name(format!("{name}.importado-{now}"))) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(format!("Não consegui arquivar os dados antigos: {error}")),
        _ => Ok(()),
    }
}

/// `None` quando é curto demais para ter um id.
pub fn describe(content: Vec<u8>, received_at: u64) -> Option<ActivityFile> {
    let id = FileId(content.get(..7)?.try_into().ok()?);
    let data = read_data(id, &content);
    let ready = safe_to_acknowledge(&id, &content);
    Some(ActivityFile { file_id: id.0.to_vec(), recorded_at: id.timestamp(), received_at, ready, data, content })
}

fn failed(error: io::Error) -> String {
    format!("Não consegui ler os dados guardados: {error}")
}

fn entries(dir: &Path) -> Result<Vec<fs::DirEntry>, String> {
    match fs::read_dir(dir) {
        Ok(entries) => entries.collect::<io::Result<_>>().map_err(failed),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(vec![]),
        Err(error) => Err(failed(error)),
    }
}

/// Todos os arquivos de `atividade/`. Pasta inexistente é lista vazia; qualquer outra falha é erro,
/// para ninguém tomar uma leitura que falhou por "não há nada".
pub fn activity_files(data_dir: &Path) -> Result<Vec<ActivityFile>, String> {
    let mut files = Vec::new();
    for entry in entries(&data_dir.join("atividade"))? {
        let content = fs::read(entry.path()).map_err(failed)?;
        let modified = entry.metadata().and_then(|m| m.modified()).map_err(failed)?;
        let received_at = modified.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default().as_secs();
        files.extend(describe(content, received_at));
    }
    files.sort_by(|a, b| a.file_id.cmp(&b.file_id));
    Ok(files)
}

/// Os mostradores guardados em `mostradores/`.
pub fn saved_faces(faces_dir: &Path) -> Result<Vec<Face>, String> {
    // confere antes que a pasta se deixa ler: `list` responde vazio quando não consegue
    entries(faces_dir)?;
    library::list(faces_dir)
        .into_iter()
        .map(|saved| {
            let bin = library::read_bin(faces_dir, &saved.id)?;
            let preview = library::read_preview(faces_dir, &saved.id)?;
            Ok(Face { id: saved.id, name: saved.name, created_at: saved.created_at, bin, preview })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    const TIME: u32 = 1_796_156_022;

    fn file(version: u8, kind: u8, body: &[u8]) -> Vec<u8> {
        [&TIME.to_le_bytes()[..], &[0xf4, version, kind], body, &[0; 4]].concat()
    }

    fn temp(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mibridge-export-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn describes_a_spot_measurement_file() {
        // preenchimento, cabeçalho e uma amostra (hora, tipo SpO2, valor)
        let content = file(1, 0b0_00110_00, &[0, 0xe0, 5, 0, 0, 0, 2, 97]);
        let described = describe(content.clone(), 99).unwrap();
        assert_eq!(described.file_id, content[..7]);
        assert_eq!((described.recorded_at, described.received_at, described.ready), (TIME, 99, true));
        assert_eq!(described.data, Data::Spo2 { readings: vec![(5, 97)] });
        assert_eq!(described.content, content);
    }

    #[test]
    fn keeps_what_it_cannot_read_and_refuses_what_has_no_id() {
        assert_eq!(describe(file(9, 0b0_00001_00, &[0; 4]), 0).unwrap().data, Data::Unknown);
        // uma versão de resumo do dia que o app não lê
        assert_eq!(describe(file(4, 1, &[0; 60]), 0).unwrap().data, Data::Unknown);
        assert_eq!(describe(vec![1, 2, 3], 0), None);
    }

    #[test]
    fn reads_the_folder_and_tells_a_missing_one_from_a_broken_one() {
        let root = temp("a");
        assert_eq!(activity_files(&root), Ok(vec![]));
        fs::create_dir_all(root.join("atividade")).unwrap();
        fs::write(root.join("atividade/a.bin"), file(9, 0b0_00001_00, &[0; 4])).unwrap();
        assert_eq!(activity_files(&root).unwrap().len(), 1);
        // um arquivo no lugar da pasta: não dá para ler
        fs::remove_dir_all(root.join("atividade")).unwrap();
        fs::write(root.join("atividade"), "x").unwrap();
        assert!(activity_files(&root).is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    /// A trava do lado do Rust: a interface não consegue mandar apagar o que não deve.
    #[test]
    fn only_a_delivered_and_finished_file_can_be_confirmed_once() {
        let ready = describe(file(9, 0b0_00001_00, &[0; 4]), 0).unwrap();
        // uma noite que o relógio ainda não calculou
        let unfinished = describe(file(2, 0b0_01000_00, &[0, 0xff, 1, 0, 0, 0, 0, 0, 0, 0, 0]), 0).unwrap();
        assert!(!unfinished.ready);
        let mut awaiting = Awaiting::default();
        assert_eq!(awaiting.take(&ready.file_id), None);
        awaiting.expect(&ready);
        awaiting.expect(&ready);
        awaiting.expect(&unfinished);
        assert_eq!(awaiting.take(&unfinished.file_id), None);
        assert_eq!(awaiting.take(&ready.file_id).map(|id| id.0.to_vec()), Some(ready.file_id.clone()));
        assert_eq!(awaiting.take(&ready.file_id), None);
        assert_eq!(awaiting.take(&[1, 2]), None);
    }

    #[test]
    fn archiving_renames_the_folder_and_deletes_nothing() {
        let root = temp("archive");
        let dir = root.join("atividade");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.bin"), "x").unwrap();
        archive(&dir).unwrap();
        assert!(!dir.exists());
        let kept = fs::read_dir(&root).unwrap().next().unwrap().unwrap().path();
        assert!(kept.file_name().unwrap().to_string_lossy().starts_with("atividade.importado-"));
        assert!(kept.join("a.bin").exists());
        archive(&dir).unwrap(); // sem pasta não é erro
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn reads_the_saved_faces_with_their_bytes() {
        let dir = temp("b");
        assert_eq!(saved_faces(&dir), Ok(vec![]));
        let png = library::tests::PNG;
        library::tests::write(&dir, "990000000001", "Meu", b"BIN", 100);
        let expected = Face { id: "990000000001".into(), name: "Meu".into(), created_at: 100, bin: b"BIN".to_vec(), preview: png.to_vec() };
        assert_eq!(saved_faces(&dir), Ok(vec![expected]));
        fs::remove_dir_all(&dir).unwrap();
    }
}
