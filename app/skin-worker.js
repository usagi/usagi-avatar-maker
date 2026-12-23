// Keep a single solver with this generation worker until cancellation or idle expiry.
// Reuse checked skull samples and weld order with the same immutable surface.
// Transfer a single pre-contact frame table back with the finished mesh.
// Keep one exact weight checkpoint for local face edits. Transfer it directly
// to the solver and never block the UI while comparing the welded surfaces.
// Ear edits use a full-precision seated source. The Rust side rechecks
// the entire non-ear design and can decline if cheek data is unavailable.
// Reuse the seated surface only after the WASM builder verifies its pose key.
// One dedicated child solves the welded body while this worker grooms
// the full mesh. Neither buffers nor mutable WASM memory are shared.
// Cancelling the parent also closes its dedicated child. If the child cannot
// load or crashes, this worker bakes the same body alone and stops using children.
import init,{EarContact,edit_ears,bake_design,SkinJob,WeightCache} from "./pkg/usagi_study.js";

let child,childFailed=false;
async function parallelSkin(wasm,row,surface,prior,frames,previousPatch){
 if(childFailed)return null;
 try{
   child??=new Worker(import.meta.url,{type:"module",name:"body-weights"});
 }catch(error){
   console.warn("Weight worker unavailable, using local solver",error);
   return null;
 }
 try{
   const job=SkinJob.resume(row,surface,frames??new Uint32Array(),previousPatch??new Uint32Array());
   const patch=job.take_patch();
   const updated=job.take_surface();
   const graph=job.graph();
   const result=new Promise((resolve,reject)=>{
     const lost=reason=>{childFailed=true;console.warn("Weight worker lost, using local solver",reason);resolve(null)};
     child.onmessage=({data})=>data.error?reject(Error(data.error)):resolve(data);
     child.onerror=e=>{e.preventDefault();lost(e.message||"load failed")};
     child.onmessageerror=()=>lost("transfer failed");
     child.postMessage({wasm,row,graph,prior},[graph.buffer]);
   });
   frames=job.groom_resumed();
   const solved=await result;
   if(!solved){job.free();return null}
   const {weights,checkpoint}=solved;
   const contact=new EarContact();
   const bytes=job.finish_edit(weights,contact);
   return {bytes,updated,checkpoint,frames,patch,contact:contact.take()};
 }finally{
   child.onmessage=child.onerror=child.onmessageerror=null;
   if(childFailed){child.terminate();child=null}
 }
}
self.onmessage=async({data:{wasm,row,graph,parallel,ears,prior,frames:previous,patch:previousPatch,surface=new Uint32Array()}})=>{
 try{
   const api=await init({module_or_path:wasm});
   const retire=()=>api.memory.buffer.byteLength>640*1024*1024;
   if(graph){
     const solver=new WeightCache();
     const weights=solver.solve(row,graph,prior?new Uint32Array(await prior.arrayBuffer()):new Uint32Array());
     const checkpoint=solver.take();
     if(!weights)throw Error("Invalid weight graph");
     postMessage({weights,checkpoint},[weights.buffer,checkpoint.buffer]);
     return;
   }
   if(ears){
     const next=new EarContact();
     const bytes=edit_ears(row,ears.row,new Uint8Array(await ears.skin.arrayBuffer()),ears.contact,next);
     const contact=next.take();
     if(bytes){
       postMessage({bytes,contact,earOnly:true,retire:retire()},[bytes.buffer,contact.buffer]);
       return;
     }
   }
   const solved=parallel?await parallelSkin(wasm,row,surface,prior,previous,previousPatch):null;
   const bytes=solved?.bytes??bake_design(row);
   if(!bytes)throw Error("体格の組み合わせを読み取れません");
   const {updated,contact,checkpoint,frames,patch}=solved??{};
   const transfer=[bytes,updated,contact,checkpoint,frames,patch].filter(v=>v?.length).map(v=>v.buffer);
   postMessage({bytes,updated,contact,checkpoint,frames,patch,retire:retire(),parallel:!!solved},transfer);
 }catch(e){postMessage({error:String(e)})}
};
