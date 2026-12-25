// Lossless PNG recompression for VRM 1.0 (GLB v2) files.
// Pure ES module with zero external dependencies, usable in both browsers and Node.js.
// Converts opaque 8-bit RGBA PNG atlases to 8-bit RGB, applies the PNG Paeth filter,
// compresses with zlib deflate, and rebuilds the GLB BIN chunk with 4-byte alignment.

const PNG_SIG = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let c = i;
    for (let k = 0; k < 8; k++) c = (c & 1) ? (0xedb88320 ^ (c >>> 1)) : (c >>> 1);
    table[i] = c >>> 0;
  }
  return table;
})();

function crc32(bytes, start = 0, end = bytes.length) {
  let c = 0xffffffff;
  for (let i = start; i < end; i++) c = CRC_TABLE[(c ^ bytes[i]) & 0xff] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function paethPredictor(a, b, c) {
  const p = a + b - c;
  const pa = Math.abs(p - a);
  const pb = Math.abs(p - b);
  const pc = Math.abs(p - c);
  if (pa <= pb && pa <= pc) return a;
  if (pb <= pc) return b;
  return c;
}

function pngChunk(typeBytes, data) {
  const out = new Uint8Array(12 + data.length);
  const view = new DataView(out.buffer);
  view.setUint32(0, data.length, false);
  out.set(typeBytes, 4);
  out.set(data, 8);
  view.setUint32(8 + data.length, crc32(out, 4, 8 + data.length), false);
  return out;
}

async function zlibTransform(bytes, stream) {
  const source = new Blob([bytes]).stream().pipeThrough(stream);
  return new Uint8Array(await new Response(source).arrayBuffer());
}

function concatBytes(parts) {
  let total = 0;
  for (const p of parts) total += p.length;
  const out = new Uint8Array(total);
  let off = 0;
  for (const p of parts) { out.set(p, off); off += p.length; }
  return out;
}

function hasPngSig(bytes) {
  if (bytes.length < 8) return false;
  for (let i = 0; i < 8; i++) if (bytes[i] !== PNG_SIG[i]) return false;
  return true;
}

/**
 * Losslessly recompress a PNG buffer.
 * Returns a smaller Uint8Array when recompression saves bytes; otherwise returns the original.
 */
export async function recompressPng(input) {
  const bytes = input instanceof Uint8Array ? input : new Uint8Array(input);
  if (!hasPngSig(bytes)) return bytes;

  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let offset = 8;
  let width = 0, height = 0, bitDepth = 0, colorType = 0, comp = 0, filter = 0, interlace = 0;
  let sawIhdr = false, sawIend = false;
  const idats = [];

  while (offset + 12 <= bytes.length) {
    const len = view.getUint32(offset, false);
    const end = offset + 12 + len;
    if (end > bytes.length) return bytes;
    const type = String.fromCharCode(bytes[offset + 4], bytes[offset + 5], bytes[offset + 6], bytes[offset + 7]);
    const dataStart = offset + 8;
    const dataEnd = dataStart + len;
    if (type === "IHDR") {
      if (len !== 13) return bytes;
      width = view.getUint32(dataStart, false);
      height = view.getUint32(dataStart + 4, false);
      bitDepth = bytes[dataStart + 8];
      colorType = bytes[dataStart + 9];
      comp = bytes[dataStart + 10];
      filter = bytes[dataStart + 11];
      interlace = bytes[dataStart + 12];
      sawIhdr = true;
    } else if (type === "IDAT") {
      idats.push(bytes.subarray(dataStart, dataEnd));
    } else if (type === "IEND") {
      sawIend = true;
      break;
    }
    offset = end;
  }

  // Only handle standard non-interlaced 8-bit RGB (2) or RGBA (6).
  if (!sawIhdr || !sawIend || !idats.length || width === 0 || height === 0) return bytes;
  if (bitDepth !== 8 || (colorType !== 2 && colorType !== 6) || comp !== 0 || filter !== 0 || interlace !== 0) {
    return bytes;
  }

  const srcBpp = colorType === 6 ? 4 : 3;
  const srcStride = width * srcBpp;
  const expectedRawLen = height * (srcStride + 1);
  let raw;
  try {
    raw = await zlibTransform(concatBytes(idats), new DecompressionStream("deflate"));
  } catch {
    return bytes;
  }
  if (raw.length !== expectedRawLen) return bytes;

  // Unfilter scanlines in place.
  const pixels = new Uint8Array(height * srcStride);
  for (let y = 0; y < height; y++) {
    const f = raw[y * (srcStride + 1)];
    const srcOff = y * (srcStride + 1) + 1;
    const dstOff = y * srcStride;
    const prevOff = dstOff - srcStride;
    if (f === 0) {
      pixels.set(raw.subarray(srcOff, srcOff + srcStride), dstOff);
    } else if (f === 1) {
      for (let x = 0; x < srcStride; x++) {
        const a = x >= srcBpp ? pixels[dstOff + x - srcBpp] : 0;
        pixels[dstOff + x] = (raw[srcOff + x] + a) & 0xff;
      }
    } else if (f === 2) {
      for (let x = 0; x < srcStride; x++) {
        const b = y > 0 ? pixels[prevOff + x] : 0;
        pixels[dstOff + x] = (raw[srcOff + x] + b) & 0xff;
      }
    } else if (f === 3) {
      for (let x = 0; x < srcStride; x++) {
        const a = x >= srcBpp ? pixels[dstOff + x - srcBpp] : 0;
        const b = y > 0 ? pixels[prevOff + x] : 0;
        pixels[dstOff + x] = (raw[srcOff + x] + ((a + b) >> 1)) & 0xff;
      }
    } else if (f === 4) {
      for (let x = 0; x < srcStride; x++) {
        const a = x >= srcBpp ? pixels[dstOff + x - srcBpp] : 0;
        const b = y > 0 ? pixels[prevOff + x] : 0;
        const c = (y > 0 && x >= srcBpp) ? pixels[prevOff + x - srcBpp] : 0;
        pixels[dstOff + x] = (raw[srcOff + x] + paethPredictor(a, b, c)) & 0xff;
      }
    } else {
      return bytes;
    }
  }

  // Drop alpha channel losslessly if every pixel is fully opaque.
  let outColorType = colorType;
  let outBpp = srcBpp;
  let outPixels = pixels;
  if (colorType === 6) {
    let allOpaque = true;
    for (let i = 3; i < pixels.length; i += 4) {
      if (pixels[i] !== 255) { allOpaque = false; break; }
    }
    if (allOpaque) {
      outColorType = 2;
      outBpp = 3;
      outPixels = new Uint8Array(width * height * 3);
      for (let s = 0, d = 0; s < pixels.length; s += 4, d += 3) {
        outPixels[d] = pixels[s];
        outPixels[d + 1] = pixels[s + 1];
        outPixels[d + 2] = pixels[s + 2];
      }
    }
  }

  // Apply Paeth filter (4) per scanline.
  const outStride = width * outBpp;
  const filtered = new Uint8Array(height * (outStride + 1));
  for (let y = 0; y < height; y++) {
    const fOff = y * (outStride + 1);
    const dstOff = y * outStride;
    const prevOff = dstOff - outStride;
    filtered[fOff] = 4;
    for (let x = 0; x < outStride; x++) {
      const a = x >= outBpp ? outPixels[dstOff + x - outBpp] : 0;
      const b = y > 0 ? outPixels[prevOff + x] : 0;
      const c = (y > 0 && x >= outBpp) ? outPixels[prevOff + x - outBpp] : 0;
      filtered[fOff + 1 + x] = (outPixels[dstOff + x] - paethPredictor(a, b, c)) & 0xff;
    }
  }

  const deflated = await zlibTransform(filtered, new CompressionStream("deflate"));
  const ihdr = new Uint8Array(13);
  const ihdrView = new DataView(ihdr.buffer);
  ihdrView.setUint32(0, width, false);
  ihdrView.setUint32(4, height, false);
  ihdr[8] = 8;
  ihdr[9] = outColorType;
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;

  const out = concatBytes([
    PNG_SIG,
    pngChunk(new Uint8Array([0x49, 0x48, 0x44, 0x52]), ihdr), // IHDR
    pngChunk(new Uint8Array([0x49, 0x44, 0x41, 0x54]), deflated), // IDAT
    pngChunk(new Uint8Array([0x49, 0x45, 0x4e, 0x44]), new Uint8Array(0)), // IEND
  ]);
  return out.length < bytes.length ? out : bytes;
}

/**
 * Compress embedded PNG images inside a GLB v2 (VRM 1.0) binary buffer losslessly,
 * rebuilding bufferView offsets and chunk lengths with 4-byte alignment.
 */
export async function compressVrm(glbInput) {
  const bytes = glbInput instanceof Uint8Array ? glbInput : new Uint8Array(glbInput);
  if (bytes.length < 28) throw new Error("GLB is too short");
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (view.getUint32(0, true) !== 0x46546c67 || view.getUint32(4, true) !== 2) {
    throw new Error("Expected GLB v2 container");
  }
  const totalLen = view.getUint32(8, true);
  if (totalLen > bytes.length) throw new Error("Truncated GLB container");

  const MAX_GLB_JSON_BYTES = 8 << 20;
  const jsonLen = view.getUint32(12, true);
  if (jsonLen > MAX_GLB_JSON_BYTES) throw new Error("GLB JSON chunk exceeds size limit");
  if (view.getUint32(16, true) !== 0x4e4f534a || 20 + jsonLen + 8 > totalLen) {
    throw new Error("Invalid GLB JSON chunk");
  }
  const jsonText = new TextDecoder("utf-8", { fatal: true }).decode(bytes.subarray(20, 20 + jsonLen));
  const json = JSON.parse(jsonText);

  const binHeaderPos = 20 + jsonLen;
  const binLen = view.getUint32(binHeaderPos, true);
  if (view.getUint32(binHeaderPos + 4, true) !== 0x004e4942 || binHeaderPos + 8 + binLen > totalLen) {
    throw new Error("Invalid GLB BIN chunk");
  }
  const bin = bytes.subarray(binHeaderPos + 8, binHeaderPos + 8 + binLen);

  const views = json.bufferViews;
  const images = json.images;
  if (!Array.isArray(views) || !Array.isArray(images) || !Array.isArray(json.buffers) || !json.buffers.length) {
    return bytes;
  }

  // Identify PNG image bufferViews and recompress each once.
  const replacements = new Map();
  let savedAny = false;
  for (const img of images) {
    if (img?.mimeType !== "image/png" || !Number.isInteger(img.bufferView)) continue;
    const bvIndex = img.bufferView;
    if (replacements.has(bvIndex)) continue;
    const bv = views[bvIndex];
    if (!bv || bv.buffer !== 0) continue;
    const start = bv.byteOffset ?? 0;
    const end = start + bv.byteLength;
    if (start < 0 || end > bin.length) throw new Error("Image bufferView out of bounds");
    const original = bin.subarray(start, end);
    const compressed = await recompressPng(original);
    if (compressed.length < original.length) {
      replacements.set(bvIndex, compressed);
      savedAny = true;
    }
  }
  if (!savedAny) return bytes;

  // Rebuild BIN buffer in bufferView order with 4-byte alignment.
  const parts = [];
  let cursor = 0;
  for (let i = 0; i < views.length; i++) {
    const bv = views[i];
    if (bv.buffer !== 0) continue;
    const pad = (4 - (cursor % 4)) % 4;
    if (pad) { parts.push(new Uint8Array(pad)); cursor += pad; }
    const origStart = bv.byteOffset ?? 0;
    const origSlice = bin.subarray(origStart, origStart + bv.byteLength);
    const data = replacements.get(i) ?? origSlice;
    bv.byteOffset = cursor;
    bv.byteLength = data.length;
    parts.push(data);
    cursor += data.length;
  }
  const endPad = (4 - (cursor % 4)) % 4;
  if (endPad) { parts.push(new Uint8Array(endPad)); cursor += endPad; }
  const newBin = concatBytes(parts);
  json.buffers[0].byteLength = newBin.length;

  const rawJson = new TextEncoder().encode(JSON.stringify(json));
  const jsonPad = (4 - (rawJson.length % 4)) % 4;
  const paddedJson = new Uint8Array(rawJson.length + jsonPad);
  paddedJson.set(rawJson);
  paddedJson.fill(0x20, rawJson.length);

  const outLen = 12 + 8 + paddedJson.length + 8 + newBin.length;
  const out = new Uint8Array(outLen);
  const ov = new DataView(out.buffer);
  ov.setUint32(0, 0x46546c67, true); // glTF
  ov.setUint32(4, 2, true);
  ov.setUint32(8, outLen, true);
  ov.setUint32(12, paddedJson.length, true);
  ov.setUint32(16, 0x4e4f534a, true); // JSON
  out.set(paddedJson, 20);
  ov.setUint32(20 + paddedJson.length, newBin.length, true);
  ov.setUint32(24 + paddedJson.length, 0x004e4942, true); // BIN\0
  out.set(newBin, 28 + paddedJson.length);
  return out;
}
