// Exercise the startup script without a renderer, including unavailable OS/storage.
import test from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {runInNewContext} from "node:vm";
const script = readFileSync(new URL("./theme.js", import.meta.url), "utf8");
const dark = "annular-eclipse", light = "midnight-sun", moon = "lunar-eclipse";
function start(saved = null, deny = "") {
  const dataset = {}, warning = {}, select = {
    add(option) { this.legacy = option.value; },
    querySelector() { return { remove: () => delete this.legacy }; },
  };
  const media = [new EventTarget(), new EventTarget()];
  runInNewContext(script, {
    URLSearchParams, location: {search:""},
    Option: class { constructor(_, value) { this.value = value; } },
    matchMedia: query => media[Number(query.includes("light"))],
    document: {
      documentElement: { dataset },
      addEventListener: (_, run) => run(),
      getElementById: id => id === "appearance" ? select : warning,
    },
    localStorage: {
      getItem() { if (deny === "read") throw Error(); return saved; },
      setItem(_, value) { if (deny === "write") throw Error(); saved = value; },
    },
  });
  return {
    select, warning, saved: () => saved, theme: () => dataset.unTheme,
    change(value) { select.value = value; select.onchange(); },
    os(d, l) {
      media[0].matches = d; media[1].matches = l;
      media.forEach(m => m.dispatchEvent(new Event("change")));
      return dataset.unTheme;
    },
  };
}
test("System remembers only daily colours in memory", () => {
  const a = start();
  assert.equal(a.select.value, "system");
  assert.equal(a.theme(), dark);
  assert.equal(a.os(false, true), light);
  assert.equal(a.os(true, true), light);
  assert.equal(a.os(false, false), light);
  assert.equal(a.os(true, false), dark);
  assert.equal(a.saved(), null);
  a.change(light);
  assert.equal(a.os(false, false), light);
  a.change("system");
  assert.equal(a.theme(), light);
  assert.equal(a.saved(), "system");
});
test("previous preference survives until explicitly changed", () => {
  for (const value of [moon, light, dark]) {
    const a = start(value);
    assert.equal(a.os(true, false), value);
    assert.equal(a.os(false, true), value);
    assert.equal(a.saved(), value);
    if (value === moon) assert.equal(a.select.legacy, moon);
    a.change(dark);
    assert.equal(a.select.legacy, undefined);
    assert.equal(start(a.saved()).theme(), dark);
  }
});
test("protected and invalid storage never loses the original", () => {
  for (const [raw, deny] of [["future",""],["",""],[light,"read"],[moon,"write"]]) {
    const a = start(raw, deny);
    assert.equal(a.theme(), moon);
    a.change(dark);
    assert.equal(a.warning.hidden, false);
    assert.equal(a.saved(), raw);
  }
});
