import test from "node:test";
import assert from "node:assert/strict";
import { mp4 } from "./film.js";

test("an MP4 keeps its boxes nested, its pictures findable and its length right", () => {
  const frames = [[1, 2, 3], [4], [5, 6]].map((d, i) => ({ data: Uint8Array.from(d), key: i === 0 }));
  const file = mp4(frames, Uint8Array.from([1, 100, 0, 40]), 1280, 886), view = new DataView(file.buffer);
  const name = at => String.fromCharCode(...file.subarray(at + 4, at + 8));
  const inside = (from, to) => {
    const found = [];
    for (let at = from; at < to; at += view.getUint32(at)) found.push([name(at), at]);
    return found;
  };
  const top = inside(0, file.length);
  assert.deepEqual(top.map(b => b[0]), ["ftyp", "moov", "mdat"]);
  const open = (at, skip = 8) => new Map(inside(at + skip, at + view.getUint32(at)));
  const moov = open(top[1][1]), mdia = open(open(moov.get("trak")).get("mdia")), stbl = open(open(mdia.get("minf")).get("stbl"));
  assert.equal(view.getUint32(moov.get("mvhd") + 24) / view.getUint32(moov.get("mvhd") + 20), 3 / 30);
  const first = view.getUint32(stbl.get("stco") + 16);
  assert.deepEqual([...file.subarray(first, first + 6)], [1, 2, 3, 4, 5, 6]);
  assert.deepEqual([0, 1, 2].map(i => view.getUint32(stbl.get("stsz") + 20 + 4 * i)), [3, 1, 2]);
  assert.equal(view.getUint32(stbl.get("stss") + 12), 1);
  const avc1 = stbl.get("stsd") + 16;
  assert.equal(name(avc1), "avc1");
  assert.deepEqual([view.getUint16(avc1 + 32), view.getUint16(avc1 + 34)], [1280, 886]);
  assert.equal(name(avc1 + 86), "avcC");
});
