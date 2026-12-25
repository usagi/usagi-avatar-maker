import test from "node:test";
import assert from "node:assert/strict";
import { recompressPng, compressVrm } from "./vrm-compression.js";

function crc32(bytes, start = 0, end = bytes.length) {
  let c = 0xffffffff;
  for (let i = start; i < end; i++) {
    c ^= bytes[i];
    for (let k = 0; k < 8; k++) c = (c & 1) ? (0xedb88320 ^ (c >>> 1)) : (c >>> 1);
  }
  return (c ^ 0xffffffff) >>> 0;
}

function adler32(bytes) {
  let a = 1, b = 0;
  for (let i = 0; i < bytes.length; i++) { a = (a + bytes[i]) % 65521; b = (b + a) % 65521; }
  return ((b << 16) | a) >>> 0;
}

function chunk(type, data) {
  const out = new Uint8Array(12 + data.length);
  const v = new DataView(out.buffer);
  v.setUint32(0, data.length, false);
  for (let i = 0; i < 4; i++) out[4 + i] = type.charCodeAt(i);
  out.set(data, 8);
  v.setUint32(8 + data.length, crc32(out, 4, 8 + data.length), false);
  return out;
}

// Create a stored (uncompressed zlib) RGBA PNG matching bake::png in Rust.
function makeStoredRgbaPng(width, height, pixelFn) {
  const raw = new Uint8Array(height * (width * 4 + 1));
  for (let y = 0; y < height; y++) {
    let off = y * (width * 4 + 1);
    raw[off++] = 0; // filter None
    for (let x = 0; x < width; x++) {
      const [r, g, b, a] = pixelFn(x, y);
      raw[off++] = r; raw[off++] = g; raw[off++] = b; raw[off++] = a;
    }
  }
  const blocks = [];
  for (let p = 0; p < raw.length; p += 65535) {
    const slice = raw.subarray(p, Math.min(p + 65535, raw.length));
    const last = p + 65535 >= raw.length ? 1 : 0;
    const hdr = new Uint8Array([last, slice.length & 0xff, (slice.length >> 8) & 0xff, (~slice.length) & 0xff, ((~slice.length) >> 8) & 0xff]);
    blocks.push(hdr, slice);
  }
  const idatLen = 2 + blocks.reduce((s, x) => s + x.length, 0) + 4;
  const idat = new Uint8Array(idatLen);
  idat[0] = 0x78; idat[1] = 0x01;
  let pos = 2;
  for (const b of blocks) { idat.set(b, pos); pos += b.length; }
  new DataView(idat.buffer).setUint32(pos, adler32(raw), false);
  const ihdr = new Uint8Array(13);
  const iv = new DataView(ihdr.buffer);
  iv.setUint32(0, width, false);
  iv.setUint32(4, height, false);
  ihdr[8] = 8; ihdr[9] = 6; // 8-bit RGBA
  return Buffer.concat([
    Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
    chunk("IHDR", ihdr),
    chunk("IDAT", idat),
    chunk("IEND", new Uint8Array(0)),
  ]);
}

async function decodePngPixels(bytes) {
  const v = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const width = v.getUint32(16, false);
  const height = v.getUint32(20, false);
  const colorType = bytes[25];
  const bpp = colorType === 6 ? 4 : 3;
  let off = 8;
  const idats = [];
  while (off + 12 <= bytes.length) {
    const len = v.getUint32(off, false);
    const type = String.fromCharCode(bytes[off + 4], bytes[off + 5], bytes[off + 6], bytes[off + 7]);
    if (type === "IDAT") idats.push(bytes.subarray(off + 8, off + 8 + len));
    off += 12 + len;
  }
  const stream = new Blob(idats).stream().pipeThrough(new DecompressionStream("deflate"));
  const raw = new Uint8Array(await new Response(stream).arrayBuffer());
  const stride = width * bpp;
  const out = new Uint8Array(height * stride);
  const paeth = (a, b, c) => {
    const p = a + b - c;
    const pa = Math.abs(p - a), pb = Math.abs(p - b), pc = Math.abs(p - c);
    return pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
  };
  for (let y = 0; y < height; y++) {
    const f = raw[y * (stride + 1)];
    const src = y * (stride + 1) + 1;
    const dst = y * stride;
    const prev = dst - stride;
    for (let x = 0; x < stride; x++) {
      const a = x >= bpp ? out[dst + x - bpp] : 0;
      const b = y > 0 ? out[prev + x] : 0;
      const c = y > 0 && x >= bpp ? out[prev + x - bpp] : 0;
      const p = f === 0 ? 0 : f === 1 ? a : f === 2 ? b : f === 3 ? ((a + b) >> 1) : paeth(a, b, c);
      out[dst + x] = (raw[src + x] + p) & 0xff;
    }
  }
  return { width, height, colorType, pixels: out };
}

function makeGlb(json, parts) {
  let cursor = 0;
  const padded = [];
  for (const p of parts) {
    const pad = (4 - (cursor % 4)) % 4;
    if (pad) { padded.push(new Uint8Array(pad)); cursor += pad; }
    padded.push(p);
    cursor += p.length;
  }
  const endPad = (4 - (cursor % 4)) % 4;
  if (endPad) { padded.push(new Uint8Array(endPad)); cursor += endPad; }
  const bin = Buffer.concat(padded);
  json.buffers = [{ byteLength: bin.length }];
  const rawJson = Buffer.from(JSON.stringify(json), "utf8");
  const jsonPad = (4 - (rawJson.length % 4)) % 4;
  const paddedJson = Buffer.concat([rawJson, Buffer.alloc(jsonPad, 0x20)]);
  const total = 28 + paddedJson.length + bin.length;
  const out = new Uint8Array(total);
  const v = new DataView(out.buffer);
  v.setUint32(0, 0x46546c67, true);
  v.setUint32(4, 2, true);
  v.setUint32(8, total, true);
  v.setUint32(12, paddedJson.length, true);
  v.setUint32(16, 0x4e4f534a, true);
  out.set(paddedJson, 20);
  v.setUint32(20 + paddedJson.length, bin.length, true);
  v.setUint32(24 + paddedJson.length, 0x004e4942, true);
  out.set(bin, 28 + paddedJson.length);
  return out;
}

test("recompressPng converts opaque RGBA to RGB losslessly and shrinks stored PNG dramatically", async () => {
  const src = makeStoredRgbaPng(128, 128, (x, y) => [x * 2 & 0xff, y * 2 & 0xff, (x + y) & 0xff, 255]);
  const out = await recompressPng(src);
  assert.ok(out.length < src.length / 4, `expected big shrink: ${src.length} -> ${out.length}`);
  const dec = await decodePngPixels(out);
  assert.equal(dec.width, 128);
  assert.equal(dec.height, 128);
  assert.equal(dec.colorType, 2, "opaque RGBA should become lossless RGB");
  for (let y = 0; y < 128; y++) {
    for (let x = 0; x < 128; x++) {
      const i = (y * 128 + x) * 3;
      assert.deepEqual([dec.pixels[i], dec.pixels[i + 1], dec.pixels[i + 2]], [x * 2 & 0xff, y * 2 & 0xff, (x + y) & 0xff]);
    }
  }
});

test("recompressPng preserves alpha channel when any pixel is transparent", async () => {
  const src = makeStoredRgbaPng(64, 64, (x, y) => [x * 4 & 0xff, y * 4 & 0xff, 120, x === 10 && y === 20 ? 128 : 255]);
  const out = await recompressPng(src);
  assert.ok(out.length < src.length);
  const dec = await decodePngPixels(out);
  assert.equal(dec.colorType, 6, "alpha must be preserved");
  assert.equal(dec.pixels[(20 * 64 + 10) * 4 + 3], 128);
  assert.equal(dec.pixels[3], 255);
});

test("compressVrm shrinks embedded PNGs, keeps non-image bufferViews byte-for-byte, and maintains 4-byte alignment", async () => {
  const geom = new Uint8Array([1, 2, 3, 4, 5, 6, 7]);
  const png = makeStoredRgbaPng(128, 128, (x, y) => [(x * 3) & 0xff, (y * 5) & 0xff, 90, 255]);
  const tail = new Uint8Array([0xaa, 0xbb, 0xcc, 0xdd, 0xee]);
  const json = {
    asset: { version: "2.0" },
    bufferViews: [
      { buffer: 0, byteOffset: 0, byteLength: geom.length },
      { buffer: 0, byteOffset: 8, byteLength: png.length },
      { buffer: 0, byteOffset: 8 + Math.ceil(png.length / 4) * 4, byteLength: tail.length },
    ],
    images: [{ name: "Coat", bufferView: 1, mimeType: "image/png" }],
    buffers: [],
  };
  const glb = makeGlb(json, [geom, png, tail]);
  const out = await compressVrm(glb);
  assert.ok(out.length < glb.length);

  const v = new DataView(out.buffer, out.byteOffset, out.byteLength);
  assert.equal(v.getUint32(0, true), 0x46546c67);
  assert.equal(v.getUint32(8, true), out.length);
  const jsonLen = v.getUint32(12, true);
  assert.equal(jsonLen % 4, 0);
  const parsed = JSON.parse(new TextDecoder().decode(out.subarray(20, 20 + jsonLen)));
  const binLen = v.getUint32(20 + jsonLen, true);
  assert.equal(binLen % 4, 0);
  assert.equal(parsed.buffers[0].byteLength, binLen);
  const bin = out.subarray(28 + jsonLen, 28 + jsonLen + binLen);

  for (const bv of parsed.bufferViews) assert.equal(bv.byteOffset % 4, 0);
  assert.deepEqual(bin.subarray(parsed.bufferViews[0].byteOffset, parsed.bufferViews[0].byteOffset + geom.length), geom);
  assert.deepEqual(bin.subarray(parsed.bufferViews[2].byteOffset, parsed.bufferViews[2].byteOffset + tail.length), tail);
  assert.ok(parsed.bufferViews[1].byteLength < png.length);
});

test("compressVrm rejects GLB JSON chunk exceeding size limit", async () => {
  const buf = new Uint8Array(32);
  const v = new DataView(buf.buffer);
  v.setUint32(0, 0x46546c67, true);
  v.setUint32(4, 2, true);
  v.setUint32(8, 32, true);
  v.setUint32(12, (8 << 20) + 4, true); // > 8 MiB
  v.setUint32(16, 0x4e4f534a, true);
  await assert.rejects(() => compressVrm(buf), /exceeds size limit/);
});
