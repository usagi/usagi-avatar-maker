// Every observation should lead to a valid, independent editor specimen.
import test from "node:test";
import assert from "node:assert/strict";
import {species} from "./species.js";
import {bases, designBases, designWeights, readRecipe, normalRecipe, plainMarks, encodeAvatar, decodeAvatar, makeAvatar} from "./avatar-data.js";
import {entries,specimen} from "./field-guide.js";
import {guideDesign, chooseBody, combineLooks} from "./atelier.js";

test("the guide covers the catalogue and only offers supported seasonal views",()=>{
  assert.deepEqual(Object.keys(entries),species.map(s=>s.id));
  for(const s of species){
    const e=entries[s.id];
    assert.ok(e.find && e.title && e.life && e.focus);
    assert.ok(["ear","face","coat"].includes(e.part));
    assert.ok(["face","side","front"].includes(e.angle));
    assert.equal(new URL(e.url??s.url).protocol,"https:");
    if(e.alternate)assert.ok(s.coats.includes(e.alternate));
    for(const coat of ["summer","winter",e.alternate].filter(Boolean)){
      const r=normalRecipe(specimen(s.id,coat));
      assert.equal(r.coat,coat);
      assert.deepEqual(r.bases,[{id:s.id,weight:1,version:s.version}]);
    }
  }
});

test("taking a body preserves the user's independent parts and coat edits",()=>{
  const r=specimen("lepus-timidus","early-spring");
  r.palette.winter="#aabbcc";
  r.earBases=specimen("holland-lop","winter").bases;
  r.faceBases=specimen("netherland-dwarf","winter").bases;
  const before=structuredClone(r);
  assert.ok(chooseBody(r,"french-angora"));
  assert.deepEqual(r,{...before,bases:specimen("french-angora","winter").bases,coat:"winter"});
  assert.equal(chooseBody(r,"french-angora"),false);
});

test("every donor can contribute a single trait without changing the mix or its markings",()=>{
  const base=specimen("lepus-timidus","early-spring");
  base.bases[0].weight=3;
  base.bases.push(...specimen("french-angora","winter").bases);
  base.palette={summer:"#d8cafe",winter:"#cc8844"};
  base.pattern={version:3,enabled:true,seed:1234,marks:{...plainMarks(3),bib:64}};
  base.dewlapPercent=53;
  base.earWidthPercent=115;
  base.eyeSizePercent=92;
  const original=structuredClone(base);
  for(const {id} of species){
    const ears=guideDesign(base,{ears:id});
    assert.deepEqual(ears.earBases,specimen(id,"winter").bases);
    assert.deepEqual(ears.faceBases,base.bases);
    assert.equal(ears.eyeSizePercent,92);
    const face=guideDesign(base,{face:id});
    assert.deepEqual(face.earBases,base.bases);
    assert.deepEqual(face.faceBases,ears.earBases);
    assert.equal(face.earWidthPercent,115);
    for(const key of ["summer","winter"]){
      const r=guideDesign(base,{[key]:id});
      assert.match(r.palette[key],/^#[a-f0-9]{6}$/);
      assert.deepEqual(r,{...normalRecipe(base),palette:{...base.palette,[key]:r.palette[key]}});
    }
    for(const r of [ears,face]){
      for(const k of ["pattern","coat","palette","bases","dewlapPercent"])assert.deepEqual(r[k],base[k]);
    }
  }
  assert.deepEqual(base,original);
});

test("independent fitting survives a shared design and candidate recombination",async()=>{
  const base=specimen("lepus-timidus","winter");
  const a=guideDesign(base,{ears:"holland-lop",summer:"pentalagus-furnessi"});
  const b=guideDesign(a,{face:"netherland-dwarf",winter:"ochotona-princeps"});
  const saved=await decodeAvatar(await encodeAvatar(makeAvatar(b)));
  assert.deepEqual(saved.recipe,b);
  assert.deepEqual(b.palette,{summer:"#33261c",winter:"#6b696d"});
  assert.deepEqual(combineLooks([base,b],{ears:1,summer:1},"winter"),a);
});

test("fleece, pigment zones, ear and face are separate through sharing, mixing and undo",async()=>{
  const base=specimen("lepus-timidus","early-spring");
  base.bases.push(...specimen("holland-lop","winter").bases);
  base.palette={summer:"#774433",winter:"#ffeedd"};
  base.pattern={version:3,enabled:true,seed:42,marks:{...plainMarks(3),bib:63,frontR:53,eyeL:18,size2:-63}};
  const before=structuredClone(base);
  const fit=guideDesign(base,{ears:"holland-lop",face:"netherland-dwarf",fur:"french-angora",zones:"lepus-americanus"});
  assert.equal(fit.schema,12);
  assert.deepEqual(fit.palette,{summer:null,winter:null});
  assert.deepEqual(fit.pattern,base.pattern);
  assert.deepEqual((await decodeAvatar(await encodeAvatar(makeAvatar(fit)))).recipe,fit);
  const weights=designWeights(readRecipe(fit));
  assert.equal(weights.length,5*bases.length);
  for(const key of ["bases","earBases","faceBases","furBases","zoneBases"])
    assert.deepEqual(designBases(weights)[key],fit[key]);
  const c=combineLooks([fit,base],{zones:1,body:0},"winter");
  assert.deepEqual(c.zoneBases,normalRecipe(base).bases);
  assert.deepEqual(c.furBases,fit.furBases);
  assert.deepEqual(c.pattern,base.pattern);
  chooseBody(c,"ochotona-princeps");
  assert.deepEqual(c.furBases,fit.furBases);
  assert.deepEqual(c.zoneBases,fit.bases);
  assert.deepEqual(base,before);
});

test("single fur and zone donors retain implicit rows and reject malformed files",()=>{
  for(const {id} of species){
    const base=specimen("lepus-timidus","summer");
    base.palette.summer="#ff4422";
    const fur=guideDesign(base,{fur:id});
    assert.deepEqual(fur.palette,base.palette);
    assert.equal(fur.furBases[0].id,id);
    assert.equal(fur.zoneBases,undefined);
    assert.equal(fur.earBases,undefined);
    const zones=guideDesign(base,{zones:id,winter:"pentalagus-furnessi"});
    assert.equal(zones.zoneBases[0].id,id);
    assert.equal(zones.furBases,undefined);
    assert.deepEqual(zones.palette,{summer:null,winter:"#33261c"});
    assert.throws(()=>normalRecipe({...zones,schema:10}));
    assert.throws(()=>normalRecipe({...fur,furBases:[]}));
    assert.throws(()=>normalRecipe({...base,schema:12}));
  }
});
