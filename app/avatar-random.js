// Each release freezes its catalogue and draws. Independent streams let
// a local variation keep the other traits, including the markings, intact.
// Version 4 draws coat colours only from those rabbits, hares and pikas wear.
// Version 5 adds the Dutch, the Mini Rex, the Lionhead and the European rabbit to the draw,
// and takes every sample in its current version; the earlier draws keep the bodies they had.
import {sample} from "./avatar-data.js";
export const ROLL_VERSION = 5;
const originalCatalog = ["lepus-arcticus", "lepus-timidus", "netherland-dwarf", "french-angora", "pentalagus-furnessi"];

const six = [...originalCatalog, "lepus-americanus"];
const nine = [...six, "lepus-brachyurus", "holland-lop", "ochotona-princeps"];
const thirteen = [...nine, "dutch", "mini-rex", "lionhead", "oryctolagus-cuniculus"];

function stream(seed, field, revision = 0) {
  let state = (2166136261 ^ seed) >>> 0;
  for (const ch of field) state = Math.imul(state ^ ch.charCodeAt(0), 16777619);
  state ^= Math.imul(revision, 0x85ebca6b);
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let x = Math.imul(state ^ state >>> 15, state | 1);
    x ^= x + Math.imul(x ^ x >>> 7, x | 61);
    return ((x ^ x >>> 14) >>> 0) / 4294967296;
  };
}

// White through fawn and chestnut to black, and white through the greys to black. A draw lands
// between two neighbours, so colours keep varying without leaving the family.
const COATS = [
  [0xf3f0e8, 0xe6d9c2, 0xd9b48a, 0xb98a5e, 0x7d5638, 0x4a362b, 0x2b2725],
  [0xf3f0e8, 0xc4c3be, 0x9c9b96, 0x6b6a69, 0x2b2725]
];
function naturalCoat(draw) {
  const line = COATS[draw() < 0.72 ? 0 : 1];
  const at = draw() * (line.length - 1), i = Math.min(Math.floor(at), line.length - 2);
  const mix = shift => Math.round((line[i] >> shift & 255) + ((line[i + 1] >> shift & 255) - (line[i] >> shift & 255)) * (at - i));
  return "#" + (mix(16) << 16 | mix(8) << 8 | mix(0)).toString(16).padStart(6, "0");
}

export function rollAvatar(seed, earRevision = 0, version = ROLL_VERSION) {
  if (![1,2,3,4,5].includes(version)) throw new RangeError("未対応の抽選方式");
  const catalog = version === 1 ? originalCatalog : version === 2 ? six : version < 5 ? nine : thirteen;
  for (const n of [seed, earRevision]) {
    if (!Number.isInteger(n) || n < 0 || n > 0xffffffff) throw new RangeError("シードの範囲外");
  }
  // Small families keep a recognisable silhouette. All of the catalogue remains possible.
  const drawCount = stream(seed, "count")();
  const count = 1 + Math.floor((version >= 3 ? drawCount ** 2 : drawCount) * catalog.length);
  const pool = [...catalog];
  const choose = stream(seed, "selection");
  const entries = [];
  while (entries.length < count) {
    const [id] = pool.splice(Math.floor(choose() * pool.length), 1);
    const weight = 1 + Math.floor(stream(seed, "weight/" + id)() * (version >= 3 ? 5 : 9));
    entries.push(version >= 5 ? sample(id, weight) : {id, version: 1, weight});
  }
  // Asymmetric triangular distribution, mode at the base width (100%).
  const u = stream(seed, "earWidth", earRevision)();
  const width = u < 35/80 ? 65 + Math.sqrt(u*80*35) : 145 - Math.sqrt((1-u)*80*45);
  function color(season) {
    const draw = stream(seed, "color/" + season);
    if (draw() < 0.5) return null;
    return version >= 4 ? naturalCoat(draw) : "#" + Math.floor(draw()*0x1000000).toString(16).padStart(6,"0");
  }
  return {
    generation: {version, seed, earRevision},
    ...(version >= 3 ? {face: rollFace(seed), dewlap: rollDewlap(seed)} : {}),
    bases: entries,
    earWidthPercent: Math.round(width),
    earShape: stream(seed,"earShape")() < 0.5 ? "tapered" : "rounded",
    palette: {summer: color("summer"), winter: color("winter")},
    patternSeed: Math.floor(stream(seed,"pattern")()*4294967296),
    coatIndex: Math.floor(stream(seed,"coat")()*(version >= 3 ? 2 : 6))
  };
}

// Centre the face on the chosen mix. Extremely developed dewlaps are rarer.
function rollFace(seed) {
  const centred = (key, range) => {
    const draw = stream(seed, key);
    return 100 + Math.round((draw() - draw()) * range);
  };
  return {eye: centred("eye", 30), muzzle: centred("muzzle", 15), cheek: centred("cheek", 15)};
}

function rollDewlap(seed) {
  return Math.round(100 * stream(seed, "dewlap")() ** 3);
}

export function varyPart(recipe, part, seed) {
  const draw = rollAvatar(seed);
  if (part === "ears") {
    recipe.earWidthPercent = draw.earWidthPercent;
    recipe.earShape = draw.earShape;
  } else if (part === "face") {
    recipe.eyeSizePercent = draw.face.eye;
    recipe.muzzleLengthPercent = draw.face.muzzle;
    recipe.cheekWidthPercent = draw.face.cheek;
  } else if (part === "dewlap") {
    recipe.dewlapPercent = draw.dewlap;
  } else {
    throw new RangeError("未知の部位");
  }
}
