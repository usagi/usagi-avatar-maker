// Album backup and restore (format "usagi.album.backup", v1).
// Pure ES module with zero external dependencies, lazy-loaded by album.js.
// Uses a strict Store-only (method 0) ZIP container so backups can be created
// and verified in browsers and Node.js without third-party libraries or async
// yields inside IndexedDB readwrite transactions.
import { readAvatar } from "./avatar-data.js";

export const BACKUP_FORMAT = "usagi.album.backup";
export const BACKUP_VERSION = 1;
export const MAX_PHOTOS = 500;
export const MAX_MANIFEST_BYTES = 8 * 1024 * 1024;
export const MAX_IMAGE_BYTES = 16 * 1024 * 1024;
export const MAX_TOTAL_UNPACKED_BYTES = 256 * 1024 * 1024;

const PHOTO_ID_RE = /^p-[0-9a-f]{24}$/;
const RABBIT_ID_RE = /^r-[0-9a-f]{24}$/;
const ENTRY_PATH_RE = /^(manifest\.json|photos\/p-[0-9a-f]{24}\.(webp|png|jpg))$/;
const DATA_URL_RE = /^data:image\/(webp|png|jpeg);base64,([A-Za-z0-9+/=\s]+)$/;
const MIME_TO_EXT = { "image/webp": "webp", "image/png": "png", "image/jpeg": "jpg" };
const EXT_TO_MIME = { webp: "image/webp", png: "image/png", jpg: "image/jpeg" };
const MAX_TIME_MS = 8.64e15;

export class BackupError extends Error {
  constructor(code, message, detail = {}) {
    super(message);
    this.name = "BackupError";
    this.code = code;
    Object.assign(this, detail);
  }
}

const utf8Encoder = new TextEncoder();
const utf8Decoder = new TextDecoder("utf-8", { fatal: true });

// ---- CRC-32 (IEEE 802.3) ----
const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let i = 0; i < 256; i++) {
    let c = i;
    for (let k = 0; k < 8; k++) c = (c & 1) ? (0xedb88320 ^ (c >>> 1)) : (c >>> 1);
    table[i] = c >>> 0;
  }
  return table;
})();

export function crc32(bytes) {
  let c = 0xffffffff;
  for (let i = 0; i < bytes.length; i++) {
    c = CRC_TABLE[(c ^ bytes[i]) & 0xff] ^ (c >>> 8);
  }
  return (c ^ 0xffffffff) >>> 0;
}

// ---- Synchronous SHA-256 (FIPS 180-4) ----
const SHA256_K = new Uint32Array([
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
  0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
  0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
  0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
  0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
  0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
  0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]);
const SHA_W = new Uint32Array(64);

export function sha256Hex(input) {
  const bytes = typeof input === "string" ? utf8Encoder.encode(input) : input;
  const len = bytes.length;
  let h0 = 0x6a09e667, h1 = 0xbb67ae85, h2 = 0x3c6ef372, h3 = 0xa54ff53a;
  let h4 = 0x510e527f, h5 = 0x9b05688c, h6 = 0x1f83d9ab, h7 = 0x5be0cd19;

  const fullBlocksEnd = len & ~63;
  const tailLen = len - fullBlocksEnd;
  const paddedTail = new Uint8Array(tailLen < 56 ? 64 : 128);
  if (tailLen > 0) paddedTail.set(bytes.subarray(fullBlocksEnd));
  paddedTail[tailLen] = 0x80;
  const bitLenHi = Math.floor((len * 8) / 0x100000000);
  const bitLenLo = (len * 8) >>> 0;
  const tv = new DataView(paddedTail.buffer);
  tv.setUint32(paddedTail.length - 8, bitLenHi, false);
  tv.setUint32(paddedTail.length - 4, bitLenLo, false);

  const runBlock = (src, off) => {
    for (let i = 0; i < 16; i++) {
      const p = off + i * 4;
      SHA_W[i] = ((src[p] << 24) | (src[p + 1] << 16) | (src[p + 2] << 8) | src[p + 3]) >>> 0;
    }
    for (let i = 16; i < 64; i++) {
      const x = SHA_W[i - 15];
      const y = SHA_W[i - 2];
      const s0 = (((x >>> 7) | (x << 25)) ^ ((x >>> 18) | (x << 14)) ^ (x >>> 3)) >>> 0;
      const s1 = (((y >>> 17) | (y << 15)) ^ ((y >>> 19) | (y << 13)) ^ (y >>> 10)) >>> 0;
      SHA_W[i] = (SHA_W[i - 16] + s0 + SHA_W[i - 7] + s1) >>> 0;
    }
    let a = h0, b = h1, c = h2, d = h3, e = h4, f = h5, g = h6, h = h7;
    for (let i = 0; i < 64; i++) {
      const S1 = (((e >>> 6) | (e << 26)) ^ ((e >>> 11) | (e << 21)) ^ ((e >>> 25) | (e << 7))) >>> 0;
      const ch = ((e & f) ^ (~e & g)) >>> 0;
      const t1 = (h + S1 + ch + SHA256_K[i] + SHA_W[i]) >>> 0;
      const S0 = (((a >>> 2) | (a << 30)) ^ ((a >>> 13) | (a << 19)) ^ ((a >>> 22) | (a << 10))) >>> 0;
      const maj = ((a & b) ^ (a & c) ^ (b & c)) >>> 0;
      const t2 = (S0 + maj) >>> 0;
      h = g; g = f; f = e; e = (d + t1) >>> 0;
      d = c; c = b; b = a; a = (t1 + t2) >>> 0;
    }
    h0 = (h0 + a) >>> 0; h1 = (h1 + b) >>> 0; h2 = (h2 + c) >>> 0; h3 = (h3 + d) >>> 0;
    h4 = (h4 + e) >>> 0; h5 = (h5 + f) >>> 0; h6 = (h6 + g) >>> 0; h7 = (h7 + h) >>> 0;
  };

  for (let off = 0; off < fullBlocksEnd; off += 64) runBlock(bytes, off);
  for (let off = 0; off < paddedTail.length; off += 64) runBlock(paddedTail, off);

  return [h0, h1, h2, h3, h4, h5, h6, h7].map(n => n.toString(16).padStart(8, "0")).join("");
}

// ---- Canonical JSON & Base64 helpers ----
export function canonicalJson(value) {
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  if (Array.isArray(value)) return "[" + value.map(v => (v === undefined ? "null" : canonicalJson(v))).join(",") + "]";
  const keys = Object.keys(value).filter(k => value[k] !== undefined).sort();
  return "{" + keys.map(k => JSON.stringify(k) + ":" + canonicalJson(value[k])).join(",") + "}";
}

function bytesToBase64(bytes) {
  if (typeof Buffer !== "undefined") return Buffer.from(bytes.buffer, bytes.byteOffset, bytes.byteLength).toString("base64");
  const parts = [];
  const step = 0x8000;
  for (let i = 0; i < bytes.length; i += step) {
    parts.push(String.fromCharCode(...bytes.subarray(i, i + step)));
  }
  return btoa(parts.join(""));
}

function base64ToBytes(text) {
  const clean = text.replace(/\s+/g, "");
  if (typeof Buffer !== "undefined") {
    const buf = Buffer.from(clean, "base64");
    return new Uint8Array(buf.buffer, buf.byteOffset, buf.byteLength).slice();
  }
  const binary = atob(clean);
  const out = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i++) out[i] = binary.charCodeAt(i);
  return out;
}

function detectImageMime(bytes) {
  if (bytes.length >= 12 &&
      bytes[0] === 0x52 && bytes[1] === 0x49 && bytes[2] === 0x46 && bytes[3] === 0x46 &&
      bytes[8] === 0x57 && bytes[9] === 0x45 && bytes[10] === 0x42 && bytes[11] === 0x50) {
    return "image/webp";
  }
  if (bytes.length >= 8 &&
      bytes[0] === 0x89 && bytes[1] === 0x50 && bytes[2] === 0x4e && bytes[3] === 0x47 &&
      bytes[4] === 0x0d && bytes[5] === 0x0a && bytes[6] === 0x1a && bytes[7] === 0x0a) {
    return "image/png";
  }
  if (bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) {
    return "image/jpeg";
  }
  return null;
}

function decodeDataUrl(url) {
  if (typeof url !== "string") throw new BackupError("CORRUPT_BACKUP", "Invalid image data URL");
  const match = DATA_URL_RE.exec(url);
  if (!match) throw new BackupError("CORRUPT_BACKUP", "Unsupported image data URL format");
  const mime = "image/" + match[1];
  let bytes;
  try { bytes = base64ToBytes(match[2]); }
  catch { throw new BackupError("CORRUPT_BACKUP", "Invalid base64 image data"); }
  if (!bytes.length || bytes.length > MAX_IMAGE_BYTES) {
    throw new BackupError("CORRUPT_BACKUP", "Image size out of bounds");
  }
  const detected = detectImageMime(bytes);
  if (detected !== mime) {
    throw new BackupError("CORRUPT_BACKUP", `Image header mismatch: expected ${mime}`);
  }
  return { mime, bytes };
}

function ownerOf(page) {
  return page.albumId ?? page.id;
}

function isReadableRecord(page) {
  return Boolean(
    page &&
    page.avatar &&
    Number.isSafeInteger(page.id) &&
    Number.isSafeInteger(ownerOf(page)) &&
    Number.isFinite(page.time) &&
    Math.abs(page.time) <= MAX_TIME_MS &&
    (page.avatar.name == null || typeof page.avatar.name === "string") &&
    typeof page.picture === "string" &&
    /^data:image\/(webp|png|jpeg);base64,/.test(page.picture)
  );
}

const chronological = (a, b) => a.time - b.time || a.id - b.id;

export function derivePhotoId({ avatar, time, mime, imageSha256 }) {
  const payload = canonicalJson({ avatar, time, mime, sha256: imageSha256 });
  return "p-" + sha256Hex(payload).slice(0, 24);
}

export function deriveRabbitId(firstPhotoId) {
  return "r-" + sha256Hex("uam.rabbit.v1:" + firstPhotoId).slice(0, 24);
}

function resolveGroupIdentities(records) {
  const groups = new Map();
  for (const page of records) {
    const owner = ownerOf(page);
    if (!groups.has(owner)) groups.set(owner, []);
    groups.get(owner).push(page);
  }
  const byLocalId = new Map();
  for (const [owner, group] of groups) {
    group.sort(chronological);
    const prepared = group.map(page => {
      const avatar = readAvatar(page.avatar);
      const { mime, bytes } = decodeDataUrl(page.picture);
      const imageSha256 = sha256Hex(bytes);
      const photoId = (typeof page.photoId === "string" && PHOTO_ID_RE.test(page.photoId))
        ? page.photoId
        : derivePhotoId({ avatar, time: page.time, mime, imageSha256 });
      return { page, owner, avatar, mime, bytes, imageSha256, photoId };
    });
    const storedRabbitId = prepared
      .map(item => item.page.rabbitId)
      .find(id => typeof id === "string" && RABBIT_ID_RE.test(id));
    const origin = prepared.find(item => !item.page.refiled) ?? prepared[0];
    const rabbitId = storedRabbitId ?? deriveRabbitId(origin.photoId);
    for (const item of prepared) {
      byLocalId.set(item.page.id, { ...item, rabbitId });
    }
  }
  return byLocalId;
}

// ---- Store-only ZIP encoder & strict decoder ----
function dosDateTime(date = new Date()) {
  const year = Math.min(2107, Math.max(1980, date.getUTCFullYear()));
  const dosDate = ((year - 1980) << 9) | ((date.getUTCMonth() + 1) << 5) | date.getUTCDate();
  const dosTime = (date.getUTCHours() << 11) | (date.getUTCMinutes() << 5) | (date.getUTCSeconds() >> 1);
  return { dosDate, dosTime };
}

function encodeZipStore(files, timestamp = new Date()) {
  const { dosDate, dosTime } = dosDateTime(timestamp);
  const localParts = [];
  const centralParts = [];
  let offset = 0;

  for (const file of files) {
    const nameBytes = utf8Encoder.encode(file.name);
    const data = file.bytes;
    const crc = crc32(data);

    const local = new Uint8Array(30 + nameBytes.length);
    const lv = new DataView(local.buffer);
    lv.setUint32(0, 0x04034b50, true);
    lv.setUint16(4, 20, true); // version needed: 2.0
    lv.setUint16(6, 0x0800, true); // UTF-8 flag
    lv.setUint16(8, 0, true); // method: Store
    lv.setUint16(10, dosTime, true);
    lv.setUint16(12, dosDate, true);
    lv.setUint32(14, crc, true);
    lv.setUint32(18, data.length, true);
    lv.setUint32(22, data.length, true);
    lv.setUint16(26, nameBytes.length, true);
    lv.setUint16(28, 0, true);
    local.set(nameBytes, 30);

    const central = new Uint8Array(46 + nameBytes.length);
    const cv = new DataView(central.buffer);
    cv.setUint32(0, 0x02014b50, true);
    cv.setUint16(4, 20, true); // version made by
    cv.setUint16(6, 20, true); // version needed
    cv.setUint16(8, 0x0800, true); // UTF-8 flag
    cv.setUint16(10, 0, true); // method: Store
    cv.setUint16(12, dosTime, true);
    cv.setUint16(14, dosDate, true);
    cv.setUint32(16, crc, true);
    cv.setUint32(20, data.length, true);
    cv.setUint32(24, data.length, true);
    cv.setUint16(28, nameBytes.length, true);
    cv.setUint16(30, 0, true);
    cv.setUint16(32, 0, true);
    cv.setUint16(34, 0, true);
    cv.setUint16(36, 0, true);
    cv.setUint32(38, 0, true);
    cv.setUint32(42, offset, true);
    central.set(nameBytes, 46);

    localParts.push(local, data);
    centralParts.push(central);
    offset += local.length + data.length;
  }

  const cdOffset = offset;
  let cdSize = 0;
  for (const part of centralParts) cdSize += part.length;

  const eocd = new Uint8Array(22);
  const ev = new DataView(eocd.buffer);
  ev.setUint32(0, 0x06054b50, true);
  ev.setUint16(4, 0, true);
  ev.setUint16(6, 0, true);
  ev.setUint16(8, files.length, true);
  ev.setUint16(10, files.length, true);
  ev.setUint32(12, cdSize, true);
  ev.setUint32(16, cdOffset, true);
  ev.setUint16(20, 0, true);

  const total = cdOffset + cdSize + eocd.length;
  const out = new Uint8Array(total);
  let pos = 0;
  for (const part of localParts) { out.set(part, pos); pos += part.length; }
  for (const part of centralParts) { out.set(part, pos); pos += part.length; }
  out.set(eocd, pos);
  return out;
}

function toUint8Array(input) {
  if (input instanceof Uint8Array) return input;
  if (input instanceof ArrayBuffer) return new Uint8Array(input);
  if (ArrayBuffer.isView(input)) return new Uint8Array(input.buffer, input.byteOffset, input.byteLength);
  throw new BackupError("CORRUPT_BACKUP", "Backup input must be binary bytes");
}

function decodeZipStoreStrict(rawInput) {
  const bytes = toUint8Array(rawInput);
  if (bytes.length < 22) throw new BackupError("CORRUPT_BACKUP", "ZIP file is too short");
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);

  // Locate EOCD record inside trailing comment range.
  const minPos = Math.max(0, bytes.length - 22 - 65535);
  let eocdPos = -1;
  for (let p = bytes.length - 22; p >= minPos; p--) {
    if (view.getUint32(p, true) === 0x06054b50) {
      const commentLen = view.getUint16(p + 20, true);
      if (p + 22 + commentLen === bytes.length) {
        eocdPos = p;
        break;
      }
    }
  }
  if (eocdPos < 0) throw new BackupError("CORRUPT_BACKUP", "Missing ZIP end-of-central-directory record");

  const disk = view.getUint16(eocdPos + 4, true);
  const cdDisk = view.getUint16(eocdPos + 6, true);
  const entriesOnDisk = view.getUint16(eocdPos + 8, true);
  const totalEntries = view.getUint16(eocdPos + 10, true);
  const cdSize = view.getUint32(eocdPos + 12, true);
  const cdOffset = view.getUint32(eocdPos + 16, true);

  if (disk !== 0 || cdDisk !== 0 || entriesOnDisk !== totalEntries) {
    throw new BackupError("CORRUPT_BACKUP", "Multi-disk ZIP archives are not supported");
  }
  if (totalEntries === 0xffff || cdSize === 0xffffffff || cdOffset === 0xffffffff) {
    throw new BackupError("CORRUPT_BACKUP", "ZIP64 archives are not supported");
  }
  if (totalEntries > MAX_PHOTOS + 1) {
    throw new BackupError("CORRUPT_BACKUP", `Too many archive entries: ${totalEntries}`);
  }
  if (cdOffset > eocdPos || cdOffset + cdSize !== eocdPos) {
    throw new BackupError("CORRUPT_BACKUP", "Central directory bounds are invalid");
  }

  const files = new Map();
  let cursor = cdOffset;
  let totalUnpacked = 0;

  for (let i = 0; i < totalEntries; i++) {
    if (cursor + 46 > eocdPos || view.getUint32(cursor, true) !== 0x02014b50) {
      throw new BackupError("CORRUPT_BACKUP", "Invalid central directory header");
    }
    const flags = view.getUint16(cursor + 8, true);
    const method = view.getUint16(cursor + 10, true);
    const crcExpected = view.getUint32(cursor + 16, true);
    const compSize = view.getUint32(cursor + 20, true);
    const uncompSize = view.getUint32(cursor + 24, true);
    const nameLen = view.getUint16(cursor + 28, true);
    const extraLen = view.getUint16(cursor + 30, true);
    const commentLen = view.getUint16(cursor + 32, true);
    const localOffset = view.getUint32(cursor + 42, true);

    if ((flags & 0x0001) !== 0 || (flags & 0x0008) !== 0) {
      throw new BackupError("CORRUPT_BACKUP", "Encrypted or streamed ZIP entries are not allowed");
    }
    if (method !== 0) {
      throw new BackupError("UNSUPPORTED_METHOD", `Unsupported ZIP compression method: ${method}`);
    }
    if (compSize !== uncompSize) {
      throw new BackupError("CORRUPT_BACKUP", "Compressed size mismatch in Store-only ZIP");
    }

    const nameStart = cursor + 46;
    const nameEnd = nameStart + nameLen;
    if (nameEnd + extraLen + commentLen > eocdPos) {
      throw new BackupError("CORRUPT_BACKUP", "Truncated central directory entry");
    }
    let name;
    try { name = utf8Decoder.decode(bytes.subarray(nameStart, nameEnd)); }
    catch { throw new BackupError("CORRUPT_BACKUP", "Invalid UTF-8 file name in ZIP"); }
    cursor = nameEnd + extraLen + commentLen;

    if (name.includes("..") || name.includes("\\") || name.startsWith("/") || name.includes("\0")) {
      throw new BackupError("INVALID_PATH", `Unsafe path in backup: ${name}`);
    }
    if (!ENTRY_PATH_RE.test(name)) {
      throw new BackupError("INVALID_PATH", `Unexpected file in backup: ${name}`);
    }
    if (files.has(name)) {
      throw new BackupError("CORRUPT_BACKUP", `Duplicate file in backup: ${name}`);
    }

    const maxSize = name === "manifest.json" ? MAX_MANIFEST_BYTES : MAX_IMAGE_BYTES;
    if (uncompSize > maxSize) {
      throw new BackupError("CORRUPT_BACKUP", `Entry exceeds size limit: ${name}`);
    }
    totalUnpacked += uncompSize;
    if (totalUnpacked > MAX_TOTAL_UNPACKED_BYTES) {
      throw new BackupError("CORRUPT_BACKUP", "Backup exceeds maximum unpacked size");
    }

    // Verify corresponding local file header.
    if (localOffset + 30 > cdOffset || view.getUint32(localOffset, true) !== 0x04034b50) {
      throw new BackupError("CORRUPT_BACKUP", `Invalid local file header for: ${name}`);
    }
    const lfFlags = view.getUint16(localOffset + 6, true);
    const lfMethod = view.getUint16(localOffset + 8, true);
    const lfCrc = view.getUint32(localOffset + 14, true);
    const lfComp = view.getUint32(localOffset + 18, true);
    const lfUncomp = view.getUint32(localOffset + 22, true);
    const lfNameLen = view.getUint16(localOffset + 26, true);
    const lfExtraLen = view.getUint16(localOffset + 28, true);
    if ((lfFlags & 0x0001) !== 0 || (lfFlags & 0x0008) !== 0 || lfMethod !== 0) {
      throw new BackupError("CORRUPT_BACKUP", `Invalid local header flags/method for: ${name}`);
    }
    if (lfCrc !== crcExpected || lfComp !== compSize || lfUncomp !== uncompSize || lfNameLen !== nameLen) {
      throw new BackupError("CORRUPT_BACKUP", `Local/central header mismatch for: ${name}`);
    }
    const lfNameStart = localOffset + 30;
    const dataStart = lfNameStart + lfNameLen + lfExtraLen;
    const dataEnd = dataStart + uncompSize;
    if (dataEnd > cdOffset) {
      throw new BackupError("CORRUPT_BACKUP", `Truncated file data for: ${name}`);
    }
    const lfName = utf8Decoder.decode(bytes.subarray(lfNameStart, lfNameStart + lfNameLen));
    if (lfName !== name) {
      throw new BackupError("CORRUPT_BACKUP", `Local/central filename mismatch for: ${name}`);
    }
    const data = bytes.slice(dataStart, dataEnd);
    const crcActual = crc32(data);
    if (crcActual !== crcExpected) {
      throw new BackupError("CORRUPT_BACKUP", `CRC-32 mismatch for: ${name}`);
    }
    files.set(name, data);
  }

  if (cursor !== eocdPos) {
    throw new BackupError("CORRUPT_BACKUP", "Trailing bytes after central directory");
  }
  return files;
}

// ---- Public backup API ----
export function buildAlbumBackup(records, { onlyOwnerId = null, now = new Date() } = {}) {
  if (!Array.isArray(records)) throw new BackupError("INVALID_RECORD", "Records must be an array");
  const scoped = onlyOwnerId == null
    ? records
    : records.filter(page => page && Number.isSafeInteger(ownerOf(page)) && ownerOf(page) === onlyOwnerId);

  const valid = [];
  let skipped = 0;
  for (const page of scoped) {
    if (!isReadableRecord(page)) { skipped++; continue; }
    try {
      readAvatar(page.avatar);
      decodeDataUrl(page.picture);
      valid.push(page);
    } catch {
      skipped++;
    }
  }

  if (valid.length > MAX_PHOTOS) {
    throw new BackupError("TOO_MANY_PHOTOS", `Cannot export more than ${MAX_PHOTOS} photos at once`, { count: valid.length, max: MAX_PHOTOS });
  }

  const resolvedMap = resolveGroupIdentities(valid);
  const items = [...resolvedMap.values()].sort((a, b) => chronological(a.page, b.page));

  const entries = [];
  const files = [];
  const seenPhotoIds = new Set();
  const rabbitIds = new Set();
  let totalImageBytes = 0;

  for (const item of items) {
    if (seenPhotoIds.has(item.photoId)) {
      throw new BackupError("DUPLICATE_PHOTO_ID", `Duplicate photoId detected: ${item.photoId}`);
    }
    seenPhotoIds.add(item.photoId);
    rabbitIds.add(item.rabbitId);

    const ext = MIME_TO_EXT[item.mime];
    const filePath = `photos/${item.photoId}.${ext}`;
    entries.push({
      photoId: item.photoId,
      rabbitId: item.rabbitId,
      time: item.page.time,
      refiled: Boolean(item.page.refiled),
      avatar: item.avatar,
      file: filePath,
      mime: item.mime,
      bytes: item.bytes.length,
      sha256: item.imageSha256,
    });
    files.push({ name: filePath, bytes: item.bytes });
    totalImageBytes += item.bytes.length;
    if (totalImageBytes > MAX_TOTAL_UNPACKED_BYTES - MAX_MANIFEST_BYTES) {
      throw new BackupError("SIZE_LIMIT_EXCEEDED", "Total image size exceeds backup limit");
    }
  }

  const entriesSha256 = sha256Hex(canonicalJson(entries));
  const manifest = {
    format: BACKUP_FORMAT,
    version: BACKUP_VERSION,
    createdAt: now.toISOString(),
    count: entries.length,
    rabbitCount: rabbitIds.size,
    totalImageBytes,
    entriesSha256,
    entries,
  };
  const manifestBytes = utf8Encoder.encode(JSON.stringify(manifest));
  if (manifestBytes.length > MAX_MANIFEST_BYTES) {
    throw new BackupError("SIZE_LIMIT_EXCEEDED", "Manifest exceeds size limit");
  }

  const zipBytes = encodeZipStore([{ name: "manifest.json", bytes: manifestBytes }, ...files], now);
  return { bytes: zipBytes, manifest, skipped };
}

export function parseAlbumBackup(rawBytes) {
  const files = decodeZipStoreStrict(rawBytes);
  const manifestBytes = files.get("manifest.json");
  if (!manifestBytes) throw new BackupError("CORRUPT_BACKUP", "Missing manifest.json in backup");
  files.delete("manifest.json");

  let manifest;
  try { manifest = JSON.parse(utf8Decoder.decode(manifestBytes)); }
  catch { throw new BackupError("CORRUPT_BACKUP", "Invalid manifest JSON"); }

  if (!manifest || typeof manifest !== "object" || Array.isArray(manifest)) {
    throw new BackupError("CORRUPT_BACKUP", "Manifest must be a JSON object");
  }
  if (manifest.format !== BACKUP_FORMAT) {
    throw new BackupError("CORRUPT_BACKUP", "Not an album backup file");
  }
  if (manifest.version !== BACKUP_VERSION) {
    throw new BackupError(
      "UNSUPPORTED_VERSION",
      `Unsupported backup version: ${manifest.version}`,
      { version: manifest.version }
    );
  }
  if (!Array.isArray(manifest.entries) || manifest.entries.length > MAX_PHOTOS) {
    throw new BackupError("CORRUPT_BACKUP", "Invalid backup entries list");
  }
  if (manifest.count !== manifest.entries.length) {
    throw new BackupError("CORRUPT_BACKUP", "Manifest entry count mismatch");
  }
  if (typeof manifest.entriesSha256 !== "string" || !/^[0-9a-f]{64}$/.test(manifest.entriesSha256)) {
    throw new BackupError("CORRUPT_BACKUP", "Invalid manifest checksum");
  }
  if (sha256Hex(canonicalJson(manifest.entries)) !== manifest.entriesSha256) {
    throw new BackupError("CORRUPT_BACKUP", "Manifest entries checksum mismatch");
  }

  const parsedEntries = [];
  const seenPhotoIds = new Set();
  const rabbitIds = new Set();
  let totalImageBytes = 0;

  for (const rawEntry of manifest.entries) {
    if (!rawEntry || typeof rawEntry !== "object" || Array.isArray(rawEntry)) {
      throw new BackupError("CORRUPT_BACKUP", "Invalid entry object");
    }
    const { photoId, rabbitId, time, refiled, file, mime, bytes, sha256 } = rawEntry;
    if (typeof photoId !== "string" || !PHOTO_ID_RE.test(photoId)) {
      throw new BackupError("CORRUPT_BACKUP", "Invalid photoId in manifest");
    }
    if (seenPhotoIds.has(photoId)) {
      throw new BackupError("CORRUPT_BACKUP", `Duplicate photoId in manifest: ${photoId}`);
    }
    seenPhotoIds.add(photoId);
    if (typeof rabbitId !== "string" || !RABBIT_ID_RE.test(rabbitId)) {
      throw new BackupError("CORRUPT_BACKUP", "Invalid rabbitId in manifest");
    }
    rabbitIds.add(rabbitId);
    if (!Number.isFinite(time) || Math.abs(time) > MAX_TIME_MS) {
      throw new BackupError("CORRUPT_BACKUP", "Invalid photo timestamp");
    }
    if (typeof refiled !== "boolean") {
      throw new BackupError("CORRUPT_BACKUP", "Invalid refiled flag");
    }
    if (typeof mime !== "string" || !Object.hasOwn(MIME_TO_EXT, mime)) {
      throw new BackupError("CORRUPT_BACKUP", `Unsupported image MIME type: ${mime}`);
    }
    const expectedPath = `photos/${photoId}.${MIME_TO_EXT[mime]}`;
    if (file !== expectedPath) {
      throw new BackupError("INVALID_PATH", `Entry path mismatch: ${file}`);
    }
    const imageBytes = files.get(file);
    if (!imageBytes) {
      throw new BackupError("CORRUPT_BACKUP", `Missing image file in backup: ${file}`);
    }
    files.delete(file);
    if (!Number.isInteger(bytes) || bytes <= 0 || imageBytes.length !== bytes || bytes > MAX_IMAGE_BYTES) {
      throw new BackupError("CORRUPT_BACKUP", `Image size mismatch for: ${file}`);
    }
    if (detectImageMime(imageBytes) !== mime || EXT_TO_MIME[MIME_TO_EXT[mime]] !== mime) {
      throw new BackupError("CORRUPT_BACKUP", `Invalid image header for: ${file}`);
    }
    if (typeof sha256 !== "string" || !/^[0-9a-f]{64}$/.test(sha256)) {
      throw new BackupError("CORRUPT_BACKUP", `Invalid image checksum format for: ${file}`);
    }
    if (sha256Hex(imageBytes) !== sha256) {
      throw new BackupError("CORRUPT_BACKUP", `Image checksum mismatch for: ${file}`);
    }

    let avatar;
    try { avatar = readAvatar(rawEntry.avatar); }
    catch (error) { throw new BackupError("CORRUPT_BACKUP", `Invalid avatar data: ${error.message}`); }

    totalImageBytes += bytes;
    parsedEntries.push({
      photoId,
      rabbitId,
      time,
      refiled,
      avatar,
      mime,
      bytes,
      sha256,
      imageBytes,
    });
  }

  if (files.size > 0) {
    throw new BackupError("CORRUPT_BACKUP", `Unexpected extra files in backup: ${[...files.keys()].join(", ")}`);
  }
  if (manifest.rabbitCount !== rabbitIds.size) {
    throw new BackupError("CORRUPT_BACKUP", "Manifest rabbitCount mismatch");
  }
  if (manifest.totalImageBytes !== totalImageBytes) {
    throw new BackupError("CORRUPT_BACKUP", "Manifest totalImageBytes mismatch");
  }

  return {
    manifest: {
      format: manifest.format,
      version: manifest.version,
      createdAt: typeof manifest.createdAt === "string" ? manifest.createdAt : "",
      count: manifest.count,
      rabbitCount: manifest.rabbitCount,
      totalImageBytes: manifest.totalImageBytes,
      entriesSha256: manifest.entriesSha256,
    },
    entries: parsedEntries,
  };
}

function entryContentDigest(item) {
  return sha256Hex(canonicalJson({
    photoId: item.photoId,
    time: item.time,
    avatar: item.avatar,
    mime: item.mime,
    sha256: item.sha256 ?? item.imageSha256,
  }));
}

function computeExistingFingerprint(records) {
  const tokens = records
    .map(r => {
      if (!r || typeof r !== "object") return "invalid:" + sha256Hex(String(r));
      return sha256Hex(canonicalJson({
        id: r.id ?? null,
        albumId: r.albumId ?? null,
        photoId: r.photoId ?? null,
        rabbitId: r.rabbitId ?? null,
        time: Number.isFinite(r.time) ? r.time : null,
        refiled: Boolean(r.refiled),
        avatar: r.avatar ?? null,
        picture: typeof r.picture === "string" ? sha256Hex(r.picture) : null,
      }));
    })
    .sort();
  return sha256Hex(JSON.stringify(tokens));
}

export function planAlbumRestore(parsed, existingRecords = []) {
  const readable = [];
  for (const record of existingRecords) {
    if (!isReadableRecord(record)) continue;
    try {
      readAvatar(record.avatar);
      decodeDataUrl(record.picture);
      readable.push(record);
    } catch {
      // Unreadable or unknown-schema records stay untouched and cannot be matched.
    }
  }

  const existingResolved = resolveGroupIdentities(readable);
  const existingByPhotoId = new Map();
  const existingOwnerByRabbitId = new Map();
  for (const item of existingResolved.values()) {
    existingByPhotoId.set(item.photoId, item);
    if (!existingOwnerByRabbitId.has(item.rabbitId)) {
      existingOwnerByRabbitId.set(item.rabbitId, item.owner);
    }
  }

  const addedEntries = [];
  const duplicateIds = [];
  const conflictIds = [];
  const rabbitNameMap = new Map();

  for (const entry of parsed.entries) {
    const existing = existingByPhotoId.get(entry.photoId);
    if (existing) {
      const existingDigest = entryContentDigest({
        photoId: existing.photoId,
        rabbitId: existing.rabbitId,
        time: existing.page.time,
        avatar: existing.avatar,
        mime: existing.mime,
        sha256: existing.imageSha256,
      });
      const incomingDigest = entryContentDigest(entry);
      if (existingDigest === incomingDigest) {
        duplicateIds.push(entry.photoId);
        if (
          !existing.page.refiled &&
          (!existing.page.rabbitId || existing.page.rabbitId === entry.rabbitId) &&
          !existingOwnerByRabbitId.has(entry.rabbitId)
        ) {
          existingOwnerByRabbitId.set(entry.rabbitId, existing.owner);
        }
      } else {
        conflictIds.push(entry.photoId);
      }
      continue;
    }
    addedEntries.push(entry);
    rabbitNameMap.set(entry.rabbitId, entry.avatar.name || "");
  }

  const allRabbitNames = [];
  const seenRabbits = new Set();
  for (const entry of parsed.entries) {
    if (seenRabbits.has(entry.rabbitId)) continue;
    seenRabbits.add(entry.rabbitId);
    allRabbitNames.push(entry.avatar.name || "");
  }

  return {
    added: addedEntries.length,
    duplicates: duplicateIds.length,
    conflicts: conflictIds.length,
    photoCount: parsed.entries.length,
    rabbitCount: seenRabbits.size,
    rabbitNames: [...rabbitNameMap.values()],
    allRabbitNames,
    addedEntries,
    duplicateIds,
    conflictIds,
    existingOwnerByRabbitId,
    existingFingerprint: computeExistingFingerprint(existingRecords),
  };
}

/**
 * Commit a planned restore inside a single IndexedDB readwrite transaction.
 * All hashing and conflict checks run synchronously inside the transaction so
 * no non-IDB await can auto-commit it early.
 */
export async function commitAlbumRestore(openDb, parsed, expectedFingerprint) {
  const db = await openDb();
  try {
    return await new Promise((resolve, reject) => {
      let abortError = null;
      let result = { added: 0, duplicates: 0, firstName: "" };
      const tx = db.transaction("pages", "readwrite");
      const store = tx.objectStore("pages");

      tx.oncomplete = () => resolve(result);
      tx.onabort = () => reject(abortError ?? tx.error ?? new DOMException("Transaction aborted", "AbortError"));
      tx.onerror = () => {
        if (!abortError && tx.error) abortError = tx.error;
      };

      const readReq = store.getAll();
      readReq.onsuccess = () => {
        let plan;
        try {
          plan = planAlbumRestore(parsed, readReq.result);
        } catch (err) {
          abortError = err;
          tx.abort();
          return;
        }
        if (plan.existingFingerprint !== expectedFingerprint) {
          abortError = new BackupError("STALE_STATE", "Album changed in another tab before restore");
          tx.abort();
          return;
        }
        if (plan.conflicts > 0) {
          abortError = new BackupError("CONFLICT", `Restore blocked by ${plan.conflicts} conflict(s)`, {
            conflicts: plan.conflicts,
            conflictIds: plan.conflictIds,
          });
          tx.abort();
          return;
        }
        if (plan.added === 0) {
          result = { added: 0, duplicates: plan.duplicates, firstName: "" };
          return;
        }

        const ownerByRabbitId = new Map(plan.existingOwnerByRabbitId);
        const queue = [...plan.addedEntries].sort((a, b) => a.time - b.time || a.photoId.localeCompare(b.photoId));
        const firstName = queue.find(e => e.avatar.name)?.avatar.name || "";
        result = { added: queue.length, duplicates: plan.duplicates, firstName };

        let index = 0;
        const writeNext = () => {
          if (index >= queue.length) return;
          const entry = queue[index++];
          const existingOwner = ownerByRabbitId.get(entry.rabbitId);
          const record = {
            avatar: entry.avatar,
            picture: `data:${entry.mime};base64,${bytesToBase64(entry.imageBytes)}`,
            time: entry.time,
            albumId: existingOwner ?? null,
            refiled: entry.refiled,
            photoId: entry.photoId,
            rabbitId: entry.rabbitId,
          };
          const addReq = store.add(record);
          addReq.onsuccess = () => {
            if (existingOwner === undefined) {
              ownerByRabbitId.set(entry.rabbitId, addReq.result);
            }
            writeNext();
          };
          addReq.onerror = () => {
            if (!abortError && addReq.error) abortError = addReq.error;
          };
        };
        writeNext();
      };
      readReq.onerror = () => {
        if (!abortError && readReq.error) abortError = readReq.error;
      };
    });
  } finally {
    db.close();
  }
}
