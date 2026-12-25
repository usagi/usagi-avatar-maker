// Stable-key bilingual catalog for save, share, and album backup flows.
// Pure ES module with zero external dependencies. Each key maps directly to
// exact Japanese and English copy so wording edits cannot silently break lookup.

export const MESSAGES = {
  "save.guide.title": {
    ja: "保存・共有の使い分け",
    en: "What gets saved or shared",
  },
  "save.design.label": {
    ja: "設計図（.usagi.json）",
    en: "Design file (.usagi.json)",
  },
  "save.design.summary": {
    ja: "1羽の造形・毛色・名前・作者・連絡先をファイルに保存します。",
    en: "Saves one rabbit's shape, coat, name, creator, and contact info.",
  },
  "save.link.label": {
    ja: "共有リンク",
    en: "Share link",
  },
  "save.link.summary": {
    ja: "1羽の設計図をURLで相手に渡せます（写真は含みません）。",
    en: "Shares one rabbit's design via URL (no photos included).",
  },
  "save.photo.label": {
    ja: "写真（PNG）",
    en: "Photo (PNG)",
  },
  "save.photo.summary": {
    ja: "その瞬間の画像を1枚保存します（設計図は含みません）。",
    en: "Saves a single image of the current pose (no design data).",
  },
  "save.photo.open": {
    ja: "撮影スタジオを開く",
    en: "Open Photo Studio",
  },
  "save.backup.label": {
    ja: "アルバムのバックアップ",
    en: "Album backup",
  },
  "save.backup.summary": {
    ja: "このブラウザーの写真と履歴を別端末へ移す個人用ファイルです。",
    en: "Personal file to move this browser's photos and history to another device.",
  },
  "save.backup.open": {
    ja: "アルバムのバックアップを開く",
    en: "Open album backup",
  },
  "backup.unnamed": {
    ja: "名前のない一羽",
    en: "Unnamed rabbit",
  },
  "backup.scope.note": {
    ja: "写真と履歴はこのブラウザーだけに保存されます。候補と編集中の一羽は別保存です。",
    en: "Photos and history stay in this browser only. Saved looks and the active draft are stored separately.",
  },
  "backup.count.zero": {
    ja: "アルバムに写真はまだありません。",
    en: "No photos in the album yet.",
  },
  "backup.count.one": {
    ja: "1羽・1枚の写真をこのブラウザーに保存しています。",
    en: "1 rabbit and 1 photo stored in this browser.",
  },
  "backup.count.oneRabbit": {
    ja: "1羽・%{photos}枚の写真をこのブラウザーに保存しています。",
    en: "1 rabbit and %{photos} photos stored in this browser.",
  },
  "backup.count.many": {
    ja: "%{rabbits}羽・%{photos}枚の写真をこのブラウザーに保存しています。",
    en: "%{rabbits} rabbits and %{photos} photos stored in this browser.",
  },
  "backup.confirm.summary": {
    ja: "新規 %{added}件・重複 %{skipped}件・競合 %{conflicts}件（既存の子は上書きしません）",
    en: "New: %{added}, duplicates: %{skipped}, conflicts: %{conflicts} (existing rabbits are never overwritten).",
  },
  "backup.error.quota": {
    ja: "保存容量が足りません。元のデータは残っています。",
    en: "Not enough storage space. Existing data was left untouched.",
  },
  "backup.error.corrupt": {
    ja: "ファイルが壊れているため読み込みを止めました。元のデータは残っています。",
    en: "File is corrupted; import stopped. Existing data was left untouched.",
  },
  "backup.error.version": {
    ja: "未対応のバックアップ版（v%{version}）のため読み込みを止めました。",
    en: "Unsupported backup version (v%{version}); import stopped.",
  },
  "backup.done.restore": {
    ja: "%{name} を含む %{photos}枚を追加しました。",
    en: "Added %{photos} photos including %{name}.",
  },
  "backup.done.restore.one": {
    ja: "%{name} の写真 1枚を追加しました。",
    en: "Added 1 photo for %{name}.",
  },
  "backup.done.restore.unnamed": {
    ja: "名前のない一羽を含む %{photos}枚を追加しました。",
    en: "Added %{photos} photos including an unnamed rabbit.",
  },
  "backup.done.restore.oneUnnamed": {
    ja: "名前のない一羽の写真 1枚を追加しました。",
    en: "Added 1 photo for an unnamed rabbit.",
  },
  "backup.panel.title": {
    ja: "バックアップと復元（個人用ZIP）",
    en: "Backup and restore (personal ZIP)",
  },
  "backup.panel.hint": {
    ja: "別端末への移動や控えに使える個人用ZIPです（各撮影時の設計図・作者・連絡先を含みます）。共有リンクとは別です。",
    en: "Personal ZIP for moving to another device or keeping a copy (includes each photo's design, creator, and contact info as captured). Separate from share links.",
  },
  "backup.export.all": {
    ja: "すべて書き出す（ZIP）",
    en: "Export all (ZIP)",
  },
  "backup.export.selected": {
    ja: "この子だけ書き出す",
    en: "Export selected rabbit",
  },
  "backup.import.label": {
    ja: "バックアップを読み込む",
    en: "Load backup file",
  },
  "backup.import.checking": {
    ja: "ファイルを検査しています…",
    en: "Checking backup file…",
  },
  "backup.status.exporting": {
    ja: "バックアップを作成しています…",
    en: "Creating backup…",
  },
  "backup.status.restoring": {
    ja: "アルバムに復元しています…",
    en: "Restoring to album…",
  },
  "backup.status.cancelled": {
    ja: "復元をやめました。アルバムは変更していません。",
    en: "Restore cancelled. Your album was not changed.",
  },
  "backup.done.export": {
    ja: "%{rabbits}羽・%{photos}枚のバックアップのダウンロードを開始しました。",
    en: "Started download of backup for %{rabbits} rabbits and %{photos} photos.",
  },
  "backup.done.export.one": {
    ja: "1羽・1枚のバックアップのダウンロードを開始しました。",
    en: "Started download of backup for 1 rabbit and 1 photo.",
  },
  "backup.done.export.oneRabbit": {
    ja: "1羽・%{photos}枚のバックアップのダウンロードを開始しました。",
    en: "Started download of backup for 1 rabbit and %{photos} photos.",
  },
  "backup.done.export.skipped": {
    ja: "%{rabbits}羽・%{photos}枚のバックアップのダウンロードを開始しました（読めない／未対応の記録 %{skipped}件は除外、元のデータは残っています）。",
    en: "Started download of backup for %{rabbits} rabbit(s) and %{photos} photo(s) (%{skipped} unreadable or unsupported record(s) skipped; original data kept).",
  },
  "backup.done.none": {
    ja: "追加できる新しい写真はありませんでした（重複 %{skipped}件）。",
    en: "No new photos to add (%{skipped} duplicates).",
  },
  "backup.done.none.one": {
    ja: "追加できる新しい写真はありませんでした（重複 1件）。",
    en: "No new photos to add (1 duplicate).",
  },
  "backup.confirm.button": {
    ja: "この内容で復元する",
    en: "Confirm restore",
  },
  "backup.confirm.cancel": {
    ja: "やめる",
    en: "Cancel",
  },
  "backup.confirm.rabbits": {
    ja: "対象の子: %{names}",
    en: "Rabbits: %{names}",
  },
  "backup.confirm.conflict": {
    ja: "同じ写真IDで内容が異なるため復元を止めました。既存のデータは変更しません。",
    en: "Restore stopped because the same photo ID has different contents. Existing data will not be changed.",
  },
  "backup.error.stale": {
    ja: "復元前にアルバムが更新されました。件数を見直してからもう一度確認してください。",
    en: "The album changed before restoring. Review the updated counts and confirm again.",
  },
  "backup.error.empty": {
    ja: "バックアップできる写真がまだありません。",
    en: "There are no photos to back up yet.",
  },
  "backup.error.conflict": {
    ja: "内容の競合（%{conflicts}件）が見つかったため復元を止めました。元のデータは残っています。",
    en: "Restore stopped due to %{conflicts} conflict(s). Existing data was left untouched.",
  },
  "backup.error.method": {
    ja: "非対応の圧縮形式のため読み込みを止めました。このアプリで作ったZIPを選んでください。",
    en: "Unsupported compression method. Please choose a ZIP created by this app.",
  },
  "backup.error.path": {
    ja: "不正なファイル構成のため読み込みを止めました。元のデータは残っています。",
    en: "Invalid archive paths; import stopped. Existing data was left untouched.",
  },
  "backup.error.failed": {
    ja: "バックアップを処理できませんでした。%{reason}",
    en: "Could not process backup. %{reason}",
  },
  "backup.error.exportFailed": {
    ja: "バックアップを作成できませんでした。%{reason}",
    en: "Could not create backup. %{reason}",
  },
  "backup.error.tooMany": {
    ja: "写真が上限（1回のZIPあたり%{max}枚）を超えているため書き出せません。別々の子であれば「この子だけ書き出す」で分けて保存してください（同一の1羽が501枚以上ある場合の分割出力は未対応）。",
    en: "Cannot export more than %{max} photos per ZIP. If you have multiple rabbits, use “Export selected rabbit” to split them (splitting 501+ photos of a single rabbit is not yet supported).",
  },
  "backup.error.sizeLimit": {
    ja: "合計サイズが上限を超えているため一度に書き出せません。「この子だけ書き出す」で分けて保存してください。",
    en: "Total backup size exceeds the limit. Use “Export selected rabbit” to back up one rabbit at a time.",
  },
  "backup.error.allSkipped": {
    ja: "この版で書き出せる写真がありませんでした（読めない／未対応の記録 %{skipped}件は残っています）。",
    en: "No photos could be exported in this version (%{skipped} unreadable or unsupported record(s) were left untouched).",
  },
};

export const MESSAGE_KEYS = Object.freeze(Object.keys(MESSAGES));

const PLACEHOLDER_NAME = /^[a-zA-Z0-9_]+$/;

export function extractPlaceholders(text) {
  if (typeof text !== "string") throw new Error("Message text must be a string");
  const found = new Set();
  let rest = text;
  while (true) {
    const start = rest.indexOf("%{");
    if (start < 0) break;
    const end = rest.indexOf("}", start + 2);
    if (end < 0) throw new Error(`Unterminated placeholder in: ${text}`);
    const name = rest.slice(start + 2, end);
    if (!PLACEHOLDER_NAME.test(name)) throw new Error(`Invalid placeholder "%{${name}}" in: ${text}`);
    found.add(name);
    rest = rest.slice(end + 1);
  }
  return [...found].sort();
}

function sameList(a, b) {
  return a.length === b.length && a.every((v, i) => v === b[i]);
}

/**
 * Validate either an object map (`{ key: { ja, en } }`) or an array of entries
 * (`[[key, { ja, en }], ...]`) so duplicate keys can also be rejected.
 */
export function validateCatalog(catalog, knownKeys = MESSAGE_KEYS, callSiteKeys = []) {
  const known = new Set(knownKeys);
  const seen = new Set();
  const entries = Array.isArray(catalog) ? catalog : Object.entries(catalog);
  if (!entries.length) throw new Error("Empty catalog");

  for (const [key, entry] of entries) {
    if (!key || typeof key !== "string") throw new Error("Empty or invalid key");
    if (seen.has(key)) throw new Error(`Duplicate key: ${key}`);
    seen.add(key);
    if (!known.has(key)) throw new Error(`Unknown/extra key: ${key}`);
    if (!entry || typeof entry !== "object") throw new Error(`Missing locale object for: ${key}`);
    if (typeof entry.ja !== "string" || !entry.ja.trim()) throw new Error(`Missing ja translation: ${key}`);
    if (typeof entry.en !== "string" || !entry.en.trim()) throw new Error(`Missing en translation: ${key}`);
    const jaVars = extractPlaceholders(entry.ja);
    const enVars = extractPlaceholders(entry.en);
    if (!sameList(jaVars, enVars)) {
      throw new Error(`Placeholder mismatch for ${key}: ja=[${jaVars}] en=[${enVars}]`);
    }
  }

  for (const key of known) {
    if (!seen.has(key)) throw new Error(`Missing key in catalog: ${key}`);
  }
  for (const id of callSiteKeys) {
    if (!known.has(id) || !seen.has(id)) throw new Error(`Unknown call-site key: ${id}`);
  }
  return { count: seen.size };
}

/** Single-pass placeholder substitution: values containing `%{...}` are never re-expanded. */
export function formatMessage(locale, key, args = {}, catalog = MESSAGES) {
  if (!Object.hasOwn(catalog, key)) throw new Error(`Unknown message key: ${key}`);
  const entry = catalog[key];
  const lang = locale === "en" ? "en" : "ja";
  const template = entry[lang];
  if (typeof template !== "string") throw new Error(`Missing ${lang} text for: ${key}`);
  const expected = extractPlaceholders(template);
  const provided = Object.keys(args).sort();
  for (const name of expected) {
    if (!Object.hasOwn(args, name)) throw new Error(`Missing arg "${name}" for key: ${key}`);
  }
  for (const name of provided) {
    if (!expected.includes(name)) throw new Error(`Unexpected arg "${name}" for key: ${key}`);
  }
  return template.replace(/%\{([a-zA-Z0-9_]+)\}/g, (_, name) => String(args[name]));
}

export function albumCountMessage(rabbits, photos) {
  if (photos <= 0 || rabbits <= 0) return { key: "backup.count.zero", args: {} };
  if (rabbits === 1 && photos === 1) return { key: "backup.count.one", args: {} };
  if (rabbits === 1) return { key: "backup.count.oneRabbit", args: { photos } };
  return { key: "backup.count.many", args: { rabbits, photos } };
}

export function exportDoneMessage(rabbits, photos, skipped = 0) {
  if (skipped > 0) return { key: "backup.done.export.skipped", args: { rabbits, photos, skipped } };
  if (rabbits === 1 && photos === 1) return { key: "backup.done.export.one", args: {} };
  if (rabbits === 1) return { key: "backup.done.export.oneRabbit", args: { photos } };
  return { key: "backup.done.export", args: { rabbits, photos } };
}

export function restoreDoneMessage(name, photos) {
  const hasName = typeof name === "string" && name.length > 0;
  if (photos === 1) {
    return hasName
      ? { key: "backup.done.restore.one", args: { name } }
      : { key: "backup.done.restore.oneUnnamed", args: {} };
  }
  return hasName
    ? { key: "backup.done.restore", args: { name, photos } }
    : { key: "backup.done.restore.unnamed", args: { photos } };
}

export function restoreNoneMessage(skipped) {
  return skipped === 1
    ? { key: "backup.done.none.one", args: {} }
    : { key: "backup.done.none", args: { skipped } };
}

export function setMessage(node, key, args = {}) {
  const hasArgs = args && Object.keys(args).length > 0;
  node.setAttribute("data-i18n-key", key);
  if (hasArgs) node.setAttribute("data-i18n-args", JSON.stringify(args));
  else node.removeAttribute("data-i18n-args");
  const lang = typeof document !== "undefined" && document.documentElement.lang === "en" ? "en" : "ja";
  node.textContent = formatMessage(lang, key, hasArgs ? args : {});
  return node;
}
