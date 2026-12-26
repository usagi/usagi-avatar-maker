// node --test app/atelier.test.mjs: the parts of the atelier that need no page.
import test from "node:test";
import assert from "node:assert/strict";
import { sharesOf, chooseBody, toggleSample, coatColourName } from "./atelier.js";

const recipe = (coat, ...ids) => ({ coat, bases: ids.map(id => ({ id, version: 1, weight: 1 })) });

test("the mix is shown in catalogue order with its shares", () => {
  const r = recipe("summer", "french-angora", "lepus-timidus");
  r.bases[0].weight = 3;
  assert.deepEqual(sharesOf(r).map(m => [m.id, m.share]), [["lepus-timidus", 1], ["french-angora", 3]]);
});

test("a sample goes in and comes out, but the last one stays", () => {
  const r = recipe("summer", "lepus-timidus");
  assert.equal(toggleSample(r, "french-angora"), true);
  assert.deepEqual(r.bases.map(b => b.id), ["lepus-timidus", "french-angora"]);
  assert.equal(toggleSample(r, "lepus-timidus"), true);
  assert.equal(toggleSample(r, "french-angora"), false);
  assert.deepEqual(r.bases.map(b => b.id), ["french-angora"]);
});

test("a coat that belonged to a sample taken out falls back to the plain coat of its season", () => {
  const blue = recipe("blue-winter", "lepus-timidus", "french-angora");
  toggleSample(blue, "lepus-timidus");
  assert.equal(blue.coat, "winter");
  const north = recipe("northern-summer", "lepus-arcticus", "french-angora");
  toggleSample(north, "lepus-arcticus");
  assert.equal(north.coat, "summer");
  const molt = recipe("early-autumn", "lepus-timidus", "lepus-americanus");
  toggleSample(molt, "lepus-timidus");
  assert.equal(molt.coat, "early-autumn");
});

test("a natural coat colour has its own name, any other the nearest plain one", () => {
  assert.equal(coatColourName("#D9B48A", () => "x"), "砂色");
  assert.equal(coatColourName("#123456", hex => "near " + hex), "near #123456");
});

import { combineLooks, takeLook } from "./atelier.js";
import { rollAvatar, varyPart } from "./avatar-random.js";
import { encodeAvatar, decodeAvatar, makeAvatar, plainMarks, readRecipe, normalRecipe } from "./avatar-data.js";
import { readFileSync } from "node:fs";

const design = () => normalRecipe({...JSON.parse(readFileSync(new URL("./examples/trio.usagi.json", import.meta.url))).recipe, schema:10, dewlapPercent:72});
test("one local roll changes only its controls", () => {
  for (const [part, changes] of [["ears",{earShape:"tapered",earWidthPercent:117}],
    ["face",{eyeSizePercent:98,muzzleLengthPercent:98,cheekWidthPercent:101}],["dewlap",{dewlapPercent:31}]]) {
    const r = design();
    varyPart(r,part,314159);
    assert.deepEqual(r,{...design(),...changes});
    readRecipe(r);
  }
});

test("copying adjustments never aliases the saved candidate or changes the mix", () => {
  const r = design(), source = {...design(), bases:[{id:"holland-lop",version:1,weight:3}],
    palette:{winter:"#336699", summer:null}, pattern:{version:1,enabled:true,seed:12}};
  for (const part of ["ears","face","dewlap","colours","pattern"]) takeLook(r,source,part);
  assert.deepEqual(r,{...source,bases:design().bases});
  r.palette.winter=null;
  assert.equal(source.palette.winter,"#336699");
  takeLook(r,source,"all");
  assert.deepEqual(r,source);
  assert.throws(()=>takeLook(r,source,"name"));
});

test("taking the coat markings preserves a candidate and the current palette", () => {
  const r = design(), saved = design();
  saved.pattern = {version:2, enabled:false, seed:null, marks:{
    width:43, height:82, shift:-25, earL:14, earR:0, frontL:0, frontR:-8, hindL:0, hindR:33
  }};
  saved.palette.winter = "#aabbcc";
  takeLook(r,saved,"pattern");
  assert.deepEqual(r,{...design(),pattern:saved.pattern});
  r.pattern.marks.hindR = 0;
  assert.equal(saved.pattern.marks.hindR,33);
});

test("version 3 and local variations survive a file and link round trip", async()=>{
  const roll=rollAvatar(314159);
  const r={...design(),bases:roll.bases,generation:roll.generation};
  varyPart(r,"face",99);
  const avatar=makeAvatar(r,{name:"きなこ",author:"",contact:""},20793);
  assert.deepEqual(await decodeAvatar(await encodeAvatar(avatar)),avatar);
});

test("a combination keeps the body but chooses shape, seasonal colours and local markings independently",()=>{
  const a=design(), b={...design(),bases:[{id:"holland-lop",version:1,weight:2}],
    earWidthPercent:135,eyeSizePercent:80,dewlapPercent:0,palette:{summer:null,winter:"#abcdef"}};
  a.pattern={version:2,enabled:true,seed:18,marks:{...plainMarks(),width:40,earL:-33}};
  b.pattern={version:3,enabled:false,seed:null,marks:{...plainMarks(3),width:50,bib:72,size3:-44,earL:20}};
  const originals=structuredClone([a,b]);
  const c=combineLooks([a,b],{ears:1,dewlap:1,winter:1,chest:1,spots:1},"summer");
  assert.deepEqual(c,{...a,schema:11,earBases:b.bases,faceBases:a.bases,coat:"summer",earWidthPercent:135,dewlapPercent:0,
    palette:{summer:a.palette.summer,winter:"#abcdef"},
    pattern:{...a.pattern,version:3,marks:{...plainMarks(3),...a.pattern.marks,bib:72,size3:-44}}});
  c.bases[0].weight=99;c.pattern.marks.width=0;c.palette.winter=null;
  assert.deepEqual([a,b],originals);
});

test("a legacy body and seed-only pattern can accept a new face and dewlap",()=>{
  const old={...design(),schema:9,pattern:{version:1,enabled:false,seed:null}};
  delete old.dewlapPercent;
  const c=combineLooks([old,{...design(),eyeSizePercent:89}],{face:1,dewlap:1},"winter");
  assert.equal(c.eyeSizePercent,89);
  assert.equal(c.dewlapPercent,72);
  assert.deepEqual(c.pattern,old.pattern);
  assert.equal(combineLooks([design(),old],{dewlap:1},"summer").dewlapPercent,0);
});

test("a saved hybrid passes its own ear and face rows through a second cross and a link", async()=>{
  const a=design(), b={...design(),bases:[{id:"holland-lop",version:1,weight:1}]};
  const hybrid=combineLooks([a,b],{ears:1},"summer");
  const second=combineLooks([b,hybrid],{face:1},"winter");
  assert.deepEqual(second.faceBases,a.bases);
  assert.deepEqual(second.earBases,b.bases);
  assert.deepEqual(combineLooks([a,hybrid],{ears:1},"summer").earBases,b.bases);
  const avatar=makeAvatar(second,{name:"みみ",author:"",contact:""},20793);
  assert.deepEqual(await decodeAvatar(await encodeAvatar(avatar)),avatar);
  assert.throws(()=>readRecipe({...second,earBases:[]}));
  assert.throws(()=>readRecipe({...second,schema:10}));
  takeLook(second,a,"all");
  assert.deepEqual(second,a);
});

test("browsing replaces only the body and retains independent edits",()=>{
  const r={...recipe("blue-winter","lepus-timidus","holland-lop"),
    palette:{summer:"#ab9054"},pattern:{enabled:true,seed:22},earBases:recipe("winter","holland-lop").bases};
  const before=structuredClone(r);
  assert.equal(chooseBody(r,"french-angora"),true);
  assert.deepEqual(r,{...before,...recipe("winter","french-angora")});
  assert.equal(chooseBody(r,"french-angora"),false);
  assert.equal(toggleSample(r,"lepus-timidus"),true);
  assert.equal(r.bases.length,2);
});

test("coat colours are for domestic rabbits and give way to a hare", async () => {
  const {wearVariety, takesVariety, chooseBody, varietyName, takeLook, combineLooks} = await import("./atelier.js");
  const lop = {...design(), bases: [{id: "holland-lop", version: 1, weight: 1}]};
  wearVariety(lop, "black-otter", 7);
  assert.equal(varietyName(normalRecipe(lop).variety), "ブラックオター・ブロークン");
  assert.deepEqual(lop.palette, {summer: null, winter: null});
  const dwarf = {...design(), bases: [{id: "netherland-dwarf", version: 1, weight: 1}]};
  takeLook(dwarf, lop, "colours");
  assert.deepEqual(normalRecipe(dwarf).variety, lop.variety);
  const plain = {...design(), bases: [{id: "netherland-dwarf", version: 1, weight: 1}]};
  assert.deepEqual(combineLooks([plain, lop], {zones: 1}, "winter").variety, lop.variety);
  assert.ok(!("variety" in combineLooks([lop, plain], {zones: 1}, "winter")));
  takeLook(dwarf, plain, "colours");
  assert.ok(!("variety" in normalRecipe(dwarf)));
  chooseBody(lop, "lepus-timidus");
  assert.ok(!takesVariety(lop) && !("variety" in normalRecipe(lop)));
});
