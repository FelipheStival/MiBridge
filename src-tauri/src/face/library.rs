//! Os mostradores que versões anteriores guardavam em pastas (uma por mostrador, com o `.bin`, a
//! miniatura em PNG e o nome). Hoje ficam no banco: daqui só se lê, para trazê-los, e se arquiva a
//! pasta. Só mexe na pasta que recebe.

use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine;
use serde::{Deserialize, Serialize};

const BIN: &str = "face.bin";
const PREVIEW: &str = "preview.png";
const META: &str = "meta.json";

#[derive(Deserialize)]
struct Meta {
    name: String,
    /// Segundos desde 1970 da primeira vez que foi salvo.
    created_at: u64,
}

/// Um mostrador guardado, como a interface o recebe.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Saved {
    pub id: String,
    pub name: String,
    pub created_at: u64,
    /// A miniatura como `data:image/png;base64,…`.
    pub preview: String,
}

/// O id vira nome de pasta: só 12 dígitos, nunca um caminho.
fn folder(dir: &Path, id: &str) -> Result<PathBuf, String> {
    if id.len() != 12 || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Identificador de mostrador inválido.".into());
    }
    Ok(dir.join(id))
}

fn io(e: std::io::Error) -> String {
    format!("Não consegui acessar os mostradores salvos: {e}")
}

fn read_meta(path: &Path) -> Option<Meta> {
    serde_json::from_slice(&fs::read(path.join(META)).ok()?).ok()
}

/// Todos os guardados, o mais novo primeiro. Pastas estranhas ou incompletas são ignoradas.
pub fn list(dir: &Path) -> Vec<Saved> {
    let Ok(entries) = fs::read_dir(dir) else { return vec![] };
    let mut out: Vec<Saved> = entries
        .flatten()
        .filter_map(|entry| {
            let id = entry.file_name().to_string_lossy().into_owned();
            let path = folder(dir, &id).ok()?;
            let meta = read_meta(&path)?;
            let png = fs::read(path.join(PREVIEW)).ok()?;
            fs::metadata(path.join(BIN)).ok()?;
            let preview = format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png));
            Some(Saved { id, name: meta.name, created_at: meta.created_at, preview })
        })
        .collect();
    out.sort_by(|a, b| b.created_at.cmp(&a.created_at).then(a.id.cmp(&b.id)));
    out
}

/// O `.bin` de um mostrador guardado, para enviar ao relógio.
pub fn read_bin(dir: &Path, id: &str) -> Result<Vec<u8>, String> {
    fs::read(folder(dir, id)?.join(BIN)).map_err(|_| "Esse mostrador não está mais salvo.".to_string())
}

pub fn read_preview(dir: &Path, id: &str) -> Result<Vec<u8>, String> {
    fs::read(folder(dir, id)?.join(PREVIEW)).map_err(io)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const PNG: [u8; 8] = [0x89, b'P', b'N', b'G', 13, 10, 26, 10];

    /// Um mostrador como as versões anteriores o guardavam.
    pub(crate) fn write(dir: &Path, id: &str, name: &str, bin: &[u8], created_at: u64) {
        let path = dir.join(id);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join(BIN), bin).unwrap();
        fs::write(path.join(PREVIEW), PNG).unwrap();
        fs::write(path.join(META), format!(r#"{{"name":"{name}","created_at":{created_at}}}"#)).unwrap();
    }

    fn temp(tag: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("mibridge-lib-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    #[test]
    fn lista_e_le_o_que_estava_nas_pastas() {
        let root = temp("a");
        let dir = root.join("mostradores");
        write(&dir, "990000000001", "Primeiro", b"BIN1", 100);
        write(&dir, "990000000002", "Segundo", b"BIN2", 200);
        assert_eq!(list(&dir).iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Segundo", "Primeiro"]);
        assert_eq!(read_bin(&dir, "990000000001").unwrap(), b"BIN1");
        assert_eq!(read_preview(&dir, "990000000001").unwrap(), PNG);
        assert!(read_bin(&dir, "../etc").is_err());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn pasta_incompleta_ou_estranha_nao_aparece() {
        let root = temp("c");
        fs::create_dir_all(root.join("990000000009")).unwrap();
        fs::create_dir_all(root.join("lixo")).unwrap();
        fs::write(root.join("solto.txt"), "x").unwrap();
        assert!(list(&root).is_empty());
        fs::remove_dir_all(&root).unwrap();
    }
}
