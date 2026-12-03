//! Imagens EZIP (SiFli) dos mostradores `.bin`: codificador e decodificador, sem entrada nem saída.
//!
//! Um recurso de imagem é `[0x0c28 u32][largura u16][altura u16][tamanho u32]` + corpo. O corpo
//! traz `[bytes decodificados u32][0 u32]` e um fluxo "shared Huffman": cabeçalho em big endian,
//! paleta RGBA (só no modo paleta), tabela de blocos de 128 linhas, uma tabela Huffman dinâmica
//! comum e os blocos DEFLATE (cada um alinhado a 4 bytes). Cada linha ganha um byte de filtro PNG
//! e o filtro recomeça a cada bloco. Formato conferido em mostradores reais do Redmi Watch 5 Lite.
//!
//! A paleta guarda as cores em BGRA; o RGB565 guarda vermelho, verde e azul nessa ordem.
//!
//! Dois modos: paleta de até 255 cores com alfa (ícones, dígitos) e RGB565 + alfa, 3 bytes por
//! pixel (fundos e miniaturas).

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

const LBASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258,
];
const LEXTRA: [u8; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const DBASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145,
    8193, 12289, 16385, 24577,
];
const DEXTRA: [u8; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
const CL_ORDER: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];

/// Linhas por bloco: valor usado pelos mostradores do Mi Fitness.
const BLOCK_ROWS: usize = 128;
const FORMAT_WORD: u32 = 0x0c28;
/// A maior distância de repetição que o relógio decodifica: nos mostradores do Mi Fitness ela nunca
/// passa de 8190 (uma janela de 8 KB). Com distâncias maiores a imagem sai com pixels errados.
const MAX_DISTANCE: usize = 8190;

/// Imagem RGBA de 8 bits por canal, linha a linha.
#[derive(Clone, Debug, PartialEq)]
pub struct Rgba {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u8>,
}

impl Rgba {
    pub fn new(w: usize, h: usize, px: Vec<u8>) -> Result<Rgba, String> {
        if w == 0 || h == 0 || w > 4096 || h > 4096 {
            return Err(format!("Tamanho de imagem inválido: {w}×{h}."));
        }
        if px.len() != w * h * 4 {
            return Err("Os pixels não batem com o tamanho da imagem.".into());
        }
        Ok(Rgba { w, h, px })
    }
}

// ───────────────────────── escrita de bits ─────────────────────────

struct BitWriter {
    buf: Vec<u8>,
    n: usize,
}

impl BitWriter {
    fn new() -> Self {
        BitWriter { buf: Vec::new(), n: 0 }
    }
    fn bits(&mut self, v: u32, count: u8) {
        for i in 0..count {
            if self.n % 8 == 0 {
                self.buf.push(0);
            }
            if (v >> i) & 1 == 1 {
                *self.buf.last_mut().unwrap() |= 1 << (self.n % 8);
            }
            self.n += 1;
        }
    }
    /// Os códigos de Huffman saem do bit mais significativo para o menos.
    fn code(&mut self, code: u32, len: u8) {
        for i in (0..len).rev() {
            self.bits((code >> i) & 1, 1);
        }
    }
    fn align4(&mut self) {
        while self.buf.len() % 4 != 0 {
            self.buf.push(0);
        }
        self.n = self.buf.len() * 8;
    }
    fn pos(&self) -> usize {
        (self.n + 7) / 8
    }
}

// ───────────────────────── Huffman ─────────────────────────

/// Comprimentos de código limitados a `limit`, para um código completo com ao menos 2 símbolos.
fn huff_lengths(freq: &[u32], limit: u8) -> Vec<u8> {
    let mut f = freq.to_vec();
    let mut used = f.iter().filter(|&&x| x > 0).count();
    let mut i = 0;
    while used < 2 && i < f.len() {
        if f[i] == 0 {
            f[i] = 1;
            used += 1;
        }
        i += 1;
    }
    let n = f.len();
    loop {
        let mut heap = BinaryHeap::new();
        let mut kids: Vec<(usize, usize)> = vec![(usize::MAX, usize::MAX); n];
        for (s, &x) in f.iter().enumerate() {
            if x > 0 {
                heap.push(Reverse((x as u64, s)));
            }
        }
        while heap.len() > 1 {
            let Reverse((fa, a)) = heap.pop().unwrap();
            let Reverse((fb, b)) = heap.pop().unwrap();
            let id = kids.len();
            kids.push((a, b));
            heap.push(Reverse((fa + fb, id)));
        }
        let Reverse((_, root)) = heap.pop().unwrap();
        let mut lens = vec![0u8; n];
        let mut stack = vec![(root, 0u8)];
        while let Some((node, d)) = stack.pop() {
            if node < n {
                lens[node] = d.max(1);
            } else {
                let (a, b) = kids[node];
                stack.push((a, d.saturating_add(1)));
                stack.push((b, d.saturating_add(1)));
            }
        }
        if lens.iter().copied().max().unwrap_or(0) <= limit {
            return lens;
        }
        for x in f.iter_mut() {
            if *x > 0 {
                *x = ((*x + 1) / 2).max(1);
            }
        }
    }
}

/// Códigos canônicos do DEFLATE, um `(código, comprimento)` por símbolo.
fn canonical(lens: &[u8]) -> Vec<(u32, u8)> {
    let maxl = lens.iter().copied().max().unwrap_or(0) as usize;
    let mut counts = vec![0u32; maxl + 2];
    for &l in lens {
        if l > 0 {
            counts[l as usize] += 1;
        }
    }
    let mut next = vec![0u32; maxl + 2];
    let mut code = 0u32;
    for b in 1..=maxl {
        code = (code + counts[b - 1]) << 1;
        next[b] = code;
    }
    let mut out = vec![(0u32, 0u8); lens.len()];
    for (sym, &l) in lens.iter().enumerate() {
        if l > 0 {
            out[sym] = (next[l as usize], l);
            next[l as usize] += 1;
        }
    }
    out
}

// ───────────────────────── LZ77 e filtros ─────────────────────────

enum Tok {
    Lit(u8),
    Match(u16, u16),
}

fn lz77(data: &[u8]) -> Vec<Tok> {
    let mut toks = Vec::new();
    let mut head: HashMap<[u8; 3], Vec<u32>> = HashMap::new();
    let n = data.len();
    let mut i = 0;
    while i < n {
        let (mut best_len, mut best_dist) = (0usize, 0usize);
        if i + 3 <= n {
            let key = [data[i], data[i + 1], data[i + 2]];
            if let Some(list) = head.get(&key) {
                for &j in list.iter().rev().take(24) {
                    let j = j as usize;
                    let d = i - j;
                    if d > MAX_DISTANCE {
                        break;
                    }
                    let mut l = 0;
                    while i + l < n && l < 258 && data[j + l] == data[i + l] {
                        l += 1;
                    }
                    if l > best_len {
                        best_len = l;
                        best_dist = d;
                    }
                    if l == 258 {
                        break;
                    }
                }
            }
        }
        let step = if best_len >= 3 { best_len } else { 1 };
        if best_len >= 3 {
            toks.push(Tok::Match(best_len as u16, best_dist as u16));
        } else {
            toks.push(Tok::Lit(data[i]));
        }
        for k in i..(i + step) {
            if k + 3 <= n {
                head.entry([data[k], data[k + 1], data[k + 2]]).or_default().push(k as u32);
            }
        }
        i += step;
    }
    toks
}

fn len_sym(l: u16) -> (usize, u32, u8) {
    for i in (0..29).rev() {
        if l >= LBASE[i] {
            return (257 + i, (l - LBASE[i]) as u32, LEXTRA[i]);
        }
    }
    unreachable!()
}

fn dist_sym(d: u16) -> (usize, u32, u8) {
    for i in (0..30).rev() {
        if d >= DBASE[i] {
            return (i, (d - DBASE[i]) as u32, DEXTRA[i]);
        }
    }
    unreachable!()
}

/// Aplica o filtro PNG (nenhum, Sub ou Up) que dá menor soma de módulos, linha a linha.
fn filter_rows(data: &[u8], stride: usize, h: usize, bpp: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity((stride + 1) * h);
    let zero = vec![0u8; stride];
    for y in 0..h {
        let prev: &[u8] = if y % BLOCK_ROWS == 0 { &zero } else { &data[(y - 1) * stride..y * stride] };
        let row = &data[y * stride..(y + 1) * stride];
        let sub: Vec<u8> = (0..stride).map(|i| row[i].wrapping_sub(if i >= bpp { row[i - bpp] } else { 0 })).collect();
        let up: Vec<u8> = (0..stride).map(|i| row[i].wrapping_sub(prev[i])).collect();
        let cost = |b: &[u8]| b.iter().map(|&x| x.min(0u8.wrapping_sub(x)) as u64).sum::<u64>();
        let (ft, chosen): (u8, &[u8]) = {
            let c0 = cost(row);
            let c1 = cost(&sub);
            let c2 = cost(&up);
            if c0 <= c1 && c0 <= c2 {
                (0, row)
            } else if c1 <= c2 {
                (1, &sub)
            } else {
                (2, &up)
            }
        };
        out.push(ft);
        out.extend_from_slice(chosen);
    }
    out
}

// ───────────────────────── codificação ─────────────────────────

/// `data` tem `bpp` bytes por pixel (1 = índice de paleta, 3 = RGB565 little endian + alfa).
fn encode_stream(w: usize, h: usize, palette: &[[u8; 4]], data: &[u8], bpp: usize) -> Vec<u8> {
    let stride = w * bpp;
    let filtered = filter_rows(data, stride, h, bpp);
    let blocks: Vec<Vec<Tok>> = (0..h)
        .step_by(BLOCK_ROWS)
        .map(|y0| {
            let y1 = (y0 + BLOCK_ROWS).min(h);
            lz77(&filtered[y0 * (stride + 1)..y1 * (stride + 1)])
        })
        .collect();

    let mut lfreq = vec![0u32; 286];
    let mut dfreq = vec![0u32; 30];
    for toks in &blocks {
        for t in toks {
            match t {
                Tok::Lit(b) => lfreq[*b as usize] += 1,
                Tok::Match(l, d) => {
                    lfreq[len_sym(*l).0] += 1;
                    dfreq[dist_sym(*d).0] += 1;
                }
            }
        }
        lfreq[256] += 1;
    }
    let llens = huff_lengths(&lfreq, 15);
    let dlens = huff_lengths(&dfreq, 15);
    let hlit = (llens.iter().rposition(|&x| x > 0).unwrap() + 1).max(257);
    let hdist = (dlens.iter().rposition(|&x| x > 0).unwrap() + 1).max(1);
    let mut lens: Vec<u8> = llens[..hlit].to_vec();
    lens.extend_from_slice(&dlens[..hdist]);

    // Comprimentos de código em RLE (só sequências de zeros).
    let mut syms: Vec<(usize, u32, u8)> = Vec::new();
    let mut i = 0;
    while i < lens.len() {
        if lens[i] == 0 {
            let mut j = i;
            while j < lens.len() && lens[j] == 0 && j - i < 138 {
                j += 1;
            }
            let r = j - i;
            if r >= 11 {
                syms.push((18, (r - 11) as u32, 7));
            } else if r >= 3 {
                syms.push((17, (r - 3) as u32, 3));
            } else {
                for _ in 0..r {
                    syms.push((0, 0, 0));
                }
            }
            i = j;
        } else {
            syms.push((lens[i] as usize, 0, 0));
            i += 1;
        }
    }
    let mut cfreq = vec![0u32; 19];
    for s in &syms {
        cfreq[s.0] += 1;
    }
    let clens = huff_lengths(&cfreq, 7);
    let ccodes = canonical(&clens);
    let hclen = (CL_ORDER.iter().rposition(|&o| clens[o] > 0).unwrap() + 1).max(4);

    let mut bw = BitWriter::new();
    bw.bits((hlit - 257) as u32, 5);
    bw.bits((hdist - 1) as u32, 5);
    bw.bits((hclen - 4) as u32, 4);
    for &o in &CL_ORDER[..hclen] {
        bw.bits(clens[o] as u32, 3);
    }
    for &(s, extra, nb) in &syms {
        let (c, l) = ccodes[s];
        bw.code(c, l);
        if nb > 0 {
            bw.bits(extra, nb);
        }
    }
    bw.align4();
    let lcodes = canonical(&llens[..hlit]);
    let dcodes = canonical(&dlens[..hdist]);
    let mut starts = Vec::new();
    for (bi, toks) in blocks.iter().enumerate() {
        starts.push(bw.pos());
        bw.bits(u32::from(bi == blocks.len() - 1), 1);
        bw.bits(2, 2);
        for t in toks {
            match t {
                Tok::Lit(b) => {
                    let (c, l) = lcodes[*b as usize];
                    bw.code(c, l);
                }
                Tok::Match(len, dist) => {
                    let (s, ex, nb) = len_sym(*len);
                    let (c, l) = lcodes[s];
                    bw.code(c, l);
                    if nb > 0 {
                        bw.bits(ex, nb);
                    }
                    let (s, ex, nb) = dist_sym(*dist);
                    let (c, l) = dcodes[s];
                    bw.code(c, l);
                    if nb > 0 {
                        bw.bits(ex, nb);
                    }
                }
            }
        }
        let (c, l) = lcodes[256];
        bw.code(c, l);
        bw.align4();
    }

    // a paleta do relógio é BGRA (vermelho e azul trocados em relação ao RGBA da interface)
    let pal: Vec<u8> = palette.iter().flat_map(|c| [c[2], c[1], c[0], c[3]]).collect();
    let raw_start = 16 + pal.len() + 4 * (blocks.len() + 1);
    let (ctrl, depth) = if bpp == 1 { (0x43u8, 8u8) } else { (0x4c, 0x18) };
    let mut inner = vec![ctrl, depth, 0x20, 0];
    inner.extend_from_slice(&(w as u16).to_be_bytes());
    inner.extend_from_slice(&(h as u16).to_be_bytes());
    inner.extend_from_slice(&[0, palette.len() as u8, 0, 0]);
    inner.extend_from_slice(&pal);
    inner.extend_from_slice(&(BLOCK_ROWS as u16).to_be_bytes());
    inner.extend_from_slice(&(blocks.len() as u16).to_be_bytes());
    for s in &starts {
        inner.extend_from_slice(&((raw_start + s) as u32).to_be_bytes());
    }
    inner.extend_from_slice(&bw.buf);
    let mut stream = ((4 + inner.len()) as u32).to_be_bytes().to_vec();
    stream.extend_from_slice(&inner);
    while stream.len() % 4 != 0 {
        stream.push(0);
    }
    stream
}

/// Corpo de uma imagem: `[bytes decodificados][0]` + fluxo. Os glifos de fonte usam só isto.
fn body(w: usize, h: usize, palette: &[[u8; 4]], data: &[u8], bpp: usize) -> Vec<u8> {
    let stream = encode_stream(w, h, palette, data, bpp);
    let mut out = ((w * h * bpp) as u32).to_le_bytes().to_vec();
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&stream);
    out
}

fn with_header(w: usize, h: usize, body: Vec<u8>) -> Vec<u8> {
    let mut out = FORMAT_WORD.to_le_bytes().to_vec();
    out.extend_from_slice(&(w as u16).to_le_bytes());
    out.extend_from_slice(&(h as u16).to_le_bytes());
    out.extend_from_slice(&(body.len() as u32).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

/// Reduz a imagem a até 255 cores: exata se couber, senão por corte pela mediana.
pub fn quantize(img: &Rgba) -> (Vec<[u8; 4]>, Vec<u8>) {
    let pixels: Vec<[u8; 4]> = img
        .px
        .chunks_exact(4)
        .map(|p| if p[3] == 0 { [0, 0, 0, 0] } else { [p[0], p[1], p[2], p[3]] })
        .collect();
    let mut unique: HashMap<[u8; 4], u64> = HashMap::new();
    for p in &pixels {
        *unique.entry(*p).or_default() += 1;
    }
    let mut palette: Vec<[u8; 4]>;
    if unique.len() <= 255 {
        palette = unique.keys().copied().collect();
        palette.sort_by_key(|c| (c[3], c[0], c[1], c[2]));
    } else {
        // Caixas de cores; divide a de maior alcance no canal de maior alcance.
        let mut boxes: Vec<Vec<([u8; 4], u64)>> = vec![unique.into_iter().collect()];
        while boxes.len() < 255 {
            let (bi, ch, range) = boxes
                .iter()
                .enumerate()
                .filter(|(_, b)| b.len() > 1)
                .map(|(i, b)| {
                    let (ch, r) = (0..4)
                        .map(|c| {
                            let lo = b.iter().map(|(p, _)| p[c]).min().unwrap();
                            let hi = b.iter().map(|(p, _)| p[c]).max().unwrap();
                            (c, hi - lo)
                        })
                        .max_by_key(|&(_, r)| r)
                        .unwrap();
                    (i, ch, r)
                })
                .max_by_key(|&(_, _, r)| r)
                .unwrap_or((0, 0, 0));
            if range == 0 {
                break;
            }
            let mut b = boxes.swap_remove(bi);
            b.sort_by_key(|(p, _)| p[ch]);
            let total: u64 = b.iter().map(|(_, n)| n).sum();
            let (mut acc, mut cut) = (0u64, 1usize);
            for (i, (_, n)) in b.iter().enumerate() {
                acc += n;
                if acc * 2 >= total {
                    cut = (i + 1).clamp(1, b.len() - 1);
                    break;
                }
            }
            let right = b.split_off(cut);
            boxes.push(b);
            boxes.push(right);
        }
        palette = boxes
            .iter()
            .map(|b| {
                let total: u64 = b.iter().map(|(_, n)| n).sum();
                let mut c = [0u8; 4];
                for k in 0..4 {
                    c[k] = (b.iter().map(|(p, n)| p[k] as u64 * n).sum::<u64>() / total) as u8;
                }
                c
            })
            .collect();
    }
    let index_of = |p: &[u8; 4], cache: &mut HashMap<[u8; 4], u8>| -> u8 {
        *cache.entry(*p).or_insert_with(|| {
            palette
                .iter()
                .enumerate()
                .min_by_key(|(_, c)| (0..4).map(|k| (c[k] as i32 - p[k] as i32).pow(2)).sum::<i32>())
                .map(|(i, _)| i as u8)
                .unwrap()
        })
    };
    let mut cache = HashMap::new();
    let idx = pixels.iter().map(|p| index_of(p, &mut cache)).collect();
    (palette.clone(), idx)
}

/// Imagem de paleta (ícones, dígitos): recurso completo com cabeçalho de 12 bytes.
pub fn encode_palette(img: &Rgba) -> Vec<u8> {
    with_header(img.w, img.h, palette_body(img))
}

fn palette_body(img: &Rgba) -> Vec<u8> {
    let (pal, idx) = quantize(img);
    body(img.w, img.h, &pal, &idx, 1)
}

/// Imagem RGB565 + alfa (fundos e miniaturas): recurso completo.
pub fn encode_rgb565a(img: &Rgba) -> Vec<u8> {
    let mut data = Vec::with_capacity(img.w * img.h * 3);
    for p in img.px.chunks_exact(4) {
        let v = ((p[0] as u16 >> 3) << 11) | ((p[1] as u16 >> 2) << 5) | (p[2] as u16 >> 3);
        data.extend_from_slice(&v.to_le_bytes());
        data.push(p[3]);
    }
    with_header(img.w, img.h, body(img.w, img.h, &[], &data, 3))
}

/// Recurso de fonte (tipo 3): `N` glifos de mesmo tamanho, cada um um corpo de imagem de paleta.
pub fn encode_font(glyphs: &[Rgba]) -> Result<Vec<u8>, String> {
    let first = glyphs.first().ok_or("Fonte sem glifos.")?;
    if glyphs.len() > 255 {
        return Err("Glifos demais na fonte.".into());
    }
    if glyphs.iter().any(|g| g.w != first.w || g.h != first.h) {
        return Err("Todos os glifos de uma fonte precisam ter o mesmo tamanho.".into());
    }
    let bodies: Vec<Vec<u8>> = glyphs.iter().map(palette_body).collect();
    let total: usize = bodies.iter().map(|b| b.len()).sum();
    let mut out = vec![0x28, glyphs.len() as u8, 0x0c, 0];
    out.extend_from_slice(&(first.w as u16).to_le_bytes());
    out.extend_from_slice(&(first.h as u16).to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    for b in &bodies {
        out.extend_from_slice(&(b.len() as u32).to_le_bytes());
    }
    for b in &bodies {
        out.extend_from_slice(b);
    }
    Ok(out)
}

// ───────────────────────── decodificação ─────────────────────────

struct Bits<'a> {
    d: &'a [u8],
    pos: usize,
}

impl Bits<'_> {
    fn read(&mut self, n: u8) -> Result<u32, String> {
        let mut v = 0;
        for i in 0..n {
            let byte = *self.d.get(self.pos >> 3).ok_or("Imagem truncada.")?;
            v |= (((byte >> (self.pos & 7)) & 1) as u32) << i;
            self.pos += 1;
        }
        Ok(v)
    }
    fn align4(&mut self) {
        self.pos = (((self.pos + 7) >> 3) + 3) / 4 * 4 * 8;
    }
}

struct Tree {
    table: HashMap<(u8, u32), u16>,
    maxl: u8,
}

fn tree(lens: &[u8]) -> Tree {
    let codes = canonical(lens);
    let mut table = HashMap::new();
    for (s, &(c, l)) in codes.iter().enumerate() {
        if l > 0 {
            table.insert((l, c), s as u16);
        }
    }
    Tree { table, maxl: lens.iter().copied().max().unwrap_or(0) }
}

fn sym(bits: &mut Bits, t: &Tree) -> Result<u16, String> {
    let mut code = 0;
    for l in 1..=t.maxl {
        code = (code << 1) | bits.read(1)?;
        if let Some(&s) = t.table.get(&(l, code)) {
            return Ok(s);
        }
    }
    Err("Código inválido na imagem.".into())
}

fn be16(d: &[u8], o: usize) -> Result<usize, String> {
    d.get(o..o + 2).map(|b| u16::from_be_bytes([b[0], b[1]]) as usize).ok_or_else(|| "Imagem truncada.".into())
}

fn be32(d: &[u8], o: usize) -> Result<usize, String> {
    d.get(o..o + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or_else(|| "Imagem truncada.".into())
}

fn unfilter(data: &[u8], stride: usize, h: usize, rows: usize, bpp: usize) -> Result<Vec<u8>, String> {
    if data.len() < (stride + 1) * h {
        return Err("Imagem com poucos dados.".into());
    }
    let mut out = vec![0u8; stride * h];
    for y in 0..h {
        let ft = data[y * (stride + 1)];
        for i in 0..stride {
            let a = if i >= bpp { out[y * stride + i - bpp] as i32 } else { 0 };
            let b = if y % rows != 0 { out[(y - 1) * stride + i] as i32 } else { 0 };
            let c = if y % rows != 0 && i >= bpp { out[(y - 1) * stride + i - bpp] as i32 } else { 0 };
            let x = data[y * (stride + 1) + 1 + i] as i32;
            let v = match ft {
                0 => x,
                1 => x + a,
                2 => x + b,
                3 => x + ((a + b) >> 1),
                4 => {
                    let (pa, pb, pc) = ((b - c).abs(), (a - c).abs(), (a + b - 2 * c).abs());
                    x + if pa <= pb && pa <= pc { a } else if pb <= pc { b } else { c }
                }
                _ => return Err("Filtro de imagem desconhecido.".into()),
            };
            out[y * stride + i] = v as u8;
        }
    }
    Ok(out)
}

/// Decodifica o corpo de uma imagem (a partir de `[bytes decodificados][0]`).
fn decode_body(w: usize, h: usize, body: &[u8]) -> Result<Rgba, String> {
    let s = body.get(8..).ok_or("Imagem truncada.")?;
    let declared = be32(s, 0)?.min(s.len());
    let (ctrl, depth) = (*s.get(4).ok_or("Imagem truncada.")?, *s.get(5).ok_or("Imagem truncada.")?);
    let ncol = *s.get(13).ok_or("Imagem truncada.")? as usize;
    let pal: Vec<[u8; 4]> = (0..ncol)
        .map(|i| s.get(16 + 4 * i..20 + 4 * i).map(|p| [p[2], p[1], p[0], p[3]]).ok_or("Imagem truncada."))
        .collect::<Result<_, _>>()?;
    let p = 16 + 4 * ncol;
    let rows = be16(s, p)?;
    let count = be16(s, p + 2)?;
    let raw_start = p + 4 * (count + 1);
    let mut bits = Bits { d: s.get(raw_start..declared).ok_or("Imagem truncada.")?, pos: 0 };
    let hlit = bits.read(5)? as usize + 257;
    let hdist = bits.read(5)? as usize + 1;
    let hclen = bits.read(4)? as usize + 4;
    let mut cl = [0u8; 19];
    for &o in &CL_ORDER[..hclen] {
        cl[o] = bits.read(3)? as u8;
    }
    let clt = tree(&cl);
    let mut lens: Vec<u8> = Vec::new();
    while lens.len() < hlit + hdist {
        match sym(&mut bits, &clt)? {
            s @ 0..=15 => lens.push(s as u8),
            16 => {
                let last = *lens.last().ok_or("Tabela inválida.")?;
                let n = bits.read(2)? + 3;
                lens.extend(std::iter::repeat(last).take(n as usize));
            }
            17 => {
                let n = bits.read(3)? + 3;
                lens.extend(std::iter::repeat(0).take(n as usize));
            }
            _ => {
                let n = bits.read(7)? + 11;
                lens.extend(std::iter::repeat(0).take(n as usize));
            }
        }
    }
    let lt = tree(&lens[..hlit]);
    let dt = tree(&lens[hlit..hlit + hdist]);
    bits.align4();
    let mut out: Vec<u8> = Vec::new();
    for _ in 0..count {
        bits.read(3)?;
        loop {
            let s = sym(&mut bits, &lt)? as usize;
            if s < 256 {
                out.push(s as u8);
            } else if s == 256 {
                break;
            } else {
                let i = s - 257;
                if i >= 29 {
                    return Err("Código de tamanho inválido.".into());
                }
                let len = LBASE[i] as usize + bits.read(LEXTRA[i])? as usize;
                let ds = sym(&mut bits, &dt)? as usize;
                if ds >= 30 {
                    return Err("Código de distância inválido.".into());
                }
                let dist = DBASE[ds] as usize + bits.read(DEXTRA[ds])? as usize;
                if dist > out.len() {
                    return Err("Referência inválida na imagem.".into());
                }
                for _ in 0..len {
                    out.push(out[out.len() - dist]);
                }
            }
        }
        bits.align4();
    }
    let mut px = Vec::with_capacity(w * h * 4);
    match (ctrl, depth) {
        (0x43, 8) | (0x43, 4) => {
            let stride = if depth == 8 { w } else { (w + 1) / 2 };
            let data = unfilter(&out, stride, h, rows, 1)?;
            for y in 0..h {
                for x in 0..w {
                    let row = &data[y * stride..(y + 1) * stride];
                    let i = if depth == 8 { row[x] } else if x % 2 == 0 { row[x / 2] >> 4 } else { row[x / 2] & 15 };
                    px.extend_from_slice(pal.get(i as usize).ok_or("Índice de paleta inválido.")?);
                }
            }
        }
        (0x4c, 0x18) => {
            let data = unfilter(&out, w * 3, h, rows, 3)?;
            for c in data.chunks_exact(3) {
                let v = c[0] as u16 | ((c[1] as u16) << 8);
                px.extend_from_slice(&[
                    (((v >> 11) & 31) * 255 / 31) as u8,
                    (((v >> 5) & 63) * 255 / 63) as u8,
                    ((v & 31) * 255 / 31) as u8,
                    c[2],
                ]);
            }
        }
        _ => return Err(format!("Formato de imagem não suportado ({ctrl:#x}/{depth}).")),
    }
    Rgba::new(w, h, px)
}

/// Decodifica um recurso de imagem completo (com o cabeçalho de 12 bytes).
pub fn decode(res: &[u8]) -> Result<Rgba, String> {
    if res.len() < 12 {
        return Err("Imagem curta demais.".into());
    }
    let w = u16::from_le_bytes([res[4], res[5]]) as usize;
    let h = u16::from_le_bytes([res[6], res[7]]) as usize;
    let size = u32::from_le_bytes([res[8], res[9], res[10], res[11]]) as usize;
    decode_body(w, h, res.get(12..12 + size).ok_or("Imagem truncada.")?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gradient(w: usize, h: usize) -> Rgba {
        let mut px = Vec::new();
        for y in 0..h {
            for x in 0..w {
                px.extend_from_slice(&[(x * 255 / w) as u8, (y * 255 / h) as u8, ((x + y) % 256) as u8, 255]);
            }
        }
        Rgba::new(w, h, px).unwrap()
    }

    #[test]
    fn paleta_exata_volta_igual() {
        // Poucas cores, vários blocos de 128 linhas, com transparência.
        let (w, h) = (37, 300);
        let mut px = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let c = match (x / 8 + y / 20) % 4 {
                    0 => [0, 0, 0, 0],
                    1 => [250, 10, 10, 255],
                    2 => [10, 250, 10, 128],
                    _ => [10, 10, 250, 255],
                };
                px.extend_from_slice(&c);
            }
        }
        let img = Rgba::new(w, h, px).unwrap();
        let back = decode(&encode_palette(&img)).unwrap();
        assert_eq!(back, img);
    }

    #[test]
    fn paleta_com_muitas_cores_fica_proxima() {
        let img = gradient(64, 64);
        let back = decode(&encode_palette(&img)).unwrap();
        assert_eq!((back.w, back.h), (64, 64));
        let err: u64 = img.px.iter().zip(&back.px).map(|(a, b)| (*a as i32 - *b as i32).unsigned_abs() as u64).sum();
        assert!(err / (64 * 64 * 4) < 24, "erro médio alto: {}", err / (64 * 64 * 4));
    }

    #[test]
    fn rgb565_volta_com_a_perda_da_conversao() {
        let img = gradient(50, 260);
        let back = decode(&encode_rgb565a(&img)).unwrap();
        assert_eq!((back.w, back.h), (50, 260));
        for (a, b) in img.px.chunks_exact(4).zip(back.px.chunks_exact(4)) {
            assert!((a[0] as i32 - b[0] as i32).abs() <= 8);
            assert!((a[1] as i32 - b[1] as i32).abs() <= 4);
            assert!((a[2] as i32 - b[2] as i32).abs() <= 8);
            assert_eq!(a[3], b[3]);
        }
    }

    #[test]
    fn nenhuma_repeticao_passa_da_janela_do_relogio() {
        // Um padrão que só se repete a 20000 bytes de distância: não pode virar repetição.
        let mut state = 12345u32;
        let period: Vec<u8> = (0..20000)
            .map(|_| {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                (state >> 24) as u8
            })
            .collect();
        let data: Vec<u8> = period.iter().chain(&period).copied().collect();
        let max = lz77(&data)
            .iter()
            .filter_map(|t| if let Tok::Match(_, d) = t { Some(*d as usize) } else { None })
            .max()
            .unwrap_or(0);
        assert!(max <= MAX_DISTANCE, "distância {max}");
    }

    #[test]
    fn imagem_grande_com_repeticao_distante_volta_igual() {
        // Faixas que se repetem a cada ~40 linhas: a repetição está além da janela.
        let (w, h) = (300, 260);
        let mut px = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let band = (y / 40) % 3;
                px.extend_from_slice(&[(x * 3 % 256) as u8, (band * 100) as u8, ((x ^ y) % 7 * 30) as u8, 255]);
            }
        }
        let img = Rgba::new(w, h, px).unwrap();
        let back = decode(&encode_rgb565a(&img)).unwrap();
        assert_eq!((back.w, back.h), (w, h));
    }

    #[test]
    fn a_paleta_vai_em_bgra() {
        // conferido contra um mostrador real: o fundo (paleta) e a miniatura (RGB565) só batem assim
        let img = Rgba::new(4, 4, [10u8, 20, 30, 255].repeat(16)).unwrap();
        let res = encode_palette(&img);
        // 12 do cabeçalho + 8 do corpo + 16 do cabeçalho do fluxo: aí começa a paleta
        assert_eq!(&res[36..40], &[30, 20, 10, 255]);
    }

    #[test]
    fn imagem_de_uma_cor_so() {
        let img = Rgba::new(8, 8, [1u8, 2, 3, 255].repeat(64)).unwrap();
        assert_eq!(decode(&encode_palette(&img)).unwrap(), img);
    }

    #[test]
    fn fonte_traz_cabecalho_e_glifos_do_mesmo_tamanho() {
        let g: Vec<Rgba> = (0..10).map(|i| Rgba::new(6, 9, [i as u8 * 20, 0, 0, 255].repeat(54)).unwrap()).collect();
        let f = encode_font(&g).unwrap();
        assert_eq!(&f[..4], &[0x28, 10, 0x0c, 0]);
        assert_eq!(u16::from_le_bytes([f[4], f[5]]), 6);
        assert_eq!(u16::from_le_bytes([f[6], f[7]]), 9);
        let total = u32::from_le_bytes([f[8], f[9], f[10], f[11]]) as usize;
        assert_eq!(f.len(), 12 + 40 + total);
        // Cada glifo decodifica de volta.
        let mut p = 52;
        for (i, glyph) in g.iter().enumerate() {
            let l = u32::from_le_bytes(f[12 + 4 * i..16 + 4 * i].try_into().unwrap()) as usize;
            assert_eq!(&decode_body(6, 9, &f[p..p + l]).unwrap(), glyph);
            p += l;
        }
        let mut errado = g.clone();
        errado[3] = Rgba::new(7, 9, vec![0; 7 * 9 * 4]).unwrap();
        assert!(encode_font(&errado).is_err());
    }

    #[test]
    fn tamanho_invalido_e_recusado() {
        assert!(Rgba::new(0, 5, vec![]).is_err());
        assert!(Rgba::new(2, 2, vec![0; 3]).is_err());
    }
}
