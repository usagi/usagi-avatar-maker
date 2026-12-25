import { test } from "node:test";
import assert from "node:assert/strict";
import { codeFromFile, JSON_LIMIT } from "./avatar-file.js";
import { encodeAvatar, makeAvatar, plainMarks } from "./avatar-data.js";

const code = "U1.abc-DEF_123";
const bytes = text => new TextEncoder().encode(text);

function glb(doc, lie = 0) {
  let json = bytes(typeof doc === "string" ? doc : JSON.stringify(doc));
  const out = new Uint8Array(20 + json.length + 8);
  const view = new DataView(out.buffer);
  out.set(bytes("glTF"));
  view.setUint32(4, 2, true);
  view.setUint32(8, out.length, true);
  view.setUint32(12, json.length + lie, true);
  out.set(bytes("JSON"), 16);
  out.set(json, 20);
  return out;
}

function tar(entries) {
  const blocks = [];
  for (const [name, text] of entries) {
    const data = bytes(text), header = new Uint8Array(512);
    header.set(bytes(name));
    header.set(bytes(data.length.toString(8).padStart(11, "0")), 124);
    blocks.push(header, data, new Uint8Array((512 - data.length % 512) % 512));
  }
  blocks.push(new Uint8Array(1024));
  return new Blob(blocks);
}
const gzip = async blob => new Uint8Array(await new Response(blob.stream().pipeThrough(new CompressionStream("gzip"))).arrayBuffer());
const packageWith = text => gzip(tar([
  ["aaaa/asset", "class Importer {}"], ["aaaa/pathname", "Assets/Lagomorphs/Editor/LagomorphRigImporter.cs"],
  ["bbbb/asset", text], ["bbbb/asset.meta", "guid: bbbb"], ["bbbb/pathname", "Assets/Lagomorphs/Hana-12345678/UsagiAvatar.txt"],
]));

test("the code is read from a VRM's own extension", async () => {
  assert.equal(await codeFromFile(glb({asset: {version: "2.0"}, extensions: {USAGI_avatar: {data: code}}})), code);
});

test("a glTF without a rabbit, or with something else in its place, is refused", async () => {
  for (const doc of [{asset: {}}, {extensions: {USAGI_avatar: {}}}, {extensions: {USAGI_avatar: {data: 7}}}, {extensions: {USAGI_avatar: {data: "U1.<script>"}}},
    {extensions: {USAGI_avatar: {data: "U1." + "a".repeat(5000)}}}, null, []]) {
    await assert.rejects(codeFromFile(glb(doc)), /入っていない/);
  }
});

test("a broken or oversized glTF is refused before it is parsed", async () => {
  await assert.rejects(codeFromFile(glb("{not json")), /壊れている/);
  await assert.rejects(codeFromFile(glb({}, 100)), /壊れている/);
  await assert.rejects(codeFromFile(glb({}, JSON_LIMIT)), /大きすぎる/);
  await assert.rejects(codeFromFile(glb({}).subarray(0, 12)), /壊れている/);
});

test("the code is read from a package's UsagiAvatar.txt", async () => {
  assert.equal(await codeFromFile(await packageWith(`Hana\n\nAvatar data:\n${code}\n\nterms\n`)), code);
});

test("rabbit name resembling a share code does not shadow the real Avatar data code", async () => {
  const realCode = await encodeAvatar(makeAvatar({
    schema: 10,
    generator: "hare-study-1",
    bases: [{ id: "holland-lop", version: 1, weight: 1 }],
    coat: "summer",
    earWidthPercent: 100,
    earShape: "rounded",
    eyeSizePercent: 100,
    muzzleLengthPercent: 100,
    cheekWidthPercent: 100,
    dewlapPercent: 0,
    palette: { summer: null, winter: null },
    generation: null,
    pattern: { version: 3, enabled: false, seed: null, marks: plainMarks(3) },
  }, { name: "U1.A" }, 20800));
  assert.equal(await codeFromFile(await packageWith(`U1.A\n\nAvatar data (open this in the maker):\n${realCode}\n\nterms\n`)), realCode);
  assert.equal(await codeFromFile(await packageWith(`U1.A\n\n${realCode}\n\nterms\n`)), realCode);
});

test("a package without the file or without a code in it is refused", async () => {
  await assert.rejects(codeFromFile(await packageWith("no code here\n")), /入っていない/);
  await assert.rejects(codeFromFile(await gzip(tar([["aaaa/asset", code], ["aaaa/pathname", "Assets/Other.txt"]]))), /入っていない/);
  const cut = await packageWith(code);
  await assert.rejects(codeFromFile(cut.subarray(0, 12)), /壊れている|入っていない/);
});

test("other files are refused by their first bytes", async () => {
  await assert.rejects(codeFromFile(bytes("{\"format\":\"usagi.avatar\"}")), /ではない/);
  await assert.rejects(codeFromFile(new Uint8Array(0)), /ではない/);
  await assert.rejects(codeFromFile("glTF"), /読めない/);
});
