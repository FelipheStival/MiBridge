// Converte um PNG 8-bit não-entrelaçado (gray/RGB/RGBA) para RGBA, adicionando alpha=255.
import { readFileSync, writeFileSync } from "node:fs";
import { deflateSync, inflateSync } from "node:zlib";

const [src, dst] = process.argv.slice(2);
const data = readFileSync(src);
let pos = 8, width = 0, height = 0, colorType = 0;
const idat = [];
while (pos < data.length) {
  const len = data.readUInt32BE(pos);
  const type = data.toString("ascii", pos + 4, pos + 8);
  const chunk = data.subarray(pos + 8, pos + 8 + len);
  if (type === "IHDR") { width = chunk.readUInt32BE(0); height = chunk.readUInt32BE(4); colorType = chunk[9]; }
  else if (type === "IDAT") idat.push(chunk);
  else if (type === "IEND") break;
  pos += 12 + len;
}

const channels = { 0: 1, 2: 3, 4: 2, 6: 4 }[colorType];
const raw = inflateSync(Buffer.concat(idat));
const stride = width * channels;
const px = Buffer.alloc(height * stride);
for (let y = 0; y < height; y++) {
  const filter = raw[y * (stride + 1)];
  const row = raw.subarray(y * (stride + 1) + 1, (y + 1) * (stride + 1));
  for (let x = 0; x < stride; x++) {
    const a = x >= channels ? px[y * stride + x - channels] : 0;
    const b = y > 0 ? px[(y - 1) * stride + x] : 0;
    const c = x >= channels && y > 0 ? px[(y - 1) * stride + x - channels] : 0;
    let v = row[x];
    if (filter === 1) v = (v + a) & 255;
    else if (filter === 2) v = (v + b) & 255;
    else if (filter === 3) v = (v + ((a + b) >> 1)) & 255;
    else if (filter === 4) {
      const p = a + b - c, pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c);
      v = (v + (pa <= pb && pa <= pc ? a : pb <= pc ? b : c)) & 255;
    }
    px[y * stride + x] = v;
  }
}

const rgba = Buffer.alloc(width * height * 4);
for (let i = 0; i < width * height; i++) {
  const j = i * channels;
  if (colorType === 0) rgba.set([px[j], px[j], px[j], 255], i * 4);
  else if (colorType === 2) rgba.set([px[j], px[j + 1], px[j + 2], 255], i * 4);
  else if (colorType === 4) rgba.set([px[j], px[j], px[j], px[j + 1]], i * 4);
  else px.copy(rgba, i * 4, j, j + 4);
}

const bpp = 4, strideOut = width * bpp;
const rows = [];
for (let y = 0; y < height; y++) rows.push(Buffer.from([0]), rgba.subarray(y * strideOut, (y + 1) * strideOut));
const crc = (buf) => { let c = ~0; for (let i = 0; i < buf.length; i++) { c ^= buf[i]; for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xEDB88320 & -(c & 1)); } return ~c >>> 0; };
const chunk = (t, buf) => { const l = Buffer.alloc(4); l.writeUInt32BE(buf.length); const tb = Buffer.from(t, "ascii"); const c = Buffer.alloc(4); c.writeUInt32BE(crc(Buffer.concat([tb, buf]))); return Buffer.concat([l, tb, buf, c]); };
const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(width, 0); ihdr.writeUInt32BE(height, 4); ihdr[8] = 8; ihdr[9] = 6;
writeFileSync(dst, Buffer.concat([Buffer.from([0x89,0x50,0x4e,0x47,0x0d,0x0a,0x1a,0x0a]), chunk("IHDR", ihdr), chunk("IDAT", deflateSync(Buffer.concat(rows))), chunk("IEND", Buffer.alloc(0))]));
