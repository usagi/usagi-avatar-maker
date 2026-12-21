// Each release freezes its catalogue and draws. Independent streams let
// a local variation keep the other traits, including the markings, intact.
export const ROLL_VERSION = 3;
const originalCatalog = ["lepus-arcticus", "lepus-timidus", "netherland-dwarf", "french-angora", "pentalagus-furnessi"];

const six = [...originalCatalog, "lepus-americanus"];
const nine = [...six, "lepus-brachyurus", "holland-lop", "ochotona-princeps"];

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

export function rollAvatar(seed, earRevision = 0, version = ROLL_VERSION) {
  if (![1,2,3].includes(version)) throw new RangeError("未対応の抽選方式");
  const catalog = version === 1 ? originalCatalog : version === 2 ? six : nine;
  for (const n of [seed, earRevision]) {
    if (!Number.isInteger(n) || n < 0 || n > 0xffffffff) throw new RangeError("シードの範囲外");
  }
  // Small families keep a recognisable silhouette. All nine remain possible.
  const drawCount = stream(seed, "count")();
  const count = 1 + Math.floor((version === 3 ? drawCount ** 2 : drawCount) * catalog.length);
  const pool = [...catalog];
  const choose = stream(seed, "selection");
  const entries = [];
  while (entries.length < count) {
    const [id] = pool.splice(Math.floor(choose() * pool.length), 1);
    entries.push({id, version: 1, weight: 1 + Math.floor(stream(seed, "weight/" + id)() * (version === 3 ? 5 : 9))});
  }
  // Asymmetric triangular distribution, mode at the base width (100%).
  const u = stream(seed, "earWidth", earRevision)();
  const width = u < 35/80 ? 65 + Math.sqrt(u*80*35) : 145 - Math.sqrt((1-u)*80*45);
  function color(season) {
    const draw = stream(seed, "color/" + season);
    return draw() < 0.5 ? null : "#" + Math.floor(draw()*0x1000000).toString(16).padStart(6,"0");
  }
  return {
    generation: {version, seed, earRevision},
    ...(version === 3 ? {face: rollFace(seed), dewlap: rollDewlap(seed)} : {}),
    bases: entries,
    earWidthPercent: Math.round(width),
    earShape: stream(seed,"earShape")() < 0.5 ? "tapered" : "rounded",
    palette: {summer: color("summer"), winter: color("winter")},
    patternSeed: Math.floor(stream(seed,"pattern")()*4294967296),
    coatIndex: Math.floor(stream(seed,"coat")()*(version === 3 ? 2 : 6))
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
