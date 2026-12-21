// An update or a damaged asset must never load the previous skin.
import {test} from "node:test";
import assert from "node:assert/strict";
import {gzipSync} from "node:zlib";
import {createHash} from "node:crypto";
import {initialSkin} from "./first.js";
const digest = data => createHash("sha256").update(data).digest("hex");
const wasm = Buffer.from("build-a"), raw = new Uint8Array(64);
const packed = gzipSync(raw);

test("the startup asset belongs to one WASM build", async t => {
  const info = {generator:digest(wasm),digest:digest(packed),bytes:raw.length};
  const fetch = t.mock.method(globalThis,"fetch",async url =>
    url.endsWith(".json") ? Response.json(info) : new Response(packed));
  assert.equal(await initialSkin(Buffer.from("build-b")),undefined);
  assert.equal(fetch.mock.callCount(),1);
  assert.deepEqual(await initialSkin(wasm),raw);
  const warn = t.mock.method(console,"warn",()=>{});
  info.digest = "a".repeat(64);
  assert.equal(await initialSkin(wasm),undefined);
  assert.equal(warn.mock.callCount(),1);
});
