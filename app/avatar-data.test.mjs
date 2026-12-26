import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { bases, designWeights, hasFormer, renew, normalRecipe, plainMarks, CODE_LIMIT, codeFromHash, decodeAvatar, encodeAvatar, makeAvatar, readAvatar, readRecipe, shareUrl } from "./avatar-data.js";

const example = JSON.parse(readFileSync(new URL("./examples/trio.usagi.json", import.meta.url), "utf8"));
const recipe = example.recipe;

test("the bundled example is valid avatar data", () => {
  const avatar = readAvatar(example);
  assert.deepEqual(avatar, example);
  // One weight for each row of the catalogue, in its order; the example mixes three of them.
  const mixed = {"lepus-timidus": 3, "french-angora": 1, "pentalagus-furnessi": 2};
  assert.deepEqual(readRecipe(recipe).weights, bases.map((s) => mixed[s.id] ?? 0));
});

test("a link round-trips the avatar and fits a 2,000 character post", async () => {
  const avatar = makeAvatar(recipe, {name: "こはる", author: "うさぎ好き", contact: "https://example.org/@usagi"}, 20793);
  const code = await encodeAvatar(avatar);
  assert.match(code, /^U1\.[A-Za-z0-9_-]+$/);
  const url = shareUrl("https://example.org/maker/?studio=1#old", code);
  assert.equal(url, "https://example.org/maker/#" + code);
  assert.ok(url.length < 2000, String(url.length));
  assert.deepEqual(await decodeAvatar(codeFromHash(url)), avatar);
});

test("a recipe with every optional part set still fits", async () => {
  const full = {...recipe, generation: {version: 2, seed: 4294967295, earRevision: 3}, pattern: {version: 1, enabled: true, seed: 4294967295},
    bases: ["lepus-arcticus", "lepus-timidus", "netherland-dwarf", "french-angora", "pentalagus-furnessi", "lepus-americanus"].map((id, i) => ({id, version: 1, weight: 4294967290 + i}))};
  const avatar = makeAvatar(full, {name: "あ".repeat(50), author: "い".repeat(50), contact: "う".repeat(200)}, 65535);
  const code = await encodeAvatar(avatar);
  assert.ok(code.length < 2000, String(code.length));
  assert.deepEqual(await decodeAvatar(code), avatar);
});

test("unknown keys are dropped and names are trimmed", () => {
  const avatar = readAvatar({...example, name: "  ゆき  ", extra: 1, recipe: {...recipe, extra: 2}});
  assert.equal(avatar.name, "ゆき");
  assert.ok(!("extra" in avatar) && !("extra" in avatar.recipe));
});

test("invalid data is refused", async () => {
  for (const bad of [
    null, [], {...example, format: "other"}, {...example, version: 2}, {...example, day: -1}, {...example, day: 1.5},
    {...example, name: 5}, {...example, name: "a".repeat(51)}, {...example, name: "a\nb"}, {...example, author: "‮evil"},
    {...example, contact: "x".repeat(201)},
    {...example, recipe: {...recipe, schema: 8}}, {...example, recipe: {...recipe, generator: "other"}},
    {...example, recipe: {...recipe, earWidthPercent: 200}}, {...example, recipe: {...recipe, eyeSizePercent: 69}},
    {...example, recipe: {...recipe, palette: {summer: "red", winter: null}}}, {...example, recipe: {...recipe, coat: "rainbow"}},
    {...example, recipe: {...recipe, bases: []}}, {...example, recipe: {...recipe, bases: [{id: "cat", version: 1, weight: 1}]}},
    {...example, recipe: {...recipe, bases: [{id: "holland-lop", version: 3, weight: 1}]}}, {...example, recipe: {...recipe, bases: [{id: "dutch", version: 2, weight: 1}]}},
    {...example, recipe: {...recipe, bases: [{id: "holland-lop", version: 1, weight: 1}, {id: "holland-lop", version: 2, weight: 1}]}},
    {...example, recipe: {...recipe, bases: [recipe.bases[0], recipe.bases[0]]}},
    {...example, recipe: {...recipe, pattern: {version: 1, enabled: true, seed: null}}},
    {...example, recipe: {...recipe, generation: {version: 6, seed: 1, earRevision: 0}}}
  ]) assert.throws(() => readAvatar(bad), undefined, JSON.stringify(bad)?.slice(0, 80));
  const code = await encodeAvatar(example);
  for (const bad of ["", "U1.", "U2." + code.slice(3), code.slice(0, -6), code + "!", "U1." + "A".repeat(CODE_LIMIT), 5, null])
    await assert.rejects(decodeAvatar(bad), undefined, String(bad).slice(0, 40));
});

test("an oversized payload is refused before it is parsed", async () => {
  const bytes = new TextEncoder().encode(JSON.stringify({...example, junk: "x".repeat(200000)}));
  const stream = new Blob([bytes]).stream().pipeThrough(new CompressionStream("deflate-raw"));
  const packed = new Uint8Array(await new Response(stream).arrayBuffer());
  const code = "U1." + Buffer.from(packed).toString("base64url");
  assert.ok(code.length < CODE_LIMIT);
  await assert.rejects(decodeAvatar(code), /大きすぎる/);
});

test("only this app's codes are taken from a fragment", () => {
  assert.equal(codeFromHash("#U1.abc"), "U1.abc");
  assert.equal(codeFromHash("https://example.org/#U1.abc"), "U1.abc");
  assert.equal(codeFromHash("#section"), null);
  assert.equal(codeFromHash("https://example.org/"), null);
});

test("dewlap is independent of facial proportions and absent in legacy recipes", async () => {
  assert.equal(readRecipe(recipe).dewlap, 0);
  for (const dewlapPercent of [0, 47, 100]) {
    const next = {...recipe, schema: 10, dewlapPercent};
    const avatar = makeAvatar(next, example);
    const loaded = await decodeAvatar(await encodeAvatar(avatar));
    assert.equal(loaded.recipe.dewlapPercent, dewlapPercent);
    assert.deepEqual(readRecipe(loaded.recipe).face, readRecipe(recipe).face);
  }
  for (const dewlapPercent of [undefined, null, -1, 101, 2.5, "30"])
    assert.throws(() => readRecipe({...recipe, schema: 10, dewlapPercent}));
});

test("local marks travel independently of the random coat and reject malformed controls", async () => {
  const marks = {...plainMarks(), width:78, shift:-38, frontL:60, hindR:-27, earL:-100};
  const pattern = {version:2, enabled:false, seed:null, marks};
  const data = makeAvatar({...recipe, pattern}, example, 20793);
  const back = await decodeAvatar(await encodeAvatar(data));
  assert.deepEqual(back.recipe.pattern, pattern);
  for (const bad of [{height:101}, {frontR:-101}, {earL:0.2}, {width:-1}, {shift:undefined}])
    assert.throws(() => readRecipe({...recipe, pattern:{...pattern, marks:{...marks,...bad}}}));
});

test("third-generation markings preserve independent sides and patch placement in links", async () => {
  const marks = {...plainMarks(3), bib:77, collar:81, eyeL:-90, eyeR:50,
    position2:-60, arc2:95, size2:44, stretch2:100, arc4:-65, size4:-66};
  const pattern = {version:3, enabled:true, seed:42, marks};
  const data = makeAvatar({...recipe, pattern}, example, 20793);
  const code = await encodeAvatar(data);
  assert.ok(code.length < 1800);
  assert.deepEqual((await decodeAvatar(code)).recipe.pattern, pattern);
  for (const bad of [{bib:-1},{collar:101},{eyeL:-101},{arc2:105},{stretch2:-1},{size2:null},{position1:2.5}])
    assert.throws(()=>readRecipe({...recipe,pattern:{...pattern,marks:{...marks,...bad}}}));
});

test("all six moult stages preserve two colours, a blaze and the random pattern in links", async () => {
  const pattern = {version:3, enabled:true, seed:421, marks:{...plainMarks(3),width:48}};
  const palette = {summer:"#a87d59",winter:"#eaeaea"};
  for(const season of ["spring","autumn"])for(const phase of ["start","early","late"]){
    const coat=phase+"-"+season;
    const data=makeAvatar({...recipe,coat,pattern,palette},example);
    const {recipe:restored}=await decodeAvatar(await encodeAvatar(data));
    assert.equal(restored.coat,coat);
    assert.deepEqual(restored.pattern,pattern);
    assert.deepEqual(restored.palette,palette);
  }
});

test("portable terms editions survive sharing without rewriting legacy records", async () => {
  const {termsVersion,usageTerms}=await import("./avatar-terms.js");
  const current=makeAvatar(recipe);
  assert.equal(current.termsVersion,termsVersion);
  assert.ok(usageTerms.includes("第"+termsVersion+"版"));
  assert.deepEqual(await decodeAvatar(await encodeAvatar(example)),example);
  assert.deepEqual(readAvatar({...current,usageTerms:"untrusted"}),current);
  assert.throws(()=>readAvatar({...current,termsVersion:"<script>"}));
  const future={...current,termsVersion:"2.0"};
  assert.deepEqual(await decodeAvatar(await encodeAvatar(future)),future);
});

test("a named coat colour travels with the recipe", async () => {
  const plain = {...recipe, schema: 10, dewlapPercent: 0, bases: [{id: "holland-lop", version: 1, weight: 1}]};
  for (const variety of [{id: "siamese-sable", version: 1, broken: null}, {id: "orange", version: 1, broken: 4294967295}, {id: null, version: 1, broken: 0}]) {
    const next = {...plain, schema: 13, variety};
    assert.deepEqual(readRecipe(next).variety, variety);
    const avatar = readAvatar({...example, recipe: next});
    assert.equal(avatar.recipe.schema, 13);
    assert.deepEqual(await decodeAvatar(await encodeAvatar(avatar)), avatar);
  }
  // Rabbits without one keep the form and the version they had.
  assert.ok(!("variety" in readAvatar({...example, recipe: plain}).recipe));
  assert.equal(readRecipe(plain).variety, null);
  for (const variety of [null, {}, {id: "plaid", version: 1, broken: null}, {id: null, version: 1, broken: null}, {id: "orange", version: 2, broken: null}, {id: "orange", version: 1, broken: -1}])
    assert.throws(() => readRecipe({...plain, schema: 13, variety}));
  assert.throws(() => readRecipe({...plain, schema: 13}));
  assert.throws(() => readRecipe({...plain, variety: {id: "orange", version: 1, broken: null}}));
});

test("a link made by 1.1.1 keeps its bodies until they are renewed", async () => {
  // Written by the published 1.1.1: a lop and mountain hare mix with dwarf ears and a lop face.
  const code = "U1.hZHNTiMxEITfpfbqoJmABOsj5z2sFGn3gDg0diW28HhG_iFKojksb8Kz8SJoJstfJMSxW191dVcfsO5TJwUaNcvGn8mDFElQeGDKvo_QrUKUjtB4fnx8_vcEBanF9QkaUDB9LGLKsShMXf7zqkR71kDByg562Vy1S4VE4wdCH5CNYyfQbauwYWSSMo90krjIpdrdooXCnWRm6JsDvIVG4FDzovjO25pPttzSb1yBbkf1n3Z9CBLtIvTDF-z5eKtASdefbSKLY5q1ditp_aXTrcJaDE_k3_vOStPPwW99LJwip6S_3hb3m8kwTtQUGSWtnEyhIfU1WtoJ3XHl93wnmwuFru73gb8YNx9m_LxUMI68PxndnCtYboMMb71lozBIYCnHD9WuY4KONQT1uqXGD9NcyQUxvv1tPu5IDVIKU5zkH89mlLtAC72WkKmQORWTZBzHFw";
  const {recipe} = await decodeAvatar(code);
  assert.deepEqual([recipe.bases, recipe.earBases, recipe.faceBases].map(row => row.map(b => [b.id, b.version, b.weight])).map(row => row.sort()),
    [[["holland-lop", 1, 3], ["lepus-timidus", 1, 1]], [["netherland-dwarf", 1, 1]], [["holland-lop", 1, 1]]]);
  const at = (id, version) => bases.findIndex(b => b.id === id && b.version === version), n = bases.length;
  const row = designWeights(readRecipe(recipe));
  assert.deepEqual([row[at("holland-lop", 1)], row[at("holland-lop", 2)], row[n + at("netherland-dwarf", 1)]], [3, 0, 1]);
  assert.equal(await encodeAvatar(await decodeAvatar(code)), code);
  assert.ok(hasFormer(recipe));
  const now = structuredClone(recipe);
  renew(now);
  assert.ok(!hasFormer(now));
  assert.deepEqual(now, normalRecipe(now));
  assert.deepEqual(now.bases.map(b => b.weight), recipe.bases.map(b => b.weight));
  assert.equal(designWeights(readRecipe(now))[at("holland-lop", 2)], 3);
  // Nothing but the versions changed.
  const plain = r => JSON.stringify(r).replace(/"version":2,"weight"/g, '"version":1,"weight"');
  assert.equal(plain(now), plain(recipe));
});
