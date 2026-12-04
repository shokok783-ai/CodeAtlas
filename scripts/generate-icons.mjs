// Generate CodeAtlas icons with Node's standard library only.
// Original abstract node-graph mark; no third-party artwork.
// Run: node scripts/generate-icons.mjs

import { mkdirSync, writeFileSync } from 'node:fs';
import { deflateSync } from 'node:zlib';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const iconDir = join(root, 'src-tauri', 'icons');

const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n += 1) {
    let c = n;
    for (let k = 0; k < 8; k += 1) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c >>> 0;
  }
  return table;
})();

function crc32(buffer) {
  let c = 0xffffffff;
  for (const byte of buffer) c = CRC_TABLE[(c ^ byte) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const out = Buffer.alloc(12 + data.length);
  out.writeUInt32BE(data.length, 0);
  out.write(type, 4, 4, 'ascii');
  data.copy(out, 8);
  out.writeUInt32BE(crc32(out.subarray(4, 8 + data.length)), 8 + data.length);
  return out;
}

function distance(px, py, ax, ay, bx, by) {
  const vx = bx - ax;
  const vy = by - ay;
  const wx = px - ax;
  const wy = py - ay;
  const len = vx * vx + vy * vy;
  const t = len === 0 ? 0 : Math.max(0, Math.min(1, (wx * vx + wy * vy) / len));
  return Math.hypot(px - (ax + t * vx), py - (ay + t * vy));
}

function png(size) {
  const nodes = [[size * 0.28, size * 0.3], [size * 0.72, size * 0.3], [size * 0.5, size * 0.72]];
  const edges = [[nodes[0], nodes[1]], [nodes[0], nodes[2]], [nodes[1], nodes[2]]];
  const lineWidth = Math.max(1, size / 128);
  const radius = size * 0.075;
  const ring = size * 0.1;
  const raw = Buffer.alloc(size * (size * 4 + 1));
  let offset = 0;
  for (let y = 0; y < size; y += 1) {
    raw[offset] = 0;
    offset += 1;
    const shade = Math.round(6 * (1 - y / size));
    for (let x = 0; x < size; x += 1) {
      let r = 11 + shade;
      let g = 15 + shade;
      let b = 20 + shade;
      if (edges.some(([a, c]) => distance(x, y, a[0], a[1], c[0], c[1]) < lineWidth)) {
        r = 38; g = 96; b = 158;
      }
      for (const [nx, ny] of nodes) {
        const d = Math.hypot(x - nx, y - ny);
        if (d < radius) { r = 77; g = 163; b = 255; }
        else if (d < ring) { r = 30; g = 62; b = 100; }
      }
      raw[offset++] = r; raw[offset++] = g; raw[offset++] = b; raw[offset++] = 255;
    }
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8; ihdr[9] = 6; ihdr[10] = 0; ihdr[11] = 0; ihdr[12] = 0;
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk('IHDR', ihdr),
    chunk('IDAT', deflateSync(raw, { level: 9 })),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

function ico(entries) {
  const header = Buffer.alloc(6);
  header.writeUInt16LE(0, 0); header.writeUInt16LE(1, 2); header.writeUInt16LE(entries.length, 4);
  const directory = Buffer.alloc(16 * entries.length);
  let offset = 6 + directory.length;
  const payloads = [];
  entries.forEach(([size, data], index) => {
    const at = index * 16;
    directory[at] = size >= 256 ? 0 : size;
    directory[at + 1] = directory[at];
    directory[at + 4] = 1;
    directory.writeUInt16LE(32, at + 6);
    directory.writeUInt32LE(data.length, at + 8);
    directory.writeUInt32LE(offset, at + 12);
    offset += data.length;
    payloads.push(data);
  });
  return Buffer.concat([header, directory, ...payloads]);
}

mkdirSync(iconDir, { recursive: true });
const sizes = [16, 32, 48, 128, 256];
const images = new Map(sizes.map((size) => [size, png(size)]));
for (const size of sizes) writeFileSync(join(iconDir, `${size}x${size}.png`), images.get(size));
writeFileSync(join(iconDir, '128x128@2x.png'), images.get(256));
writeFileSync(join(iconDir, 'icon.ico'), ico([16, 32, 48, 256].map((s) => [s, images.get(s)])));
const publicDir = join(root, 'public');
mkdirSync(publicDir, { recursive: true });
writeFileSync(join(publicDir, 'favicon.png'), images.get(32));
console.log(`Generated ${sizes.length + 3} icon files with Node.`);
