// An update or a damaged asset must never load the previous skin.
import {test} from "node:test";
import assert from "node:assert/strict";
import {gzipSync} from "node:zlib";
import {createHash} from "node:crypto";
import {initialSkin,receive} from "./first.js";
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

test("a slow line is waited for only while the rest is near", async () => {
  const line = (count, ms) => {
    let clock = 0, sent = 0;
    const body = new ReadableStream({pull(c) { if (sent === count) return c.close(); clock += ms; sent++; c.enqueue(new Uint8Array([sent])); }}, {highWaterMark: 0});
    return receive(new Response(body, {headers: {"content-length": String(count)}}), () => {}, () => clock);
  };
  // Fourteen seconds in all, which the former ten-second limit threw away.
  assert.deepEqual([...await line(4, 3500)], [1, 2, 3, 4]);
  // Forty seconds in all: given up at the first look, not after a long wait.
  await assert.rejects(line(40, 1000), /too slow/);
});
