import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { makeAvatar, plainMarks } from "./avatar-data.js";
import {
  BACKUP_FORMAT,
  BACKUP_VERSION,
  BackupError,
  buildAlbumBackup,
  parseAlbumBackup,
  planAlbumRestore,
  commitAlbumRestore,
  sha256Hex,
  crc32,
  canonicalJson,
} from "./album-backup.js";

// Valid minimal 1x1 PNG (67 bytes) and minimal valid WEBP header+VP8L chunk for tests.
const MIN_PNG_BASE64 = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
const MIN_PNG_DATA_URL = `data:image/png;base64,${MIN_PNG_BASE64}`;
const MIN_JPEG_BYTES = new Uint8Array([0xff, 0xd8, 0xff, 0xe0, 0x00, 0x10, 0x4a, 0x46, 0x49, 0x46, 0x00, 0x01, 0xff, 0xd9]);
const MIN_JPEG_DATA_URL = `data:image/jpeg;base64,${Buffer.from(MIN_JPEG_BYTES).toString("base64")}`;

function makeWebpDataUrl(seedByte = 0) {
  const payload = new Uint8Array(24);
  payload.set([0x52, 0x49, 0x46, 0x46]); // RIFF
  new DataView(payload.buffer).setUint32(4, payload.length - 8, true);
  payload.set([0x57, 0x45, 0x42, 0x50], 8); // WEBP
  payload.set([0x56, 0x50, 0x38, 0x20], 12); // VP8 
  new DataView(payload.buffer).setUint32(16, 4, true);
  payload[20] = seedByte & 0xff;
  payload[21] = (seedByte >> 8) & 0xff;
  payload[22] = 0x13;
  payload[23] = 0x37;
  return `data:image/webp;base64,${Buffer.from(payload).toString("base64")}`;
}

function makeRecipe(seed = 0) {
  return {
    schema: 10,
    generator: "hare-study-1",
    bases: [{ id: seed % 2 === 0 ? "holland-lop" : "netherland-dwarf", version: 1, weight: 1 }],
    coat: seed % 2 === 0 ? "summer" : "winter",
    earWidthPercent: 90 + (seed % 30),
    earShape: seed % 3 === 0 ? "rounded" : "tapered",
    eyeSizePercent: 100,
    muzzleLengthPercent: 100,
    cheekWidthPercent: 100,
    dewlapPercent: 0,
    palette: { summer: null, winter: null },
    generation: null,
    pattern: { version: 3, enabled: false, seed: null, marks: plainMarks(3) },
  };
}

function seedTwentyByTen() {
  const records = [];
  let id = 1;
  const baseTime = Date.UTC(2026, 11, 1, 12, 0, 0);
  for (let r = 0; r < 20; r++) {
    const ownerId = id;
    const isSameNamePair = r === 0 || r === 1;
    const isRenamed = r === 2;
    for (let p = 0; p < 10; p++) {
      const name = isSameNamePair ? "こはく" : isRenamed ? (p < 5 ? "しろ" : "ゆき") : `うさぎ-${r + 1}`;
      const avatar = makeAvatar(makeRecipe(r * 10 + p), { name }, 20800);
      const picture = p % 7 === 0 ? makeWebpDataUrl(r * 16 + p) : p % 7 === 1 ? MIN_PNG_DATA_URL : p % 7 === 2 ? MIN_JPEG_DATA_URL : makeWebpDataUrl(r * 31 + p + 256);
      records.push({
        id,
        albumId: p === 0 ? null : ownerId,
        refiled: p === 8 && r % 4 === 0,
        avatar,
        picture,
        time: baseTime + (r * 100 + p) * 1000,
      });
      id++;
    }
  }
  return records;
}

// Minimal Store-only ZIP builder for negative tests (bypasses backup validation).
function buildRawZip(entries, { method = 0, corruptCrc = false } = {}) {
  const enc = new TextEncoder();
  const locals = [];
  const centrals = [];
  let off = 0;
  for (const e of entries) {
    const nb = enc.encode(e.name);
    const data = e.bytes;
    const crc = (crc32(data) ^ (corruptCrc ? 0x00000001 : 0)) >>> 0;
    const l = new Uint8Array(30 + nb.length);
    const lv = new DataView(l.buffer);
    lv.setUint32(0, 0x04034b50, true);
    lv.setUint16(4, 20, true);
    lv.setUint16(6, 0x0800, true);
    lv.setUint16(8, method, true);
    lv.setUint32(14, crc, true);
    lv.setUint32(18, data.length, true);
    lv.setUint32(22, data.length, true);
    lv.setUint16(26, nb.length, true);
    l.set(nb, 30);

    const c = new Uint8Array(46 + nb.length);
    const cv = new DataView(c.buffer);
    cv.setUint32(0, 0x02014b50, true);
    cv.setUint16(4, 20, true);
    cv.setUint16(6, 20, true);
    cv.setUint16(8, 0x0800, true);
    cv.setUint16(10, method, true);
    cv.setUint32(16, crc, true);
    cv.setUint32(20, data.length, true);
    cv.setUint32(24, data.length, true);
    cv.setUint16(28, nb.length, true);
    cv.setUint32(42, off, true);
    c.set(nb, 46);
    locals.push(l, data);
    centrals.push(c);
    off += l.length + data.length;
  }
  const cdSize = centrals.reduce((s, x) => s + x.length, 0);
  const eocd = new Uint8Array(22);
  const ev = new DataView(eocd.buffer);
  ev.setUint32(0, 0x06054b50, true);
  ev.setUint16(8, entries.length, true);
  ev.setUint16(10, entries.length, true);
  ev.setUint32(12, cdSize, true);
  ev.setUint32(16, off, true);
  const out = new Uint8Array(off + cdSize + 22);
  let p = 0;
  for (const part of [...locals, ...centrals, eocd]) { out.set(part, p); p += part.length; }
  return out;
}

// Re-package a parsed backup manifest + raw images (allows mutating manifest cleanly for negative tests).
function repackBackup(parsed, mutateManifest, { extraFiles = [], omitFile = null, mutateImage = null, method = 0 } = {}) {
  const enc = new TextEncoder();
  const manifestEntries = parsed.entries.map(e => ({
    photoId: e.photoId,
    rabbitId: e.rabbitId,
    time: e.time,
    refiled: e.refiled,
    avatar: e.avatar,
    file: `photos/${e.photoId}.${e.mime === "image/png" ? "png" : e.mime === "image/jpeg" ? "jpg" : "webp"}`,
    mime: e.mime,
    bytes: e.bytes,
    sha256: e.sha256,
  }));
  const manifest = {
    format: BACKUP_FORMAT,
    version: BACKUP_VERSION,
    createdAt: parsed.manifest.createdAt,
    count: manifestEntries.length,
    rabbitCount: parsed.manifest.rabbitCount,
    totalImageBytes: parsed.manifest.totalImageBytes,
    entriesSha256: sha256Hex(canonicalJson(manifestEntries)),
    entries: manifestEntries,
  };
  if (mutateManifest) mutateManifest(manifest, manifestEntries);
  const files = [{ name: "manifest.json", bytes: enc.encode(JSON.stringify(manifest)) }];
  for (const e of parsed.entries) {
    const ext = e.mime === "image/png" ? "png" : e.mime === "image/jpeg" ? "jpg" : "webp";
    const name = `photos/${e.photoId}.${ext}`;
    if (name === omitFile) continue;
    let img = e.imageBytes.slice();
    if (mutateImage) img = mutateImage(name, img);
    files.push({ name, bytes: img });
  }
  for (const ef of extraFiles) files.push(ef);
  return buildRawZip(files, { method });
}

// Minimal in-memory mock of IndexedDB sufficient to test commitAlbumRestore atomicity & rollback.
function createMockOpenDb(initial = [], { failAddAt = null } = {}) {
  const state = {
    rows: initial.map(r => structuredClone(r)),
    nextId: initial.reduce((m, r) => Math.max(m, r.id ?? 0), 0) + 1,
    addCalls: 0,
  };
  const openDb = async () => ({
    close() {},
    transaction(_name, _mode) {
      let aborted = false;
      let finished = false;
      const working = state.rows.map(r => structuredClone(r));
      let workingNextId = state.nextId;
      let pending = 0;
      const tx = {
        error: null,
        oncomplete: null,
        onabort: null,
        onerror: null,
        abort() {
          if (finished || aborted) return;
          aborted = true;
          finished = true;
          queueMicrotask(() => tx.onabort?.());
        },
        objectStore() {
          const scheduleFinish = () => {
            queueMicrotask(() => {
              if (!aborted && !finished && pending === 0) {
                finished = true;
                state.rows = working;
                state.nextId = workingNextId;
                tx.oncomplete?.();
              }
            });
          };
          return {
            getAll() {
              const req = { result: undefined, onsuccess: null, onerror: null };
              pending++;
              queueMicrotask(() => {
                if (aborted) return;
                req.result = working.map(r => structuredClone(r));
                req.onsuccess?.();
                pending--;
                scheduleFinish();
              });
              return req;
            },
            add(record) {
              const req = { result: undefined, error: null, onsuccess: null, onerror: null };
              pending++;
              queueMicrotask(() => {
                if (aborted) return;
                state.addCalls++;
                if (failAddAt !== null && state.addCalls === failAddAt) {
                  const err = new Error("quota exceeded");
                  err.name = "QuotaExceededError";
                  tx.error = err;
                  req.error = err;
                  req.onerror?.();
                  tx.onerror?.();
                  tx.abort();
                  return;
                }
                const id = workingNextId++;
                working.push({ ...structuredClone(record), id });
                req.result = id;
                req.onsuccess?.();
                pending--;
                scheduleFinish();
              });
              return req;
            },
          };
        },
      };
      return tx;
    },
  });
  return { openDb, state };
}

test("sha256Hex matches node:crypto across block boundaries and UTF-8", () => {
  const samples = [
    "",
    "abc",
    "a".repeat(55),
    "a".repeat(56),
    "a".repeat(63),
    "a".repeat(64),
    "a".repeat(65),
    "a".repeat(128),
    "うさぎ🐇バックアップ検証",
    new Uint8Array(4099).map((_, i) => (i * 73) & 0xff),
  ];
  for (const s of samples) {
    const expected = createHash("sha256").update(s).digest("hex");
    assert.equal(sha256Hex(s), expected);
  }
});

test("empty and 1-rabbit backups round-trip cleanly", () => {
  const empty = buildAlbumBackup([]);
  assert.equal(empty.manifest.count, 0);
  assert.equal(empty.manifest.rabbitCount, 0);
  const parsedEmpty = parseAlbumBackup(empty.bytes);
  assert.equal(parsedEmpty.entries.length, 0);

  const one = [{
    id: 1,
    albumId: null,
    avatar: makeAvatar(makeRecipe(1), { name: "こはく" }, 20800),
    picture: makeWebpDataUrl(7),
    time: Date.UTC(2026, 11, 20),
  }];
  const built = buildAlbumBackup(one);
  assert.equal(built.manifest.count, 1);
  assert.equal(built.manifest.rabbitCount, 1);
  const parsed = parseAlbumBackup(built.bytes);
  assert.equal(parsed.entries[0].avatar.name, "こはく");
  const plan = planAlbumRestore(parsed, []);
  assert.equal(plan.added, 1);
  assert.equal(plan.duplicates, 0);
  assert.equal(plan.conflicts, 0);
});

test("20 rabbits / 200 photos round-trip preserves grouping, same-name separation, and rename links", () => {
  const records = seedTwentyByTen();
  const built = buildAlbumBackup(records);
  assert.equal(built.manifest.count, 200);
  assert.equal(built.manifest.rabbitCount, 20);

  const parsed = parseAlbumBackup(built.bytes);
  const planFresh = planAlbumRestore(parsed, []);
  assert.equal(planFresh.added, 200);
  assert.equal(planFresh.duplicates, 0);
  assert.equal(planFresh.conflicts, 0);

  // Two distinct rabbits named こはく must stay separate rabbitIds.
  const kohakuRabbits = new Set(parsed.entries.filter(e => e.avatar.name === "こはく").map(e => e.rabbitId));
  assert.equal(kohakuRabbits.size, 2);
  // Renamed rabbit (しろ -> ゆき) must share one rabbitId.
  const shiroRabbits = new Set(parsed.entries.filter(e => e.avatar.name === "しろ").map(e => e.rabbitId));
  const yukiRabbits = new Set(parsed.entries.filter(e => e.avatar.name === "ゆき").map(e => e.rabbitId));
  assert.equal(shiroRabbits.size, 1);
  assert.equal(yukiRabbits.size, 1);
  assert.equal([...shiroRabbits][0], [...yukiRabbits][0]);

  // Re-importing the exact same backup into the original DB produces 0 added / 200 duplicates / 0 conflicts.
  const planDup = planAlbumRestore(parsed, records);
  assert.equal(planDup.added, 0);
  assert.equal(planDup.duplicates, 200);
  assert.equal(planDup.conflicts, 0);

  // Single-rabbit export filters strictly by owner id.
  const single = buildAlbumBackup(records, { onlyOwnerId: 21 });
  assert.equal(single.manifest.count, 10);
  assert.equal(single.manifest.rabbitCount, 1);
});

test("parseAlbumBackup rejects corrupted ZIP, bad CRC, tampered hashes, bad version/method/path/headers/duplicates/extras", () => {
  const sample = [{
    id: 1,
    albumId: null,
    avatar: makeAvatar(makeRecipe(1), { name: "こはく" }, 20800),
    picture: MIN_PNG_DATA_URL,
    time: Date.UTC(2026, 11, 20),
  }];
  const built = buildAlbumBackup(sample);
  const parsed = parseAlbumBackup(built.bytes);

  // Corrupt ZIP
  assert.throws(() => parseAlbumBackup(new Uint8Array([1, 2, 3, 4])), err => err instanceof BackupError && err.code === "CORRUPT_BACKUP");

  // Bad CRC-32
  const badCrc = buildRawZip([{ name: "manifest.json", bytes: new TextEncoder().encode("{}") }], { corruptCrc: true });
  assert.throws(() => parseAlbumBackup(badCrc), /CRC-32 mismatch/);

  // Tampered photo bytes (with recomputed ZIP CRC so SHA-256 check catches it)
  const badPhotoSha = repackBackup(parsed, null, {
    mutateImage: (_name, img) => { img[img.length - 1] ^= 0xff; return img; },
  });
  assert.throws(() => parseAlbumBackup(badPhotoSha), /Image checksum mismatch/);

  // Tampered entriesSha256
  const badEntriesSha = repackBackup(parsed, m => { m.entriesSha256 = "0".repeat(64); });
  assert.throws(() => parseAlbumBackup(badEntriesSha), /Manifest entries checksum mismatch/);

  // Unsupported version (must carry version property)
  const badVersion = repackBackup(parsed, m => { m.version = 99; });
  assert.throws(
    () => parseAlbumBackup(badVersion),
    err => err instanceof BackupError && err.code === "UNSUPPORTED_VERSION" && err.version === 99
  );

  // Non-zero compression method
  const badMethod = repackBackup(parsed, null, { method: 8 });
  assert.throws(() => parseAlbumBackup(badMethod), err => err instanceof BackupError && err.code === "UNSUPPORTED_METHOD");

  // Path traversal
  const badPath = buildRawZip([{ name: "../x", bytes: new Uint8Array([1]) }]);
  assert.throws(() => parseAlbumBackup(badPath), err => err instanceof BackupError && err.code === "INVALID_PATH");

  // Extra unexpected file
  const extraFile = repackBackup(parsed, null, { extraFiles: [{ name: "notes.txt", bytes: new Uint8Array([65]) }] });
  assert.throws(() => parseAlbumBackup(extraFile), err => err instanceof BackupError && err.code === "INVALID_PATH");

  // Missing image file
  const ext = parsed.entries[0].mime === "image/png" ? "png" : "webp";
  const missingFile = repackBackup(parsed, null, { omitFile: `photos/${parsed.entries[0].photoId}.${ext}` });
  assert.throws(() => parseAlbumBackup(missingFile), /Missing image file/);

  // Invalid image magic header (with matching sha256/bytes/entriesSha256)
  const bogusPng = new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8]);
  const badHeader = repackBackup(parsed, (m, entries) => {
    entries[0].bytes = bogusPng.length;
    entries[0].sha256 = sha256Hex(bogusPng);
    m.totalImageBytes = bogusPng.length;
    m.entriesSha256 = sha256Hex(canonicalJson(entries));
  }, { mutateImage: () => bogusPng });
  assert.throws(() => parseAlbumBackup(badHeader), /Invalid image header/);

  // Duplicate photoId in manifest
  const dupId = repackBackup(parsed, (m, entries) => {
    entries.push({ ...entries[0] });
    m.count = entries.length;
    m.entriesSha256 = sha256Hex(canonicalJson(entries));
  });
  assert.throws(() => parseAlbumBackup(dupId), /Duplicate photoId/);
});

test("commitAlbumRestore commits atomically, aborts on STALE_STATE, CONFLICT, and QuotaExceededError with 0 partial writes", async () => {
  const records = seedTwentyByTen().slice(0, 20); // 2 rabbits, 20 photos
  const built = buildAlbumBackup(records);
  const parsed = parseAlbumBackup(built.bytes);

  // 1. Successful atomic commit into empty DB
  const mock1 = createMockOpenDb([]);
  const plan1 = planAlbumRestore(parsed, mock1.state.rows);
  const outcome = await commitAlbumRestore(mock1.openDb, parsed, plan1.existingFingerprint);
  assert.equal(outcome.added, 20);
  assert.equal(mock1.state.rows.length, 20);
  const grouped = new Set(mock1.state.rows.map(r => r.albumId ?? r.id));
  assert.equal(grouped.size, 2);

  // 2. Re-import is a no-op (0 added, 20 duplicates)
  const planDup = planAlbumRestore(parsed, mock1.state.rows);
  assert.equal(planDup.added, 0);
  assert.equal(planDup.duplicates, 20);
  assert.equal(planDup.conflicts, 0);

  // 3. STALE_STATE abort when DB mutates between preview and commit
  const mock2 = createMockOpenDb([]);
  const plan2 = planAlbumRestore(parsed, mock2.state.rows);
  mock2.state.rows.push({ ...records[0], id: 999, albumId: null });
  await assert.rejects(
    () => commitAlbumRestore(mock2.openDb, parsed, plan2.existingFingerprint),
    err => err instanceof BackupError && err.code === "STALE_STATE"
  );
  assert.equal(mock2.state.rows.length, 1); // original row untouched, 0 backup rows written

  // 4. Content conflict detected and aborted cleanly
  const conflicting = structuredClone(mock1.state.rows[0]);
  conflicting.avatar.name = "改ざんされた名前";
  const mock3 = createMockOpenDb([conflicting]);
  const plan3 = planAlbumRestore(parsed, mock3.state.rows);
  assert.equal(plan3.conflicts, 1);
  await assert.rejects(
    () => commitAlbumRestore(mock3.openDb, parsed, plan3.existingFingerprint),
    err => err instanceof BackupError && err.code === "CONFLICT"
  );
  assert.equal(mock3.state.rows.length, 1);
  assert.equal(mock3.state.rows[0].avatar.name, "改ざんされた名前");

  // 5. QuotaExceededError midway rolls back ALL partial writes
  const mock4 = createMockOpenDb([], { failAddAt: 7 });
  const plan4 = planAlbumRestore(parsed, mock4.state.rows);
  await assert.rejects(
    () => commitAlbumRestore(mock4.openDb, parsed, plan4.existingFingerprint),
    err => err?.name === "QuotaExceededError"
  );
  assert.equal(mock4.state.rows.length, 0);
});

test("refiled photo carrying another rabbitId normalizes cleanly during export and restore planning", () => {
  const r1 = seedTwentyByTen().slice(0, 3);
  const r2 = seedTwentyByTen().slice(10, 13);
  const b1 = parseAlbumBackup(buildAlbumBackup(r1).bytes);
  const b2 = parseAlbumBackup(buildAlbumBackup(r2).bytes);
  const groupAId = r1[0].id;
  // Simulate a photo restored from rabbit B and refiled into rabbit A's local group (leaving old rabbitId).
  const mixed = [
    { ...r1[0], albumId: null, rabbitId: b1.entries[0].rabbitId },
    { ...r1[1], albumId: groupAId, rabbitId: b1.entries[0].rabbitId },
    { ...r2[0], albumId: groupAId, refiled: true, rabbitId: b2.entries[0].rabbitId },
  ];
  const exported = buildAlbumBackup(mixed);
  assert.equal(exported.manifest.count, 3);
  assert.equal(exported.manifest.rabbitCount, 1);
  const parsed = parseAlbumBackup(exported.bytes);
  const plan = planAlbumRestore(parsed, mixed);
  assert.equal(plan.conflicts, 0);
  assert.equal(plan.duplicates, 3);
});

test("deleting the oldest photo of a legacy group still lets own backup restore missing photo without conflict", async () => {
  const group = seedTwentyByTen().slice(0, 3).map(r => {
    const copy = { ...r };
    delete copy.rabbitId;
    return copy;
  });
  const backup = parseAlbumBackup(buildAlbumBackup(group).bytes);
  // Delete photo #0 (oldest); remaining photos #1 and #2 keep their local owner id.
  const remaining = group.slice(1);
  const plan = planAlbumRestore(backup, remaining);
  assert.equal(plan.conflicts, 0);
  assert.equal(plan.duplicates, 2);
  assert.equal(plan.added, 1);
  assert.equal(plan.existingOwnerByRabbitId.get(backup.entries[0].rabbitId), remaining[0].albumId ?? remaining[0].id);

  const mock = createMockOpenDb(remaining);
  const outcome = await commitAlbumRestore(mock.openDb, backup, plan.existingFingerprint);
  assert.equal(outcome.added, 1);
  assert.equal(mock.state.rows.length, 3);
  const restored = mock.state.rows.find(r => r.time === group[0].time);
  assert.equal(restored.albumId, remaining[0].albumId ?? remaining[0].id);
});

test("buildAlbumBackup skips unreadable/unsupported records with count, uses dedicated limit codes, and avoids hardcoded JP unnamed labels", () => {
  const good = {
    id: 1,
    albumId: null,
    avatar: makeAvatar(makeRecipe(1), { name: "" }, 20800),
    picture: MIN_PNG_DATA_URL,
    time: Date.UTC(2026, 11, 20),
  };
  const futureSchema = {
    id: 2,
    albumId: null,
    avatar: { ...good.avatar, version: 99 },
    picture: MIN_PNG_DATA_URL,
    time: Date.UTC(2026, 11, 21),
  };
  const brokenPic = {
    id: 3,
    albumId: null,
    avatar: good.avatar,
    picture: "not-a-data-url",
    time: Date.UTC(2026, 11, 22),
  };
  const built = buildAlbumBackup([good, futureSchema, brokenPic]);
  assert.equal(built.manifest.count, 1);
  assert.equal(built.skipped, 2);

  const parsed = parseAlbumBackup(built.bytes);
  const plan = planAlbumRestore(parsed, []);
  assert.deepEqual(plan.rabbitNames, [""]);
  assert.deepEqual(plan.allRabbitNames, [""]);

  const tooMany = Array.from({ length: 501 }, (_, i) => ({
    ...good,
    id: i + 1,
    time: Date.UTC(2026, 11, 1) + i * 1000,
  }));
  assert.throws(
    () => buildAlbumBackup(tooMany),
    err => err instanceof BackupError && err.code === "TOO_MANY_PHOTOS" && err.max === 500
  );
});

test("refiled photo duplicate does not merge deleted source rabbit's missing photo into the target group", async () => {
  const rabbitA = seedTwentyByTen().slice(0, 2); // 2 photos
  const rabbitB = seedTwentyByTen().slice(10, 11); // 1 photo
  const backupA = parseAlbumBackup(buildAlbumBackup(rabbitA).bytes);
  const backupB = parseAlbumBackup(buildAlbumBackup(rabbitB).bytes);
  // Move A[0] into B with refiled: true and B's rabbitId, and delete A[1].
  const currentDb = [
    { ...rabbitB[0], albumId: null, rabbitId: backupB.entries[0].rabbitId },
    { ...rabbitA[0], albumId: rabbitB[0].id, refiled: true, rabbitId: backupB.entries[0].rabbitId },
  ];
  const plan = planAlbumRestore(backupA, currentDb);
  assert.equal(plan.duplicates, 1);
  assert.equal(plan.added, 1);
  assert.equal(plan.conflicts, 0);
  assert.equal(plan.existingOwnerByRabbitId.has(backupA.entries[0].rabbitId), false);

  const mock = createMockOpenDb(currentDb);
  const outcome = await commitAlbumRestore(mock.openDb, backupA, plan.existingFingerprint);
  assert.equal(outcome.added, 1);
  const restoredA1 = mock.state.rows.find(r => r.time === rabbitA[1].time);
  assert.equal(restoredA1.albumId, null, "Restored photo must start its own group instead of merging into B");
});

test("legacy rabbitId-less refile ignores refiled oldest photo when deriving group identity", async () => {
  const baseTime = Date.UTC(2026, 11, 1, 12, 0, 0);
  const strip = r => { const c = { ...r }; delete c.rabbitId; return c; };
  const [rawA1, rawA2] = seedTwentyByTen().slice(0, 2).map(strip);
  const [rawB1, rawB2] = seedTwentyByTen().slice(10, 12).map(strip);
  // Make p1 (from A) strictly older than p3 (from B) and p4 (added to B later).
  const p1 = { ...rawA1, id: 1, albumId: null, time: baseTime + 1000 };
  const p2 = { ...rawA2, id: 2, albumId: 1, time: baseTime + 2000 };
  const p3 = { ...rawB1, id: 3, albumId: null, time: baseTime + 3000 };
  const p4 = { ...rawB2, id: 4, albumId: 3, time: baseTime + 4000 };

  // Path 1: Backup before move; then move p1 -> B (no rabbitId), delete p2; restore backup 1.
  const backup1 = parseAlbumBackup(buildAlbumBackup([p1, p2, p3]).bytes);
  const afterMove = [
    { ...p1, albumId: 3, refiled: true },
    p3,
  ];
  const plan1 = planAlbumRestore(backup1, afterMove);
  assert.equal(plan1.conflicts, 0);
  assert.equal(plan1.added, 1);
  const mock1 = createMockOpenDb(afterMove);
  await commitAlbumRestore(mock1.openDb, backup1, plan1.existingFingerprint);
  const restoredP2 = mock1.state.rows.find(r => r.time === p2.time);
  assert.equal(restoredP2.albumId, null, "Deleted p2 from A must not be routed into B");

  // Path 2: Cross-device — device 2 restored backup 1, then imports backup 2 taken after moving p1 -> B and adding p4 -> B.
  const backup2 = parseAlbumBackup(buildAlbumBackup([{ ...p1, albumId: 3, refiled: true }, p3, p4]).bytes);
  const device2 = [p1, p2, p3];
  const plan2 = planAlbumRestore(backup2, device2);
  assert.equal(plan2.conflicts, 0);
  assert.equal(plan2.added, 1);
  const mock2 = createMockOpenDb(device2);
  await commitAlbumRestore(mock2.openDb, backup2, plan2.existingFingerprint);
  const restoredP4 = mock2.state.rows.find(r => r.time === p4.time);
  assert.equal(restoredP4.albumId, p3.id, "New photo p4 from B must join B, not A");
});
