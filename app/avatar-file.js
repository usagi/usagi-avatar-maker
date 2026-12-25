// Meeting a rabbit from an exported file: find the avatar code inside a .vrm / .glb or a
// .unitypackage. Only the container is read, as far as the code; no script, mesh or texture
// in the file is run or unpacked, and every length is checked before it is used.
// The code itself is checked by decodeAvatar (avatar-data.js).
import { CODE_LIMIT, decodeAvatar } from "./avatar-data.js";

/** The largest glTF description read, and how far into an unpacked package the code is looked for. */
export const JSON_LIMIT = 8 << 20;
export const PACKAGE_SCAN = 4 << 20;
const TEXT_LIMIT = 65536;
const CODE = /^U1\.[A-Za-z0-9_-]+$/;

function accept(code) {
  if (typeof code !== "string" || code.length > CODE_LIMIT || !CODE.test(code)) throw new Error("うさぎのデータが入っていない");
  return code;
}

function fromGlb(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (bytes.length < 20 || view.getUint32(4, true) !== 2 || view.getUint32(16, true) !== 0x4e4f534a) throw new Error("ファイルが壊れている");
  const length = view.getUint32(12, true);
  if (length > JSON_LIMIT || length > bytes.length - 20) throw new Error(length > JSON_LIMIT ? "データが大きすぎる" : "ファイルが壊れている");
  let doc;
  try {
    doc = JSON.parse(new TextDecoder("utf-8", {fatal: true}).decode(bytes.subarray(20, 20 + length)));
  } catch {
    throw new Error("ファイルが壊れている");
  }
  return accept(doc?.extensions?.USAGI_avatar?.data);
}

// The start of the unpacked package, at most `limit` bytes of it.
async function unpackStart(bytes, limit) {
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
  const reader = stream.getReader();
  const chunks = [];
  let size = 0;
  try {
    while (size < limit) {
      const {done, value} = await reader.read();
      if (done) break;
      chunks.push(value);
      size += value.length;
    }
  } catch {
    // A file cut short still gives what came before the cut; nothing at all is a broken file.
    if (!size) throw new Error("ファイルが壊れている");
  }
  reader.cancel().catch(() => {});
  const out = new Uint8Array(Math.min(size, limit));
  let at = 0;
  for (const chunk of chunks) {
    out.set(chunk.subarray(0, out.length - at), at);
    at += Math.min(chunk.length, out.length - at);
  }
  return out;
}

async function fromPackage(bytes) {
  const tar = await unpackStart(bytes, PACKAGE_SCAN);
  const text = new TextDecoder("utf-8");
  // A package holds, per asset, "<guid>/asset" and "<guid>/pathname"; ours is named UsagiAvatar.txt.
  const assets = new Map();
  for (let at = 0; at + 512 <= tar.length;) {
    const header = tar.subarray(at, at + 512);
    if (header.every(b => b === 0)) break;
    const end = header.indexOf(0);
    const name = text.decode(header.subarray(0, end < 0 || end > 100 ? 100 : end));
    const size = parseInt(text.decode(header.subarray(124, 135)), 8);
    if (!Number.isSafeInteger(size) || size < 0) throw new Error("ファイルが壊れている");
    const body = at + 512;
    at = body + Math.ceil(size / 512) * 512;
    if (size > TEXT_LIMIT || body + size > tar.length) continue;
    const [guid, kind] = name.split("/");
    if (kind === "asset") assets.set(guid, tar.subarray(body, body + size));
    if (kind === "pathname" && /(^|\/)UsagiAvatar\.txt$/.test(text.decode(tar.subarray(body, body + size)).split("\n")[0]) && assets.has(guid)) {
      const lines = text.decode(assets.get(guid)).split(/\r?\n/);
      const markerIdx = lines.findIndex(line => /^Avatar data\b/i.test(line.trim()));
      if (markerIdx >= 0) {
        for (let i = markerIdx + 1; i < lines.length; i++) {
          const candidate = lines[i].trim();
          if (!candidate) continue;
          if (CODE.test(candidate)) return accept(candidate);
          break;
        }
      }
      const candidates = lines.map(line => line.trim()).filter(line => CODE.test(line));
      if (!candidates.length) return accept(undefined);
      if (candidates.length === 1) return accept(candidates[0]);
      for (const candidate of candidates) {
        try {
          await decodeAvatar(candidate);
          return accept(candidate);
        } catch { /* skip non-avatar strings matching prefix */ }
      }
      return accept(candidates.at(-1));
    }
  }
  throw new Error("うさぎのデータが入っていない");
}

/** The avatar code in an exported file's bytes. Throws with a message for the person when there is none. */
export async function codeFromFile(bytes) {
  if (!(bytes instanceof Uint8Array)) throw new Error("ファイルを読めない");
  if (bytes.length >= 4 && bytes[0] === 0x67 && bytes[1] === 0x6c && bytes[2] === 0x54 && bytes[3] === 0x46) return fromGlb(bytes);
  if (bytes.length >= 2 && bytes[0] === 0x1f && bytes[1] === 0x8b) return fromPackage(bytes);
  throw new Error("うさぎアバターメーカーのファイルではない");
}
