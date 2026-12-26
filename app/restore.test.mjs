// Cache isolation and invalidation across catalogue, part recipes and builds.
import {test} from "node:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {proportions,skinStore} from "./restore.js";
import {species} from "./species.js";
const sample=JSON.parse(readFileSync(new URL("./examples/trio.usagi.json", import.meta.url))).recipe;
const basis=id=>[{id,version:1,weight:1}];
test("a cache miss requests a weight worker only when there are spare cores",async t=>{
 const previous=globalThis.Worker;
 const navigatorDescriptor=Object.getOwnPropertyDescriptor(globalThis,"navigator");
 t.after(()=>{
   if(previous)globalThis.Worker=previous;else delete globalThis.Worker;
   if(navigatorDescriptor)Object.defineProperty(globalThis,"navigator",navigatorDescriptor);
   else delete globalThis.navigator;
 });
 const requests=[];
 globalThis.Worker=class {
   postMessage({parallel}){requests.push(parallel);queueMicrotask(()=>this.onmessage({data:{bytes:Uint8Array.of(1)}}))}
   terminate(){}
 };
 const store=skinStore(Uint8Array.of(0),false);
 for(const hardwareConcurrency of [undefined,2,3,4,16]){
   Object.defineProperty(globalThis,"navigator",{configurable:true,value:{hardwareConcurrency}});
   await store.prepare(proportions(sample),()=>{});
 }
 assert.deepEqual(requests,[false,false,false,true,true]);
});
test("a superseded shape stops its worker and never queues a snapshot",async t=>{
 const previous=globalThis.Worker;
 let stopped=0,started=0;
 globalThis.Worker=class {
   postMessage(){started++}
   terminate(){stopped++}
 };
 t.after(()=>{if(previous)globalThis.Worker=previous;else delete globalThis.Worker});
 const store=skinStore(Uint8Array.of(0),false);
 const control=new AbortController();
 const pending=store.prepare(proportions(sample),()=>{},control.signal,assert.fail);
 await new Promise(resolve=>setImmediate(resolve));
 control.abort();
 assert.equal(await pending,undefined);
 assert.equal(started,1);
 assert.equal(stopped,1);
});
test("all bases and independent head and ear shapes have distinct keys",()=>{
 const single=species.map(s=>proportions({...sample,bases:basis(s.id)}).join());
 assert.equal(new Set(single).size,species.length);
 const r={...sample,schema:11,dewlapPercent:70,earBases:basis("holland-lop"),faceBases:basis("ochotona-princeps")};
 const key=proportions(r).join();
 for(const change of [{dewlapPercent:0},{earWidthPercent:108},{eyeSizePercent:90},{muzzleLengthPercent:98},{cheekWidthPercent:103},{earShape:"rounded"},{earBases:sample.bases},{faceBases:sample.bases}]){
  assert.notEqual(proportions({...r,...change}).join(),key);
 }
 assert.equal(proportions({...r,coat:"winter",palette:{summer:null,winter:null}}).join(),key);
});
test("one local skin; wrong generator, corrupt bytes and shared links miss",async t=>{
 const records=new Map();
 globalThis.caches={open:async()=>({put:async(k,v)=>records.set(k,v),match:async k=>records.get(k)?.clone()})};
 t.after(()=>{delete globalThis.caches});
 const a=Uint8Array.of(0),bytes=Uint8Array.of(1,2,3),row=proportions(sample);
 const store=skinStore(a,true);
 await store.save(row,bytes);
 assert.deepEqual(await store.prepare(row,assert.fail),bytes);
 const miss=async(current,r=row)=>assert.rejects(current.prepare(r,()=>{throw Error("miss")}),/miss/);
 await miss(skinStore(Uint8Array.of(1),true));
 await miss(skinStore(a,false));
 await miss(store,proportions({...sample,earWidthPercent:108}));
 const [[k,v]]=records;
 records.set(k,new Response(Uint8Array.of(9),{headers:v.headers}));
 await miss(store);
 assert.equal(records.size,1);
});
test("a single pre-ear surface follows the base rows, not the final recipe",async t=>{
 const prior=globalThis.Worker;
 t.after(()=>{if(prior)globalThis.Worker=prior;else delete globalThis.Worker});
 const incoming=[];
 globalThis.Worker=class{
   terminate(){}
   postMessage({surface}){
     incoming.push(surface?.[0]);
     const updated=surface?new Uint32Array():Uint32Array.of(incoming.length);
     queueMicrotask(()=>this.onmessage({data:{updated,bytes:Uint8Array.of(1)}}));
   }
 };
 const store=skinStore(Uint8Array.of(1),false);
 const run=r=>store.prepare(proportions(r),()=>{});
 await run(sample);
 await run({...sample,earWidthPercent:107});
 await run({...sample,eyeSizePercent:105});
 await run({...sample,bases:basis("holland-lop")});
 await run(sample);
 assert.deepEqual(incoming,[undefined,1,1,undefined,undefined]);
});
test("a restored ear edit gets matching cheek data, never after a face change",async t=>{
 const prior=globalThis.Worker,oldCache=globalThis.caches;
 t.after(()=>{
   if(prior)globalThis.Worker=prior;else delete globalThis.Worker;
   if(oldCache)globalThis.caches=oldCache;else delete globalThis.caches;
 });
 let entry;
 globalThis.caches={open:async()=>({put:async(k,v)=>{entry=v},match:async()=>entry?.clone()})};
 const inputs=[];
 globalThis.Worker=class{
   terminate(){}
   postMessage({ears}){
     inputs.push(ears);
     queueMicrotask(()=>this.onmessage({data:{bytes:Uint8Array.of(1,2,3),contact:Uint32Array.of(9,10)}}));
   }
 };
 const store=()=>skinStore(Uint8Array.of(1),true);
 const first=store(),r={...sample,schema:10,dewlapPercent:0,bases:basis("holland-lop")};
 const row=proportions(r);
 const bytes=await first.prepare(row,()=>{},null,()=>{});
 await first.save(row,bytes);
 const next=store();
 assert.deepEqual(await next.prepare(row,assert.fail),bytes);
 for(const changed of [{earWidthPercent:121},{eyeSizePercent:111},{dewlapPercent:50}]){
   await next.prepare(proportions({...r,...changed}),()=>{},null,()=>{},true);
 }
 assert.deepEqual(inputs.map(x=>x?.contact[1]),[undefined,10,undefined,undefined]);
 assert.deepEqual(new Uint8Array(await inputs[1].skin.arrayBuffer()),bytes);
 const corrupt=new Uint8Array(await entry.clone().arrayBuffer());
 corrupt[corrupt.length-1]^=1;
 entry=new Response(corrupt,{headers:entry.headers});
 await assert.rejects(store().prepare(row,()=>{throw Error("miss")}),/miss/);
});

test("the warm builder survives completed edits but cannot reply after cancellation",async t=>{
 const previous=globalThis.Worker, pool=[];
 globalThis.Worker=class{
   constructor(){pool.push(this)}
   postMessage(){this.reply=this.onmessage}
   terminate(){this.dead=true}
 };
 t.after(()=>{if(previous)globalThis.Worker=previous;else delete globalThis.Worker});
 const store=skinStore(Uint8Array.of(0),false);
 const run=signal=>store.prepare(proportions(sample),()=>{},signal,()=>{});
 const tick=()=>new Promise(resolve=>setImmediate(resolve));
 const reply=(i,v,retire=false)=>pool[i].reply({data:{bytes:Uint8Array.of(v),retire}});
 const first=run();
 await tick();reply(0,1);assert.equal((await first)[0],1);
 const ctrl=new AbortController(),old=run(ctrl.signal);
 await tick();assert.equal(pool.length,1);ctrl.abort();
 assert.equal(await old,undefined);assert.ok(pool[0].dead);
 const next=run();
 await tick();reply(0,2);reply(1,3,true);
 assert.equal((await next)[0],3);assert.ok(pool[1].dead);
});

test("the idle builder expires without terminating its next edit",async t=>{
 const previous=globalThis.Worker,timers=[];
 t.after(()=>{if(previous)globalThis.Worker=previous;else delete globalThis.Worker});
 t.mock.method(globalThis,"setTimeout",(fn,delay)=>{timers.push({fn,delay});return timers.length});
 t.mock.method(globalThis,"clearTimeout",()=>{});
 const pool=[];
 globalThis.Worker=class{
   constructor(){pool.push(this)}
   postMessage(){queueMicrotask(()=>this.onmessage({data:{bytes:Uint8Array.of(1)}}))}
   terminate(){this.dead=true}
 };
 const store=skinStore(Uint8Array.of(0),false);
 const edit=()=>store.prepare(proportions(sample),()=>{},null,()=>{});
 await edit();
 const pending=edit();
 await pending;
 assert.equal(pool.length,1);
 assert.equal(timers.at(-1).delay,30000);
 timers.at(-1).fn();
 assert.ok(pool[0].dead);
 await edit();
 assert.equal(pool.length,2);
 timers.at(-1).fn();
});
