// Each base carries the version of its sample, so a rabbit keeps the body it was made with.
// Schema 13 adds a named coat variety of domestic rabbits, solid or broken with white.
// Schema 12 adds optional fleece and regional pigmentation donors to the existing catalogue rows.
// Schema 11 stores the ear and face mixes independently of the trunk.
// Pattern v3 adds a bib, collar, paired eyes and four movable patches.
// Pattern v2 keeps local markings independent of the random base. Version 1
// stays byte-compatible for rabbits without these edits.
// One rabbit as data: the recipe that regenerates it and who made it.
// Pure functions, no DOM. The same object is saved to a file, carried in a
// link, and embedded in exported models.
import {termsVersion} from "./avatar-terms.js";
import {rollAvatar} from "./avatar-random.js";
import {species, former, coats, varieties} from "./species.js";

/** The coat choices by name, in the order of the numbers the generator takes. */
export const coatIds = coats;
export const generator = "hare-study-1";
// Version 9 has no dewlap. Keep old files and links intact on read.
export const RECIPE_SCHEMA = 10;
export const PART_SCHEMA = 11;
export const COAT_SCHEMA = 12;
export const VARIETY_SCHEMA = 13;
export function updateSchema(r) {
  r.schema=r.variety ? VARIETY_SCHEMA : r.furBases||r.zoneBases ? COAT_SCHEMA : r.earBases ? PART_SCHEMA : RECIPE_SCHEMA;
}

// The renderer and export worker consume the same consecutive catalogue rows.
export function designWeights(r) {
  if(r.furWeights || r.zoneWeights){
    const blank=r.weights.map(()=>0);
    return [...r.weights,...(r.earWeights??r.weights),...(r.faceWeights??r.weights),
      ...(r.furWeights??blank),...(r.zoneWeights??blank)];
  }
  return r.earWeights ? [...r.weights,...r.earWeights,...r.faceWeights] : r.weights;
}
export function designBases(weights) {
  const n=bases.length;
  const row=offset=>bases.map(({id,version},i)=>({id,version,weight:weights[offset+i]})).filter(b=>b.weight);
  if(weights.length===n)return {schema:RECIPE_SCHEMA,bases:row(0)};
  if(weights.length===5*n){
    const result={schema:COAT_SCHEMA,bases:row(0)};
    if(weights.slice(0,n).some((v,i)=>v!==weights[n+i]||v!==weights[2*n+i])){
      result.earBases=row(n);
      result.faceBases=row(2*n);
    }
    const fur=row(3*n),zones=row(4*n);
    if(fur.length)result.furBases=fur;
    if(zones.length)result.zoneBases=zones;
    if(!fur.length&&!zones.length)throw new Error("被毛の見本がありません");
    return result;
  }
  if(weights.length!==3*n)throw new Error("部位の比率が不正です");
  return {schema:PART_SCHEMA,bases:row(0),earBases:row(n),faceBases:row(2*n)};
}
/** Everything a rabbit can be mixed from, in the order of the generator's catalogue: the samples
 *  on offer, then the former bodies of rabbits made before a sample changed (species.js).
 *  A row of weights has one number for each, in this order. */
export const bases = [...species, ...former];
/** A sample as a recipe names it, in its current version. */
export const sample = (id, weight = 1) => ({id, version: species.find(s => s.id === id).version, weight});
const ROWS = ["bases", "earBases", "faceBases", "furBases", "zoneBases"];
/** Whether any part of the rabbit still has the body of an earlier version. */
export const hasFormer = recipe => ROWS.some(row => recipe[row]?.some(b => b.version !== sample(b.id).version));
/** Give every part the current bodies. The shares and all other choices stay. */
export function renew(recipe) {
  for (const row of ROWS) if (recipe[row]) recipe[row] = recipe[row].map(b => sample(b.id, b.weight));
}
/** What kind of sample this is, as the screen names it. */
export const kindOf = id => species.find(s => s.id === id).breed ? "家兎の品種" : "野生種";

// In the order sent to the coat shader and the offline texture baker.
const ORIGINAL_MARKS = ["width", "height", "shift", "earL", "earR", "frontL", "frontR", "hindL", "hindR"];
export const MARKS = [...ORIGINAL_MARKS, "bib", "collar", "eyeL", "eyeR",
  ...[1,2,3,4].flatMap(i => ["position","arc","size","stretch"].map(field => field+i))];
export const markMin = key => ["width","height","bib","collar"].includes(key) || key.startsWith("stretch") ? 0 : -100;
export const plainMarks = (version = 2) => Object.fromEntries((version === 2 ? ORIGINAL_MARKS : MARKS).map(k => [k, k === "height" ? 65 : 0]));
/** The varieties by id, with their place in the order the generator takes; -1 is the samples' own colours. */
export const varietyIndex = variety => variety?.id ? varieties.findIndex(v => v.id === variety.id) : -1;
/** A variety as it is stored: `id` null is a broken coat in the samples' own colours. */
export const makeVariety = (id, broken = null) => id === null && broken === null ? null : {id, version: 1, broken};
const isObject = value => value !== null && typeof value === "object" && !Array.isArray(value);
const within = (value, low, high) => Number.isInteger(value) && value >= low && value <= high;
const validColor = value => value === null || (typeof value === "string" && /^#[0-9a-f]{6}$/i.test(value));

export function readWeights(entries) {
  if (!Array.isArray(entries) || !entries.length || entries.length > bases.length) throw new Error("ベースが必要");
  const weights = bases.map(() => 0);
  for (const entry of entries) {
    if (!isObject(entry)) throw new Error("無効なベースまたは比率");
    const {id, weight, version} = entry;
    const index = bases.findIndex(b => b.id === id && b.version === version);
    if (index < 0 || weights.some((w, i) => w && bases[i].id === id) || !within(weight, 1, 4294967295))
      throw new Error("無効なベースまたは比率");
    weights[index] = weight;
  }
  return weights;
}

/** Check a recipe and return the values the maker applies. Throws on anything unexpected. */
export function readRecipe(recipe) {
  if (!isObject(recipe) || ![9, RECIPE_SCHEMA, PART_SCHEMA, COAT_SCHEMA, VARIETY_SCHEMA].includes(recipe.schema) || recipe.generator !== generator)
    throw new Error("未対応の版");
  const choice = coatIds.indexOf(recipe.coat);
  const weights = readWeights(recipe.bases);
  const parts={};
  if(recipe.schema===PART_SCHEMA || "earBases" in recipe || "faceBases" in recipe){
    if(recipe.schema<PART_SCHEMA)throw new Error("耳と顔の見本には設計図の第11版以降が必要です");
    parts.earWeights=readWeights(recipe.earBases);
    parts.faceWeights=readWeights(recipe.faceBases);
  }
  if(recipe.schema!==VARIETY_SCHEMA && (recipe.schema===COAT_SCHEMA)!==("furBases" in recipe || "zoneBases" in recipe))
    throw new Error("被毛の見本と設計図の版が一致しません");
  if("furBases" in recipe)parts.furWeights=readWeights(recipe.furBases);
  if("zoneBases" in recipe)parts.zoneWeights=readWeights(recipe.zoneBases);
  if((recipe.schema===VARIETY_SCHEMA)!==("variety" in recipe))throw new Error("毛色と設計図の版が一致しません");
  let variety=null;
  if("variety" in recipe){
    const {id,version,broken}=isObject(recipe.variety)?recipe.variety:{};
    if(version!==1 || !(broken===null || within(broken,0,0xffffffff)) || !(id===null ? broken!==null : varieties.some(v=>v.id===id)))
      throw new Error("無効な毛色");
    variety=makeVariety(id,broken);
  }
  const colors = recipe.palette;
  const dewlap = recipe.schema === 9 ? 0 : recipe.dewlapPercent;
  if (!within(dewlap, 0, 100) || (recipe.schema === 9 && "dewlapPercent" in recipe))
    throw new Error("無効なマフマフの発達量");
  const face = {eye: recipe.eyeSizePercent, muzzle: recipe.muzzleLengthPercent, cheek: recipe.cheekWidthPercent};
  if (choice < 0 || !isObject(colors) || !validColor(colors.summer) || !validColor(colors.winter) ||
      !["tapered", "rounded"].includes(recipe.earShape) || !within(recipe.earWidthPercent, 65, 145) ||
      !within(face.eye, 70, 130) || !within(face.muzzle, 85, 115) || !within(face.cheek, 85, 115))
    throw new Error("無効な形・色・毛衣");
  const generation = recipe.generation ?? null;
  if (generation !== null) {
    if (!isObject(generation) || ![1, 2, 3, 4, 5].includes(generation.version)) throw new Error("未対応の抽選方式");
    rollAvatar(generation.seed, generation.earRevision, generation.version);
  }
  const pattern = recipe.pattern;
  if (!isObject(pattern) || ![1, 2, 3].includes(pattern.version) || typeof pattern.enabled !== "boolean" ||
      !(pattern.seed === null && !pattern.enabled || within(pattern.seed, 0, 0xffffffff)))
    throw new Error("無効な模様");
  const clean = {version: pattern.version, enabled: pattern.enabled, seed: pattern.seed};
  if (pattern.version >= 2) {
    const keys = pattern.version === 2 ? ORIGINAL_MARKS : MARKS;
    if (!isObject(pattern.marks) || keys.some(key => !within(pattern.marks[key], markMin(key), 100)))
      throw new Error("無効な部分模様");
    clean.marks = Object.fromEntries(keys.map(k => [k, pattern.marks[k]]));
  } else if ("marks" in pattern) throw new Error("部分模様には模様の第2版が必要です");
  return {
    choice, weights, face, dewlap, variety, ...parts,
    width: recipe.earWidthPercent,
    shape: recipe.earShape,
    colors: {summer: colors.summer, winter: colors.winter},
    generation: generation && {version: generation.version, seed: generation.seed, earRevision: generation.earRevision},
    pattern: clean
  };
}

/** The recipe with exactly the known keys, in a fixed order. */
export function normalRecipe(recipe) {
  const r = readRecipe(recipe);
  return {
    schema: recipe.schema,
    generator,
    ...(r.earWeights || r.furWeights || r.zoneWeights ? designBases(designWeights(r)) : {bases:designBases(r.weights).bases}),
    coat: coatIds[r.choice],
    earWidthPercent: r.width,
    earShape: r.shape,
    eyeSizePercent: r.face.eye,
    muzzleLengthPercent: r.face.muzzle,
    cheekWidthPercent: r.face.cheek,
    ...(recipe.schema === 9 ? {} : {dewlapPercent: r.dewlap}),
    palette: r.colors,
    ...(r.variety ? {variety:r.variety, schema:VARIETY_SCHEMA} : {}),
    generation: r.generation,
    pattern: r.pattern
  };
}

export const FORMAT = "usagi.avatar";
export const FORMAT_VERSION = 1;
export const LIMITS = {name: 50, author: 50, contact: 200};

// Names are shown to other people: one line, no control or invisible
// direction-changing characters.
function readText(value, limit, label) {
  if (value === undefined || value === null) return "";
  if (typeof value !== "string") throw new Error(label + "が文字列でない");
  const text = value.normalize("NFC").trim();
  if ([...text].length > limit) throw new Error(label + "が長すぎる");
  if (/[\u0000-\u001f\u007f-\u009f‎‏‪-‮⁦-⁩]/.test(text)) throw new Error(label + "に使えない文字");
  return text;
}

export const today = () => Math.floor(Date.now() / 86400000);

/** Check avatar data and return it with exactly the known keys. */
export function readAvatar(data) {
  if (!isObject(data) || data.format !== FORMAT || data.version !== FORMAT_VERSION) throw new Error("うさぎのデータではない、または未対応の版");
  if (data.termsVersion !== undefined && (typeof data.termsVersion !== "string" || !/^\d{1,4}\.\d{1,4}$/.test(data.termsVersion))) throw new Error("利用条件の版が不正です");
  if (!within(data.day, 0, 0xffff)) throw new Error("無効な日付");
  return {
    format: FORMAT,
    version: FORMAT_VERSION,
    name: readText(data.name, LIMITS.name, "名前"),
    author: readText(data.author, LIMITS.author, "作者"),
    contact: readText(data.contact, LIMITS.contact, "連絡先"),
    ...(data.termsVersion === undefined ? {} : {termsVersion:data.termsVersion}),
    day: data.day,
    recipe: normalRecipe(data.recipe)
  };
}

export function makeAvatar(recipe, {name, author, contact} = {}, day = today()) {
  return readAvatar({format: FORMAT, version: FORMAT_VERSION, termsVersion, name, author, contact, day, recipe});
}

// Link and embedded form: "U1." + base64url(deflate-raw(JSON)).
const PREFIX = "U1.";
export const CODE_LIMIT = 4000;
const PLAIN_LIMIT = 16384;

function toBase64Url(bytes) {
  let text = "";
  for (const byte of bytes) text += String.fromCharCode(byte);
  return btoa(text).replaceAll("+", "-").replaceAll("/", "_").replace(/=+$/, "");
}
function fromBase64Url(text) {
  const binary = atob(text.replaceAll("-", "+").replaceAll("_", "/"));
  return Uint8Array.from(binary, c => c.charCodeAt(0));
}
async function pump(bytes, transform, limit) {
  const writer = transform.writable.getWriter();
  // A corrupt stream rejects both ends; the read below reports it.
  writer.write(bytes).catch(() => {});
  writer.close().catch(() => {});
  const reader = transform.readable.getReader();
  const chunks = [];
  let size = 0;
  for (;;) {
    const {done, value} = await reader.read();
    if (done) break;
    size += value.length;
    if (size > limit) {
      await reader.cancel();
      throw new Error("データが大きすぎる");
    }
    chunks.push(value);
  }
  const out = new Uint8Array(size);
  let at = 0;
  for (const chunk of chunks) { out.set(chunk, at); at += chunk.length; }
  return out;
}

export async function encodeAvatar(avatar) {
  const plain = new TextEncoder().encode(JSON.stringify(readAvatar(avatar)));
  return PREFIX + toBase64Url(await pump(plain, new CompressionStream("deflate-raw"), PLAIN_LIMIT));
}

export async function decodeAvatar(code) {
  if (typeof code !== "string" || code.length > CODE_LIMIT || !/^U1\.[A-Za-z0-9_-]+$/.test(code))
    throw new Error("うさぎのリンクではない");
  let plain;
  try {
    plain = await pump(fromBase64Url(code.slice(PREFIX.length)), new DecompressionStream("deflate-raw"), PLAIN_LIMIT);
  } catch (error) {
    throw new Error(error.message === "データが大きすぎる" ? error.message : "リンクが壊れている");
  }
  let data;
  try {
    data = JSON.parse(new TextDecoder("utf-8", {fatal: true}).decode(plain));
  } catch {
    throw new Error("リンクが壊れている");
  }
  return readAvatar(data);
}

/** The page address with the avatar in the fragment, which browsers do not send to servers. */
export function shareUrl(pageUrl, code) {
  const url = new URL(pageUrl);
  url.search = "";
  url.hash = code;
  return url.href;
}

/** The avatar code in a fragment or a pasted link, or null when there is none. */
export function codeFromHash(text) {
  const at = String(text).indexOf("#");
  const code = at < 0 ? "" : String(text).slice(at + 1);
  return code.startsWith(PREFIX) ? code : null;
}
