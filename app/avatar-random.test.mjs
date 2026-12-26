import { test } from "node:test";
import assert from "node:assert/strict";
import { rollAvatar } from "./avatar-random.js";
import { species } from "./species.js";
import { createHash } from "node:crypto";

test("the published draws give the same rabbits, bodies included", () => {
  const all = createHash("sha256");
  for (let version = 1; version <= 4; version++)
    for (let seed = 0; seed < 3000; seed++) all.update(JSON.stringify(rollAvatar(seed, 0, version)));
  // What the published 1.1.1 gives for the same seeds.
  assert.equal(all.digest("hex"), "9d95837014c2fe1e5bee9d97f03d9217e94f7e30cf4a0a3180a1c87c2e265876");
});

test("released catalogs reproduce the saved 314159 examples", () => {
  for (const [version, id, weight] of [[1, "french-angora", 5], [2, "pentalagus-furnessi", 2]]) {
    assert.deepEqual(rollAvatar(314159, 0, version), {
      generation: {version, seed: 314159, earRevision: 0},
      bases: [{id, version: 1, weight}, {id: "lepus-timidus", version: 1, weight: 4}],
      earWidthPercent: 117, earShape: "tapered", palette: {summer: null, winter: null},
      patternSeed: 3929294066, coatIndex: 0
    });
  }
});

test("rerolling ear width preserves every other sampled trait", () => {
  for (const [version, size] of [[1, 5], [2, 6]]) {
    const counts = Array(size).fill(0);
    const members = new Map();
    let changed = 0;
    for (let seed = 0; seed < 10000; seed++) {
      const original = rollAvatar(seed, 0, version);
      const rerolled = rollAvatar(seed, 1, version);
      const {bases, earWidthPercent} = original;
      assert.ok(earWidthPercent >= 65 && earWidthPercent <= 145);
      assert.equal(new Set(bases.map(base => base.id)).size, bases.length);
      counts[bases.length - 1]++;
      for (const {id, weight} of bases) {
        assert.ok(Number.isInteger(weight) && weight >= 1 && weight <= 9);
        members.set(id, (members.get(id) ?? 0) + 1);
      }
      if (rerolled.earWidthPercent !== earWidthPercent) changed++;
      assert.deepEqual(rerolled, {...original, generation: {...original.generation, earRevision: 1},
        earWidthPercent: rerolled.earWidthPercent});
    }
    assert.ok(changed > 9000);
    assert.equal(members.size, size);
    assert.ok(counts.every(n => Math.abs(n - 10000 / size) < 170));
    assert.equal(members.has("lepus-americanus"), version === 2);
  }
});

test("seed and revision support the unsigned 32-bit boundaries", () => {
  for (const seed of [0, 0xffffffff]) assert.equal(rollAvatar(seed, seed).generation.seed, seed);
  for (const invalid of [-1, 0x100000000, NaN, 0.5]) {
    assert.throws(() => rollAvatar(invalid), RangeError);
    assert.throws(() => rollAvatar(0, invalid), RangeError);
  }
  assert.throws(() => rollAvatar(0, 0, 999), RangeError);
});

test("version 3 covers all nine samples and varies face and dewlap independently of ear width", () => {
  const seen = new Set();
  for (let seed = 0; seed < 1000; seed++) {
    const r = rollAvatar(seed, 0, 3);
    for (const b of r.bases) {
      seen.add(b.id);
      assert.ok(b.weight >= 1 && b.weight <= 5);
    }
    assert.ok(r.coatIndex <= 1);
    assert.ok(r.face.eye >= 70 && r.face.eye <= 130);
    assert.ok([r.face.muzzle, r.face.cheek].every(n => n >= 85 && n <= 115));
    assert.ok(r.dewlap >= 0 && r.dewlap <= 100);
    const second = rollAvatar(seed, 1, 3);
    assert.deepEqual(second, {...r, generation: {...r.generation, earRevision: 1}, earWidthPercent: second.earWidthPercent});
  }
  assert.equal(seen.size, 9);
  const example = rollAvatar(314159, 0, 3);
  assert.deepEqual(example.face, {eye: 98, muzzle: 98, cheek: 101});
  assert.equal(example.dewlap, 31);
  assert.deepEqual(example.bases, [{id:"lepus-brachyurus", version:1, weight:4}]);
});

test("version 4 changes only the colours, and draws them from real coats", () => {
  let coloured = 0;
  for (let seed = 0; seed < 5000; seed++) {
    const old = rollAvatar(seed, 0, 3), now = rollAvatar(seed, 0, 4);
    assert.deepEqual({...now, generation: old.generation, palette: old.palette}, old);
    for (const season of ["summer", "winter"]) {
      assert.equal(now.palette[season] === null, old.palette[season] === null);
      if (now.palette[season] === null) continue;
      assert.match(now.palette[season], /^#[0-9a-f]{6}$/);
      const [r, g, b] = [1, 3, 5].map(i => parseInt(now.palette[season].slice(i, i + 2), 16));
      // Never green, blue, pink or purple: red leads, then green, then blue, and only fawns are strong.
      assert.ok(r >= g && g >= b && r - b <= 96, now.palette[season]);
      coloured++;
    }
  }
  assert.ok(coloured > 4000);
});

test("version 5 draws from all thirteen samples in the colours of version 4", () => {
  const seen = new Set();
  for (let seed = 0; seed < 2000; seed++) {
    const old = rollAvatar(seed, 0, 4), now = rollAvatar(seed, 0, 5);
    now.bases.forEach(b => seen.add(b.id));
    assert.deepEqual({...now, generation: old.generation, bases: old.bases}, old);
  }
  assert.equal(seen.size, 13);
  assert.ok(rollAvatar(20, 0, 5).bases.every(b => b.version === species.find(s => s.id === b.id).version));
  assert.throws(() => rollAvatar(1, 0, 6), RangeError);
});
