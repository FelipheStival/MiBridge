//! Sending a watch face (`.bin`) to the watch. Ported from Gadgetbridge
//! (`XiaomiWatchfaceService` and `XiaomiDataUploadService`) and checked against the official
//! app's `FaceInstallBleImpl`. It does no I/O: commands and time go in, `Step`s come out.
//!
//! The steps: ask to install (4/4, id and size) → the watch accepts (status 0) → ask for the
//! upload (22/0, type 16, MD5 and size) → the watch answers with the chunk size → the file goes
//! on the data channel in numbered parts → the watch says it installed it (4/5).
use std::time::{Duration, Instant};

use md5::{Digest, Md5};

use super::activity::crc32;
use super::pb;

pub const TYPE_WATCHFACE: u32 = 4;
pub const WATCHFACE_LIST: u32 = 0;
pub const WATCHFACE_SET: u32 = 1;
pub const WATCHFACE_DELETE: u32 = 2;
pub const WATCHFACE_INSTALL: u32 = 4;
pub const WATCHFACE_INSTALLED: u32 = 5;
pub const TYPE_UPLOAD: u32 = 22;
pub const UPLOAD_START: u32 = 0;
/// `DataUploadRequest.type` of a watch face.
pub const UPLOAD_KIND_WATCHFACE: u32 = 16;

/// Chunk size when the watch does not say one (Mi Band 8 does not).
const DEFAULT_CHUNK: usize = 2048;
/// Each part has a 4-byte header: the number of parts and its own number.
const PART_HEADER: usize = 4;
/// Parts sent per call: the link is not flooded, and the progress moves.
const BURST: usize = 16;
/// How long the watch may take to answer a request.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);
/// How long to wait for "installed" after the last part.
const INSTALL_TIMEOUT: Duration = Duration::from_secs(60);
/// A face is a few hundred KB; this only stops a wrong file.
const MAX_SIZE: usize = 8 * 1024 * 1024;
const MAGIC: [u8; 4] = [0x5a, 0xa5, 0x34, 0x12];
const ID_AT: usize = 0x28;
const ID_LEN: usize = 12;
const NAME_AT: usize = 0x68;
const NAME_LEN: usize = 64;
/// Smallest thing that can be a face: the header up to the first table.
const MIN_SIZE: usize = 0x250;

/// What the file says about itself.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub id: String,
    pub name: String,
}

/// Reads the id and the name from a face file, and refuses what is not one.
pub fn inspect(bytes: &[u8]) -> Result<Face, String> {
    if bytes.len() < MIN_SIZE || bytes[..4] != MAGIC {
        return Err("Este arquivo não é um mostrador do relógio (falta a assinatura 5A A5 34 12).".into());
    }
    if bytes.len() > MAX_SIZE {
        return Err("O arquivo é grande demais para ser um mostrador.".into());
    }
    let text = |at: usize, len: usize| -> String {
        let field = &bytes[at..at + len];
        let end = field.iter().position(|&b| b == 0).unwrap_or(len);
        String::from_utf8_lossy(&field[..end]).into_owned()
    };
    let id = text(ID_AT, ID_LEN);
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("O identificador do mostrador no arquivo é inválido.".into());
    }
    Ok(Face { id, name: text(NAME_AT, NAME_LEN) })
}

#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// The watch said it installed it (or already had it).
    Installed,
    /// Every part was sent, but the watch never said it installed it.
    Unconfirmed,
    Failed(String),
}

#[derive(Debug)]
pub enum Step {
    Command(Box<pb::Command>),
    /// A part for the data channel.
    Data(Vec<u8>),
    /// 0 to 100.
    Progress(u8),
    Log(String),
    /// Always last.
    Finished(Outcome),
}

#[derive(Debug, PartialEq)]
enum State {
    /// 4/4 sent: waiting for the watch to accept.
    Accepting,
    /// 22/0 sent: waiting for the chunk size.
    Negotiating,
    Sending,
    /// Everything sent: waiting for 4/5.
    Confirming,
    Done,
}

pub struct Upload {
    face: Face,
    bytes: Vec<u8>,
    state: State,
    deadline: Instant,
    /// The whole payload, cut in parts, once the watch gave the chunk size.
    parts: Vec<Vec<u8>>,
    sent: usize,
}

impl Upload {
    pub fn new(bytes: Vec<u8>) -> Result<Self, String> {
        let face = inspect(&bytes)?;
        Ok(Upload { face, bytes, state: State::Accepting, deadline: Instant::now(), parts: Vec::new(), sent: 0 })
    }

    pub fn face(&self) -> &Face {
        &self.face
    }

    pub fn is_done(&self) -> bool {
        self.state == State::Done
    }

    /// The first request.
    pub fn start(&mut self, now: Instant) -> Vec<Step> {
        self.deadline = now + ANSWER_TIMEOUT;
        let install = pb::WatchfaceInstallStart { id: Some(self.face.id.clone()), size: Some(self.bytes.len() as u32) };
        let command = pb::Command {
            r#type: TYPE_WATCHFACE,
            subtype: Some(WATCHFACE_INSTALL),
            watchface: Some(pb::Watchface { watchface_install_start: Some(install), ..Default::default() }),
            ..Default::default()
        };
        vec![Step::Log(format!("Enviando o mostrador «{}» ({}), {} bytes.", self.face.name, self.face.id, self.bytes.len())), Step::Command(Box::new(command))]
    }

    /// The command to make the face the active one, once it is installed.
    pub fn activate_command(&self) -> pb::Command {
        pb::Command {
            r#type: TYPE_WATCHFACE,
            subtype: Some(WATCHFACE_SET),
            watchface: Some(pb::Watchface { watchface_id: Some(self.face.id.clone()), ..Default::default() }),
            ..Default::default()
        }
    }

    /// Whether the command (an answer from the watch) belongs to the upload.
    pub fn wants(command: &pb::Command) -> bool {
        matches!(
            (command.r#type, command.subtype),
            (TYPE_WATCHFACE, Some(WATCHFACE_INSTALL | WATCHFACE_INSTALLED)) | (TYPE_UPLOAD, Some(UPLOAD_START))
        )
    }

    pub fn on_command(&mut self, command: &pb::Command, now: Instant) -> Vec<Step> {
        match (command.r#type, command.subtype, &self.state) {
            (TYPE_WATCHFACE, Some(WATCHFACE_INSTALL), State::Accepting) => self.on_accept(command, now),
            (TYPE_UPLOAD, Some(UPLOAD_START), State::Negotiating) => self.on_upload_answer(command, now),
            (TYPE_WATCHFACE, Some(WATCHFACE_INSTALLED), State::Sending | State::Confirming) => self.on_installed(command),
            _ => vec![Step::Log(format!("Resposta inesperada durante o envio do mostrador (tipo {}, subtipo {:?}).", command.r#type, command.subtype))],
        }
    }

    fn on_accept(&mut self, command: &pb::Command, now: Instant) -> Vec<Step> {
        let status = command.watchface.as_ref().and_then(|w| w.install_status).unwrap_or(0);
        if status == 2 {
            // "already installed": nothing to upload
            return self.finish(Outcome::Installed);
        }
        if status != 0 {
            return self.finish(Outcome::Failed(format!("O relógio recusou receber o mostrador (status {status}).")));
        }
        self.state = State::Negotiating;
        self.deadline = now + ANSWER_TIMEOUT;
        let request = pb::DataUploadRequest {
            r#type: Some(UPLOAD_KIND_WATCHFACE),
            md5sum: Some(Md5::digest(&self.bytes).to_vec()),
            size: Some(self.bytes.len() as u32),
        };
        let command = pb::Command {
            r#type: TYPE_UPLOAD,
            subtype: Some(UPLOAD_START),
            data_upload: Some(pb::DataUpload { data_upload_request: Some(request), ..Default::default() }),
            ..Default::default()
        };
        vec![Step::Log("O relógio aceitou; pedindo o envio dos dados.".into()), Step::Command(Box::new(command))]
    }

    fn on_upload_answer(&mut self, command: &pb::Command, now: Instant) -> Vec<Step> {
        let ack = command.data_upload.as_ref().and_then(|d| d.data_upload_ack.clone()).unwrap_or_default();
        let (errno, resume) = (ack.errno.unwrap_or(0), ack.resume_position.unwrap_or(0));
        if errno != 0 || resume != 0 {
            return self.finish(Outcome::Failed(format!("O relógio não aceitou o envio (erro {errno}, retomada em {resume}).")));
        }
        let chunk = ack.chunk_size.map_or(DEFAULT_CHUNK, |c| c as usize);
        if chunk <= PART_HEADER {
            return self.finish(Outcome::Failed(format!("O relógio pediu blocos de {chunk} bytes, pequenos demais.")));
        }
        let payload = self.payload();
        let size = chunk - PART_HEADER;
        let total = payload.len().div_ceil(size);
        if total > usize::from(u16::MAX) {
            return self.finish(Outcome::Failed("O mostrador precisaria de partes demais.".into()));
        }
        self.parts = payload
            .chunks(size)
            .enumerate()
            .map(|(i, part)| {
                let mut out = (total as u16).to_le_bytes().to_vec();
                out.extend((i as u16 + 1).to_le_bytes());
                out.extend(part);
                out
            })
            .collect();
        self.state = State::Sending;
        self.deadline = now + ANSWER_TIMEOUT;
        let mut steps = vec![Step::Log(format!("Blocos de {chunk} bytes: {total} parte(s)."))];
        steps.extend(self.poll(now));
        steps
    }

    /// What goes on the data channel: type, MD5, size, the file and the CRC-32 of all that.
    fn payload(&self) -> Vec<u8> {
        let mut data = vec![0, UPLOAD_KIND_WATCHFACE as u8];
        data.extend(Md5::digest(&self.bytes));
        data.extend((self.bytes.len() as u32).to_le_bytes());
        data.extend(&self.bytes);
        let crc = crc32(&data);
        data.extend(crc.to_le_bytes());
        data
    }

    fn on_installed(&mut self, command: &pb::Command) -> Vec<Step> {
        let done = command.watchface.as_ref().and_then(|w| w.watchface_install_finish.clone()).unwrap_or_default();
        if done.id.as_deref() != Some(self.face.id.as_str()) {
            return vec![Step::Log(format!("O relógio confirmou outro mostrador ({:?}); ignorado.", done.id))];
        }
        // the official app takes 2 and 3 as success
        match done.unknown2 {
            Some(2 | 3) => self.finish(Outcome::Installed),
            other => self.finish(Outcome::Failed(format!("O relógio não instalou o mostrador (código {other:?})."))),
        }
    }

    /// Sends the next parts, and checks the deadlines. Called after each answer and on every tick.
    pub fn poll(&mut self, now: Instant) -> Vec<Step> {
        match self.state {
            State::Sending => {
                let end = (self.sent + BURST).min(self.parts.len());
                let mut steps: Vec<Step> = self.parts[self.sent..end].iter().cloned().map(Step::Data).collect();
                self.sent = end;
                steps.push(Step::Progress((self.sent * 100 / self.parts.len().max(1)) as u8));
                if self.sent == self.parts.len() {
                    self.state = State::Confirming;
                    self.deadline = now + INSTALL_TIMEOUT;
                    steps.push(Step::Log("Todas as partes foram enviadas; esperando o relógio instalar.".into()));
                }
                steps
            }
            State::Done => Vec::new(),
            _ if now >= self.deadline => {
                let outcome = if self.state == State::Confirming {
                    Outcome::Unconfirmed
                } else {
                    Outcome::Failed("O relógio não respondeu a tempo.".into())
                };
                self.finish(outcome)
            }
            _ => Vec::new(),
        }
    }

    fn finish(&mut self, outcome: Outcome) -> Vec<Step> {
        self.state = State::Done;
        vec![Step::Finished(outcome)]
    }

    /// The link dropped.
    pub fn abort(&mut self, reason: &str) -> Vec<Step> {
        if self.is_done() {
            return Vec::new();
        }
        self.finish(Outcome::Failed(reason.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A face-shaped file: signature, id, name and filler up to `len`.
    fn face(len: usize) -> Vec<u8> {
        let mut bytes = vec![7u8; len];
        bytes[..4].copy_from_slice(&MAGIC);
        bytes[ID_AT..ID_AT + ID_LEN].copy_from_slice(b"123456789012");
        bytes[NAME_AT..NAME_AT + NAME_LEN].fill(0);
        bytes[NAME_AT..NAME_AT + 4].copy_from_slice(b"Test");
        bytes
    }
    fn commands(steps: &[Step]) -> Vec<&pb::Command> {
        steps.iter().filter_map(|s| match s { Step::Command(c) => Some(&**c), _ => None }).collect()
    }
    fn parts(steps: &[Step]) -> Vec<&Vec<u8>> {
        steps.iter().filter_map(|s| match s { Step::Data(d) => Some(d), _ => None }).collect()
    }
    fn outcome(steps: &[Step]) -> Option<&Outcome> {
        steps.iter().find_map(|s| match s { Step::Finished(o) => Some(o), _ => None })
    }
    fn accept(status: u32) -> pb::Command {
        pb::Command {
            r#type: 4,
            subtype: Some(4),
            watchface: Some(pb::Watchface { install_status: Some(status), ..Default::default() }),
            ..Default::default()
        }
    }
    fn upload_ack(errno: u32, resume: u32, chunk: Option<u32>) -> pb::Command {
        pb::Command {
            r#type: 22,
            subtype: Some(0),
            data_upload: Some(pb::DataUpload {
                data_upload_ack: Some(pb::DataUploadAck { md5sum: None, errno: Some(errno), resume_position: Some(resume), chunk_size: chunk }),
                ..Default::default()
            }),
            ..Default::default()
        }
    }
    fn installed(id: &str, code: u32) -> pb::Command {
        pb::Command {
            r#type: 4,
            subtype: Some(5),
            watchface: Some(pb::Watchface {
                watchface_install_finish: Some(pb::WatchfaceInstallFinish { id: Some(id.into()), unknown2: Some(code), ..Default::default() }),
                ..Default::default()
            }),
            ..Default::default()
        }
    }
    /// Walks a whole upload against a watch that always agrees, and gives back the parts.
    fn run(bytes: Vec<u8>, chunk: Option<u32>) -> (Upload, Vec<Vec<u8>>) {
        let now = Instant::now();
        let mut up = Upload::new(bytes).unwrap();
        up.start(now);
        up.on_command(&accept(0), now);
        let mut steps = up.on_command(&upload_ack(0, 0, chunk), now);
        let mut all: Vec<Vec<u8>> = parts(&steps).into_iter().cloned().collect();
        while !matches!(up.state, State::Confirming) {
            steps = up.poll(now);
            all.extend(parts(&steps).into_iter().cloned());
        }
        (up, all)
    }

    #[test]
    fn inspect_reads_id_and_name_and_refuses_other_files() {
        assert_eq!(inspect(&face(0x300)).unwrap(), Face { id: "123456789012".into(), name: "Test".into() });
        assert!(inspect(&[0u8; 0x300]).unwrap_err().contains("assinatura"));
        assert!(inspect(&MAGIC).unwrap_err().contains("assinatura"));
        let mut bad_id = face(0x300);
        bad_id[ID_AT] = b'x';
        assert!(inspect(&bad_id).unwrap_err().contains("identificador"));
        assert!(inspect(&face(MAX_SIZE + 1)).unwrap_err().contains("grande"));
    }

    #[test]
    fn the_first_request_is_4_4_with_id_and_size() {
        let mut up = Upload::new(face(1000)).unwrap();
        let steps = up.start(Instant::now());
        let command = commands(&steps)[0];
        assert_eq!((command.r#type, command.subtype), (4, Some(4)));
        let start = command.watchface.as_ref().unwrap().watchface_install_start.as_ref().unwrap();
        assert_eq!((start.id.as_deref(), start.size), (Some("123456789012"), Some(1000)));
    }

    #[test]
    fn the_upload_request_carries_type_md5_and_size() {
        let bytes = face(1000);
        let now = Instant::now();
        let mut up = Upload::new(bytes.clone()).unwrap();
        up.start(now);
        let steps = up.on_command(&accept(0), now);
        let command = commands(&steps)[0];
        assert_eq!((command.r#type, command.subtype), (22, Some(0)));
        let request = command.data_upload.as_ref().unwrap().data_upload_request.as_ref().unwrap();
        assert_eq!((request.r#type, request.size), (Some(16), Some(1000)));
        assert_eq!(request.md5sum.as_deref(), Some(&Md5::digest(&bytes)[..]));
    }

    #[test]
    fn the_parts_rebuild_the_payload_with_md5_size_and_crc() {
        let bytes = face(5000);
        let (_, sent) = run(bytes.clone(), Some(1024));
        // payload = 0, 16, md5, size, file, crc32; each part has 1020 bytes of it
        let total = (2 + 16 + 4 + 5000 + 4usize).div_ceil(1020);
        assert_eq!(sent.len(), total);
        let mut payload = Vec::new();
        for (i, part) in sent.iter().enumerate() {
            assert_eq!(u16::from_le_bytes([part[0], part[1]]) as usize, total);
            assert_eq!(u16::from_le_bytes([part[2], part[3]]) as usize, i + 1);
            assert!(part.len() <= 1024);
            payload.extend(&part[4..]);
        }
        assert_eq!(payload[..2], [0, 16]);
        assert_eq!(payload[2..18], Md5::digest(&bytes)[..]);
        assert_eq!(u32::from_le_bytes(payload[18..22].try_into().unwrap()), 5000);
        assert_eq!(payload[22..22 + 5000], bytes[..]);
        let body = payload.len() - 4;
        assert_eq!(u32::from_le_bytes(payload[body..].try_into().unwrap()), crc32(&payload[..body]));
    }

    #[test]
    fn without_a_chunk_size_it_uses_2048() {
        let (_, sent) = run(face(5000), None);
        assert!(sent.iter().all(|p| p.len() <= 2048));
        assert_eq!(sent[0].len(), 2048);
    }

    #[test]
    fn parts_go_in_bursts_and_progress_rises_to_100() {
        let now = Instant::now();
        let mut up = Upload::new(face(100_000)).unwrap();
        up.start(now);
        up.on_command(&accept(0), now);
        let first = up.on_command(&upload_ack(0, 0, Some(1024)), now);
        assert_eq!(parts(&first).len(), BURST);
        let mut progress = vec![];
        let mut last = first;
        loop {
            progress.extend(last.iter().filter_map(|s| match s { Step::Progress(p) => Some(*p), _ => None }));
            if up.state == State::Confirming {
                break;
            }
            last = up.poll(now);
        }
        assert!(progress.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(progress.last(), Some(&100));
    }

    #[test]
    fn the_watch_confirming_the_same_id_finishes_with_success() {
        let (mut up, _) = run(face(3000), Some(1024));
        let steps = up.on_command(&installed("123456789012", 3), Instant::now());
        assert_eq!(outcome(&steps), Some(&Outcome::Installed));
        assert!(up.is_done());
    }

    #[test]
    fn a_confirmation_for_another_face_is_ignored() {
        let (mut up, _) = run(face(3000), Some(1024));
        let steps = up.on_command(&installed("999", 3), Instant::now());
        assert_eq!(outcome(&steps), None);
        assert!(!up.is_done());
    }

    #[test]
    fn a_failure_code_from_the_watch_fails() {
        let (mut up, _) = run(face(3000), Some(1024));
        let steps = up.on_command(&installed("123456789012", 1), Instant::now());
        assert!(matches!(outcome(&steps), Some(Outcome::Failed(m)) if m.contains("não instalou")));
    }

    #[test]
    fn the_watch_refusing_fails_early() {
        let now = Instant::now();
        let mut up = Upload::new(face(1000)).unwrap();
        up.start(now);
        let steps = up.on_command(&accept(5), now);
        assert!(matches!(outcome(&steps), Some(Outcome::Failed(m)) if m.contains("recusou")));

        let mut up = Upload::new(face(1000)).unwrap();
        up.start(now);
        up.on_command(&accept(0), now);
        let steps = up.on_command(&upload_ack(1, 0, None), now);
        assert!(matches!(outcome(&steps), Some(Outcome::Failed(m)) if m.contains("erro 1")));
        assert!(parts(&steps).is_empty());
    }

    #[test]
    fn an_already_installed_face_needs_no_upload() {
        let now = Instant::now();
        let mut up = Upload::new(face(1000)).unwrap();
        up.start(now);
        let steps = up.on_command(&accept(2), now);
        assert_eq!(outcome(&steps), Some(&Outcome::Installed));
        assert!(commands(&steps).is_empty());
    }

    #[test]
    fn silence_fails_before_the_upload_and_is_unconfirmed_after_it() {
        let now = Instant::now();
        let mut up = Upload::new(face(1000)).unwrap();
        up.start(now);
        assert!(up.poll(now + Duration::from_secs(29)).is_empty());
        let steps = up.poll(now + Duration::from_secs(31));
        assert!(matches!(outcome(&steps), Some(Outcome::Failed(m)) if m.contains("a tempo")));

        let (mut up, _) = run(face(3000), Some(1024));
        let steps = up.poll(Instant::now() + Duration::from_secs(61));
        assert_eq!(outcome(&steps), Some(&Outcome::Unconfirmed));
    }

    #[test]
    fn a_dropped_link_fails_an_unfinished_upload_only() {
        let mut up = Upload::new(face(1000)).unwrap();
        up.start(Instant::now());
        assert!(matches!(outcome(&up.abort("caiu")), Some(Outcome::Failed(m)) if m == "caiu"));
        assert!(up.abort("caiu").is_empty());
    }

    #[test]
    fn only_the_upload_commands_belong_to_it() {
        assert!(Upload::wants(&accept(0)));
        assert!(Upload::wants(&upload_ack(0, 0, None)));
        assert!(Upload::wants(&installed("1", 3)));
        assert!(!Upload::wants(&pb::Command { r#type: 8, subtype: Some(1), ..Default::default() }));
        assert!(!Upload::wants(&pb::Command { r#type: 4, subtype: Some(0), ..Default::default() }));
    }
}
