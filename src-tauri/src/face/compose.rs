//! Montagem de um mostrador `.bin` do zero a partir de imagens e de uma lista de elementos.
//!
//! Layout (igual ao dos mostradores do Mi Fitness conferidos): cabeçalho com a tabela de 10
//! tipos de recurso em 0xb0; em 0x100, a tabela dos elementos (`[índice, 0, offset, 16]`);
//! tabelas de descritores `[ref, 0, offset, tamanho]` dos tipos 2 (imagens), 3 (fontes) e 7 (dados
//! do relógio); os registros dos elementos (`[ref, x, y]`, na ordem de desenho, do fundo para
//! cima); miniatura 244×298; e os recursos.
//! O significado dos descritores de tipo 7 vem da comparação de sete mostradores reais; só os
//! campos abaixo foram identificados, o resto fica como nos originais.

use super::ezip::{self, Rgba};
use base64::Engine;
use serde::Deserialize;

pub const SCREEN_W: usize = 410;
pub const SCREEN_H: usize = 502;
pub const PREVIEW_W: usize = 244;
pub const PREVIEW_H: usize = 298;
const MAX_SIZE: usize = 8 * 1024 * 1024;
const ELEMENTS_AT: usize = 0x100;

#[derive(Deserialize, Clone, Debug)]
pub struct ImageIn {
    pub w: usize,
    pub h: usize,
    /// Pixels RGBA, 4 bytes cada, em base64.
    pub rgba: String,
    /// Codifica em RGB565 com alfa (fotos), em vez de paleta de 255 cores.
    #[serde(default)]
    pub truecolor: bool,
}

impl ImageIn {
    fn decode(&self) -> Result<Rgba, String> {
        let px = base64::engine::general_purpose::STANDARD
            .decode(&self.rgba)
            .map_err(|_| "Imagem em formato inválido.".to_string())?;
        Rgba::new(self.w, self.h, px)
    }
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Imagem fixa: `index` aponta para `images`.
    Image,
    Hour,
    Minute,
    Month,
    Day,
    Weekday,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Item {
    pub kind: Kind,
    pub x: u16,
    pub y: u16,
    /// Imagem (para `Image`) ou fonte (para os demais) usada.
    #[serde(default)]
    pub index: usize,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Spec {
    /// 12 dígitos; precisa ser novo no relógio, senão ele responde "já instalado".
    pub id: String,
    pub name: String,
    pub background: ImageIn,
    pub preview: ImageIn,
    #[serde(default)]
    pub images: Vec<ImageIn>,
    /// Cada fonte: 10 dígitos (0 a 9) ou 7 dias da semana, todos do mesmo tamanho.
    #[serde(default)]
    pub fonts: Vec<Vec<ImageIn>>,
    pub items: Vec<Item>,
}

fn descriptor(kind: Kind, font: usize) -> Vec<u8> {
    let (head, long): ([u8; 4], bool) = match kind {
        Kind::Hour => ([0x08, 0x11, 0x02, 0x15], true),
        Kind::Minute => ([0x10, 0x11, 0x02, 0x15], true),
        Kind::Month => ([0x10, 0x12, 0x02, 0x11], true),
        Kind::Day => ([0x18, 0x12, 0x02, 0x11], true),
        Kind::Weekday => ([0x20, 0x12, 0x00, 0x20], false),
        Kind::Image => unreachable!(),
    };
    let mut d = vec![0u8; if long { 20 } else { 16 }];
    d[..4].copy_from_slice(&head);
    if long {
        d[6] = 0xe8;
        d[7] = 0x03;
    }
    d[8] = font as u8;
    d[11] = 0x03;
    d
}

fn put32(out: &mut [u8], at: usize, v: u32) {
    out[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn entry(ref_: u32, offset: usize, size: usize) -> [u8; 16] {
    let mut e = [0u8; 16];
    e[0..4].copy_from_slice(&ref_.to_le_bytes());
    e[8..12].copy_from_slice(&(offset as u32).to_le_bytes());
    e[12..16].copy_from_slice(&(size as u32).to_le_bytes());
    e
}

fn element(ref_: u32, x: u16, y: u16) -> [u8; 16] {
    let mut e = [0u8; 16];
    e[0..4].copy_from_slice(&ref_.to_le_bytes());
    e[4..6].copy_from_slice(&x.to_le_bytes());
    e[6..8].copy_from_slice(&y.to_le_bytes());
    e
}

pub fn build(spec: &Spec) -> Result<Vec<u8>, String> {
    if spec.id.len() != 12 || !spec.id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("O identificador do mostrador precisa ter 12 dígitos.".into());
    }
    if spec.name.trim().is_empty() || spec.name.len() > 63 {
        return Err("O nome do mostrador precisa ter de 1 a 63 bytes.".into());
    }
    let background = spec.background.decode()?;
    if (background.w, background.h) != (SCREEN_W, SCREEN_H) {
        return Err(format!("O fundo precisa ter {SCREEN_W}×{SCREEN_H}."));
    }
    let preview = spec.preview.decode()?;
    if (preview.w, preview.h) != (PREVIEW_W, PREVIEW_H) {
        return Err(format!("A miniatura precisa ter {PREVIEW_W}×{PREVIEW_H}."));
    }
    if spec.items.len() > 200 {
        return Err("Elementos demais no mostrador.".into());
    }

    // Recursos: imagem 1 é o fundo; as demais seguem `images`.
    let mut images = vec![ezip::encode_rgb565a(&background)];
    for img in &spec.images {
        let decoded = img.decode()?;
        images.push(if img.truecolor { ezip::encode_rgb565a(&decoded) } else { ezip::encode_palette(&decoded) });
    }
    let mut fonts = Vec::new();
    for glyphs in &spec.fonts {
        let g: Vec<Rgba> = glyphs.iter().map(ImageIn::decode).collect::<Result<_, _>>()?;
        fonts.push((g.len(), ezip::encode_font(&g)?));
    }
    let mut descriptors: Vec<Vec<u8>> = Vec::new();
    let mut elements: Vec<[u8; 16]> = vec![element(0x0200_0001, 0, 0)];
    for it in &spec.items {
        if it.kind == Kind::Image {
            if it.index >= spec.images.len() {
                return Err("Elemento aponta para uma imagem que não existe.".into());
            }
            elements.push(element(0x0200_0002 + it.index as u32, it.x, it.y));
        } else {
            let (count, _) = fonts.get(it.index).ok_or("Elemento aponta para uma fonte que não existe.")?;
            let expected = if it.kind == Kind::Weekday { 7 } else { 10 };
            if *count != expected {
                return Err(format!("A fonte {} precisa ter {expected} glifos, tem {count}.", it.index));
            }
            elements.push(element(0x0700_0000 + descriptors.len() as u32, it.x, it.y));
            descriptors.push(descriptor(it.kind, it.index));
        }
    }

    // Posições das tabelas.
    let (n_el, n2, n3, n7) = (elements.len(), images.len(), fonts.len(), descriptors.len());
    let t2 = ELEMENTS_AT + 16 * n_el;
    let t3 = t2 + 16 * n2;
    let t7 = t3 + 16 * n3;
    let t9 = t7 + 16 * n7;
    let copy_at = t9;
    let data_start = copy_at + 16 * n_el;

    let preview_res = ezip::encode_rgb565a(&preview);
    let mut data: Vec<u8> = preview_res;
    let mut table2 = Vec::new();
    let mut table3 = Vec::new();
    let mut table7 = Vec::new();
    for (i, img) in images.iter().enumerate() {
        table2.push(entry(0x0200_0001 + i as u32, data_start + data.len(), img.len()));
        data.extend_from_slice(img);
    }
    for (i, (_, f)) in fonts.iter().enumerate() {
        table3.push(entry(0x0300_0000 + i as u32, data_start + data.len(), f.len()));
        data.extend_from_slice(f);
    }
    for (i, d) in descriptors.iter().enumerate() {
        table7.push(entry(0x0700_0000 + i as u32, data_start + data.len(), d.len()));
        data.extend_from_slice(d);
    }

    let mut out = vec![0u8; data_start];
    out[0..4].copy_from_slice(&[0x5a, 0xa5, 0x34, 0x12]);
    out[6] = 0x01;
    out[0x11] = 0x08;
    out[0x16] = 0x01;
    put32(&mut out, 0x1c, 1);
    put32(&mut out, 0x20, data_start as u32);
    out[0x28..0x34].copy_from_slice(spec.id.as_bytes());
    out[0x68..0x68 + spec.name.len()].copy_from_slice(spec.name.as_bytes());
    put32(&mut out, 0xac, data_start as u32);
    let dirs: [(usize, usize); 10] =
        [(n_el, ELEMENTS_AT), (0, t2), (n2, t2), (n3, t3), (0, t7), (0, t7), (0, t7), (n7, t7), (0, t9), (0, t9)];
    for (i, (count, offset)) in dirs.iter().enumerate() {
        put32(&mut out, 0xb0 + 8 * i, *count as u32);
        put32(&mut out, 0xb4 + 8 * i, *offset as u32);
    }
    // Em 0x100 fica a tabela dos elementos (`[índice, 0, offset, 16]`); os registros vêm depois das
    // tabelas de recursos, em `copy_at`.
    let mut at = ELEMENTS_AT;
    for i in 0..n_el {
        out[at..at + 16].copy_from_slice(&entry(i as u32, copy_at + 16 * i, 16));
        at += 16;
    }
    for e in table2.iter().chain(&table3).chain(&table7) {
        out[at..at + 16].copy_from_slice(e);
        at += 16;
    }
    for e in &elements {
        out[at..at + 16].copy_from_slice(e);
        at += 16;
    }
    debug_assert_eq!(at, data_start);
    out.extend_from_slice(&data);
    if out.len() > MAX_SIZE {
        return Err("O mostrador ficou grande demais para o relógio.".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn img(w: usize, h: usize, c: [u8; 4]) -> ImageIn {
        ImageIn { w, h, rgba: base64::engine::general_purpose::STANDARD.encode(c.repeat(w * h)), truecolor: false }
    }

    fn spec() -> Spec {
        Spec {
            id: "990000000042".into(),
            name: "Teste".into(),
            background: img(SCREEN_W, SCREEN_H, [10, 20, 30, 255]),
            preview: img(PREVIEW_W, PREVIEW_H, [10, 20, 30, 255]),
            images: vec![img(20, 10, [255, 0, 0, 255])],
            fonts: vec![(0..10).map(|i| img(30, 50, [i * 25, 200, 0, 255])).collect(), (0..7).map(|_| img(40, 20, [9, 9, 9, 255])).collect()],
            items: vec![
                Item { kind: Kind::Hour, x: 41, y: 82, index: 0 },
                Item { kind: Kind::Minute, x: 41, y: 268, index: 0 },
                Item { kind: Kind::Image, x: 5, y: 6, index: 0 },
                Item { kind: Kind::Weekday, x: 299, y: 192, index: 1 },
            ],
        }
    }

    fn u32at(b: &[u8], o: usize) -> usize {
        u32::from_le_bytes(b[o..o + 4].try_into().unwrap()) as usize
    }

    #[test]
    fn cabecalho_e_tabelas() {
        let b = build(&spec()).unwrap();
        assert_eq!(&b[..4], &[0x5a, 0xa5, 0x34, 0x12]);
        assert_eq!(&b[0x28..0x34], b"990000000042");
        assert_eq!(&b[0x68..0x6d], b"Teste");
        // 5 elementos (fundo + 4), 2 imagens, 2 fontes, 3 descritores.
        let dirs: Vec<(usize, usize)> = (0..10).map(|i| (u32at(&b, 0xb0 + 8 * i), u32at(&b, 0xb4 + 8 * i))).collect();
        assert_eq!(dirs[0], (5, 0x100));
        assert_eq!((dirs[2].0, dirs[3].0, dirs[7].0, dirs[9].0), (2, 2, 3, 0));
        assert_eq!(dirs[2].1, 0x100 + 16 * 5);
        assert_eq!(dirs[3].1, dirs[2].1 + 32);
        assert_eq!(dirs[7].1, dirs[3].1 + 32);
        // A miniatura começa onde o cabeçalho diz, e a cópia dos elementos fica logo antes.
        let start = u32at(&b, 0x20);
        assert_eq!(start, u32at(&b, 0xac));
        assert_eq!(start, dirs[9].1 + 16 * 5);
        // a tabela de elementos aponta para os registros, que ficam logo antes da miniatura
        for i in 0..5 {
            assert_eq!(u32at(&b, 0x100 + 16 * i), i);
            assert_eq!(u32at(&b, 0x100 + 16 * i + 8), dirs[9].1 + 16 * i);
            assert_eq!(u32at(&b, 0x100 + 16 * i + 12), 16);
        }
        let preview = ezip::decode(&b[start..]).unwrap();
        assert_eq!((preview.w, preview.h), (PREVIEW_W, PREVIEW_H));
    }

    #[test]
    fn recursos_sao_contiguos_e_decodificam() {
        let b = build(&spec()).unwrap();
        let t2 = u32at(&b, 0xb4 + 16);
        let bg_off = u32at(&b, t2 + 8);
        let bg_size = u32at(&b, t2 + 12);
        let bg = ezip::decode(&b[bg_off..bg_off + bg_size]).unwrap();
        assert_eq!((bg.w, bg.h), (SCREEN_W, SCREEN_H));
        // Os recursos seguem um ao outro até o fim do arquivo.
        let t7 = u32at(&b, 0xb4 + 56);
        let last = t7 + 16 * 2;
        assert_eq!(u32at(&b, last + 8) + u32at(&b, last + 12), b.len());
        let second = u32at(&b, t2 + 16 + 8);
        assert_eq!(second, bg_off + bg_size);
        let icon = ezip::decode(&b[second..second + u32at(&b, t2 + 16 + 12)]).unwrap();
        assert_eq!(&icon.px[..4], &[255, 0, 0, 255]);
    }

    #[test]
    fn elementos_e_descritores() {
        let b = build(&spec()).unwrap();
        let at = u32at(&b, 0xb4 + 72);
        let el = |i: usize| &b[at + 16 * i..at + 16 * (i + 1)];
        assert_eq!(&el(0)[..8], &[1, 0, 0, 2, 0, 0, 0, 0]);
        assert_eq!(&el(1)[..8], &[0, 0, 0, 7, 41, 0, 82, 0]);
        assert_eq!(&el(3)[..8], &[2, 0, 0, 2, 5, 0, 6, 0]);
        assert_eq!(&el(4)[..8], &[2, 0, 0, 7, 0x2b, 0x01, 0xc0, 0]);
        let t7 = u32at(&b, 0xb4 + 56);
        let d = |i: usize| {
            let o = u32at(&b, t7 + 16 * i + 8);
            b[o..o + u32at(&b, t7 + 16 * i + 12)].to_vec()
        };
        assert_eq!(d(0), [0x08, 0x11, 0x02, 0x15, 0, 0, 0xe8, 0x03, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(d(1)[..2], [0x10, 0x11]);
        assert_eq!(d(2), [0x20, 0x12, 0, 0x20, 0, 0, 0, 0, 1, 0, 0, 3, 0, 0, 0, 0]);
    }

    #[test]
    fn recusa_entradas_invalidas() {
        let mut s = spec();
        s.id = "123".into();
        assert!(build(&s).is_err());
        let mut s = spec();
        s.background = img(100, 100, [0, 0, 0, 255]);
        assert!(build(&s).is_err());
        let mut s = spec();
        s.items[0].index = 1; // a fonte 1 tem 7 glifos, a hora pede 10
        assert!(build(&s).is_err());
        let mut s = spec();
        s.items.push(Item { kind: Kind::Image, x: 0, y: 0, index: 9 });
        assert!(build(&s).is_err());
        let mut s = spec();
        s.name = "x".repeat(64);
        assert!(build(&s).is_err());
    }
}
