import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import {
  MESSAGES,
  MESSAGE_KEYS,
  validateCatalog,
  formatMessage,
  albumCountMessage,
} from "./messages.js";

test("MESSAGES catalog is valid in both locales and all call-site keys exist", () => {
  const appDir = import.meta.dirname;
  const callSiteKeys = [];
  for (const file of ["index.html", "album.js"]) {
    const src = readFileSync(join(appDir, file), "utf8");
    for (const m of src.matchAll(/data-i18n-key="([^"]+)"/g)) callSiteKeys.push(m[1]);
    for (const m of src.matchAll(/setMessage\([^,]+,\s*"([^"]+)"/g)) callSiteKeys.push(m[1]);
  }
  assert.ok(callSiteKeys.length > 0, "Expected at least one call-site key");
  const result = validateCatalog(MESSAGES, MESSAGE_KEYS, callSiteKeys);
  assert.equal(result.count, MESSAGE_KEYS.length);
});

test("validateCatalog rejects all 6 injected fault classes", () => {
  const baseEntries = Object.entries(MESSAGES);

  // 1. Missing translation
  const missingLocale = baseEntries.map(([k, v]) => (k === "save.link.label" ? [k, { ja: v.ja, en: "" }] : [k, v]));
  assert.throws(() => validateCatalog(missingLocale, MESSAGE_KEYS), /Missing en translation/);

  // 2. Duplicate key
  const duplicateKey = [...baseEntries, ["save.link.label", MESSAGES["save.link.label"]]];
  assert.throws(() => validateCatalog(duplicateKey, MESSAGE_KEYS), /Duplicate key/);

  // 3. Extra/unknown key
  const extraKey = [...baseEntries, ["save.extra", { ja: "余分", en: "Extra" }]];
  assert.throws(() => validateCatalog(extraKey, MESSAGE_KEYS), /Unknown\/extra key/);

  // 4. Missing placeholder
  const missingArg = baseEntries.map(([k, v]) => (k === "backup.error.version" ? [k, { ja: v.ja, en: "Unsupported backup version." }] : [k, v]));
  assert.throws(() => validateCatalog(missingArg, MESSAGE_KEYS), /Placeholder mismatch/);

  // 5. Renamed placeholder
  const renamedArg = baseEntries.map(([k, v]) => (k === "backup.done.restore" ? [k, { ja: v.ja, en: "Added %{count} photos for %{who}." }] : [k, v]));
  assert.throws(() => validateCatalog(renamedArg, MESSAGE_KEYS), /Placeholder mismatch/);

  // 6. Unknown call-site ID
  assert.throws(() => validateCatalog(MESSAGES, MESSAGE_KEYS, ["save.nonexistent"]), /Unknown call-site key/);
});

test("albumCountMessage handles 0, 1/1, 1/2, and 2/2 naturally in ja and en", () => {
  const cases = [
    [0, 0, "アルバムに写真はまだありません。", "No photos in the album yet."],
    [1, 1, "1羽・1枚の写真をこのブラウザーに保存しています。", "1 rabbit and 1 photo stored in this browser."],
    [1, 2, "1羽・2枚の写真をこのブラウザーに保存しています。", "1 rabbit and 2 photos stored in this browser."],
    [2, 2, "2羽・2枚の写真をこのブラウザーに保存しています。", "2 rabbits and 2 photos stored in this browser."],
  ];
  for (const [r, p, ja, en] of cases) {
    const msg = albumCountMessage(r, p);
    assert.equal(formatMessage("ja", msg.key, msg.args), ja);
    assert.equal(formatMessage("en", msg.key, msg.args), en);
  }
});

test("formatMessage avoids placeholder re-expansion and preserves emoji, parens, and names", () => {
  const tricky = "ゆき（白）🐇 %{name} %{photos}";
  assert.equal(
    formatMessage("ja", "backup.done.restore", { name: tricky, photos: 3 }),
    "ゆき（白）🐇 %{name} %{photos} を含む 3枚を追加しました。",
  );
  assert.equal(
    formatMessage("en", "backup.done.restore", { name: tricky, photos: 3 }),
    "Added 3 photos including ゆき（白）🐇 %{name} %{photos}.",
  );
  assert.throws(() => formatMessage("en", "backup.done.restore", { name: "ok" }), /Missing arg/);
  assert.throws(() => formatMessage("en", "backup.done.restore", { name: "ok", photos: 1, extra: 2 }), /Unexpected arg/);
  assert.throws(() => formatMessage("en", "missing.key"), /Unknown message key/);
});
