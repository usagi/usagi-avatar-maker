// One warm builder per store. Kill synchronous WASM on abort, and release idle heaps.
// The local head and weld cache has the same lifetime as the frame table.
// Keep the frame table only alongside its surface. Clone into a cancellable worker.
// A bounded, session-only solver checkpoint is independent of the persisted skin.
// One immutable source for ear-only edits. A Blob crosses worker boundaries
// without detaching the source on cancellation. Never accumulate hair pressure.
// Keep one compact pre-deformation surface in memory, never in user storage.
// Clone it to a cancellable worker so abort cannot detach the next edit's input.
// Share compiled code with the worker. Defer the optional snapshot write until first paint.
// One replaceable derived mesh per application path. Recipes remain authoritative.
// Physical proportions only: coat, name, author and contact never enter the key.
import {readRecipe,designWeights} from "./avatar-data.js";
import {species} from "./species.js";
import {hash,initialSkin} from "./first.js";

export function proportions(recipe){
 const r=readRecipe(recipe);
 return Uint32Array.from([...designWeights(r),r.width,Number(r.shape==="rounded"),r.face.eye,r.face.muzzle,r.face.cheek,r.dewlap]);
}
const standard=[...species.map(s=>Number(s.id==="lepus-timidus")),100,0,100,100,100,0].join();
const standardFamily=standard.split(",").slice(0,-6).join();
const slot=new URL("./.last-skin",import.meta.url).href;
const cacheName="uam-skin-v1";
export function skinStore(wasm,enabled,module=wasm){
 let idle,expiry;
 function build(wasm,row,signal,surface,ears,prior,frames,patch){
   return new Promise((resolve,reject)=>{
     clearTimeout(expiry);
     const worker=idle??new Worker(new URL("./skin-worker.js",import.meta.url),{type:"module"});
     idle=null;
     let done=false;
     const stop=keep=>{
       done=true;
       signal?.removeEventListener("abort",cancel);
       worker.onmessage=worker.onerror=worker.onmessageerror=null;
       if(!keep||idle){worker.terminate();return}
       idle=worker;
       expiry=setTimeout(()=>{if(idle===worker){idle=null;worker.terminate()}},30000);
       expiry.unref?.();
     };
     const cancel=()=>{if(!done){stop(false);resolve(undefined)}};
     if(signal?.aborted)return cancel();
     signal?.addEventListener("abort",cancel,{once:true});
     worker.onmessage=({data})=>{
       if(done)return;
       stop(!data.error&&!data.retire);
       if(data.parallel)performance.mark("parallel-skin");
       data.error?reject(Error(data.error)):resolve(data);
     };
     worker.onerror=worker.onmessageerror=e=>{
       if(!done){stop(false);reject(Error(e.message||"Skin worker transfer failed"))}
     };
     try{
       worker.postMessage({wasm,row,surface,ears,prior,frames,patch,parallel:globalThis.navigator?.hardwareConcurrency>=4});
     }catch(e){stop(false);reject(e)}
   });
 }
 const version=globalThis.crypto?.subtle?hash(wasm):null;
 let latest=0, surface, ears, weightCache;
 function rememberBody(row,bytes,contact=new Uint32Array()){
   ears=bytes.byteLength+contact.byteLength<=48*1024*1024
     ?{row:row.slice(),skin:new Blob([bytes]),contact}:undefined;
 }
 const key=async row=>await version+":"+row.join();
 async function read(row){
   if(!enabled||!version||!globalThis.caches)return;
   try{
     const cache=await caches.open(cacheName);
     const response=await cache.match(slot);
     if(!response||response.headers.get("x-shape")!==await key(row))return;
     const bytes=await response.arrayBuffer();
     const end=Number(response.headers.get("x-skin-bytes")??bytes.byteLength);
     if(bytes.byteLength>96000000||!Number.isSafeInteger(end)||end<=0||end>bytes.byteLength||
        (bytes.byteLength-end)%4!==0||await hash(bytes)!==response.headers.get("x-checksum"))return;
     // The renderer takes ownership of the skin buffer. Keep contact data independent.
     return {bytes:new Uint8Array(bytes,0,end),contact:new Uint32Array(bytes.slice(end))};
   }catch(e){console.warn("Skin cache unavailable",e)}
 }
 async function save(row,bytes){
   if(!enabled||!bytes||!version||!globalThis.caches||row.join()===standard)return;
   const id=++latest;
   const contact=ears?.row.join()===row.join()?ears.contact:null;
   try{
     const cache=await caches.open(cacheName);
     // One atomic cache entry: never combine a skin with another ear's pressure map.
     const payload=contact?.length?await new Blob([bytes,contact]).arrayBuffer():bytes;
     const headers={"x-shape":await key(row),"x-skin-bytes":String(bytes.byteLength),"x-checksum":await hash(payload)};
     if(id===latest)await cache.put(slot,new Response(payload,{headers}));
   }catch(e){console.warn("Skin not cached; recipe unaffected",e)}
 }
 async function prepare(row,stage,signal,onGenerated=save,editing=false){
   if(row.join()===standard){
     // A visitor can pick another body while the default is still downloading.
     const baked=await initialSkin(wasm,false,signal);
     if(signal?.aborted)return;
     if(baked){rememberBody(row,baked);performance.mark("skin-ready");return baked}
   }
   const hit=await read(row);
   if(hit){rememberBody(row,hit.bytes,hit.contact);performance.mark("skin-restored");return hit.bytes}
   if(signal?.aborted)return;
   stage();performance.mark("live-generation");
   const family=row.slice(0,-6).join();
   let field=surface?.family===family?surface.words:undefined;
   const source=editing && ears && ears.row.slice(0,-6).join()===family &&
     ears.row.slice(-4).join()===row.slice(-4).join()?ears:undefined;
   if(!source && editing && !field && family===standardFamily && row.at(-1)===0 && globalThis.navigator?.hardwareConcurrency>=4){
     const raw=await initialSkin(wasm,true,signal);
     if(signal?.aborted)return;
     if(raw&&raw.byteLength%4===0&&raw.byteLength<=20*1024*1024){
       field=new Uint32Array(raw.buffer);
       surface={family,words:field};
     }
   }
   const prior=weightCache?.family===family?weightCache.blob:undefined;
   const result=await build(module,row,signal,source?undefined:field,source,prior,field&&!source?surface.frames:undefined,field&&!source?surface.patch:undefined);
   if(!result||signal?.aborted)return;
   const {bytes,updated,checkpoint}=result;
   if(checkpoint?.length){
     weightCache=checkpoint.byteLength<=20*1024*1024?{family,blob:new Blob([checkpoint])}:undefined;
   }
   if(checkpoint)performance.mark(!checkpoint.length?"weight-reused":prior?"weight-checked":"weight-created");
   if(updated){
     const words=updated.length?updated:field;
     if(words?.byteLength<=20*1024*1024)surface={family,words,frames:result.frames,patch:result.patch};
     performance.mark(updated.length?"surface-created":"surface-reused");
   }
   if(bytes){
     if(result.earOnly)performance.mark("surface-ears");
     if(!result.earOnly||result.contact?.length)rememberBody(row,bytes,result.contact);
     performance.mark("generated-skin");
     void onGenerated(row,bytes);
   }
   return bytes;
 }
 return {save,prepare};
}
