// Keep edits indexed until the renderer knows which GPU ranges need writes.
// Only completed edit skins cross into this worker. The live GPU view and
// its one previous geometry survive cancellation of the CPU builder.
// One owner for the transferred canvas. Use the same wgpu view, full coat and
// shader as the in-page renderer. Capture in the draw task before presentation.
import init,{prepare_offscreen,study_shader,open,unpack_skin,unpack_edit} from "./pkg/usagi_study.js";
import {warm} from "./warm.js";
import {filmMaker} from "./film.js";
let film;
let canvas,device,pipelines,view,queue;
function draw({args,mouth,ears}){
 const [w,h]=args;
 if(canvas.width!==w)canvas.width=w;
 if(canvas.height!==h)canvas.height=h;
 view.set_mouth(...mouth);
 view.set_ear_posture(...ears);
 return view.draw(...args);
}
async function run({op,args}){
 switch(op){
 case "probe":
   if(!self.navigator.gpu || typeof OffscreenCanvas==="undefined")return false;
   await init({module_or_path:args[0]});
   return true;
 case "prepare":{
   canvas=args[0];
   device=await prepare_offscreen(canvas);
   const config=canvas.getContext("webgpu").getConfiguration?.();
   queue=config?.device.queue;
   // A driver reset or a reclaimed GPU leaves the last frame on screen. Tell the page.
   config?.device.lost.then(info=>postMessage({lost:info.message||info.reason}));
   if(config?.device.createRenderPipelineAsync)
     pipelines=await warm(config.device,config.format,study_shader()).catch(e=>console.warn("GPU warmup",e));
   return;
 }
 case "open":{
   const [bytes,row]=args;
   view=open(device,0,unpack_skin(bytes),row);
   device=null;
   await view.validation();
   pipelines=null;
   return bytes;
 }
 case "frame":{
   const settling=draw(args[0]);
   const matrix=args[1]?view.view_projection():null;
   const spots=args[2]?view.spot_rings():null;
   if(queue)await queue.onSubmittedWorkDone();
   // wgpu publishes its completion flag on a separate promise turn. A
   // paused first frame must complete even without another draw request.
   while(!view.first_frame_done())await new Promise(resolve=>setTimeout(resolve,4));
   return {settling,matrix,spots,ready:true};
 }
 case "photo":
   draw(args[0]);
   return canvas.convertToBlob();
 // One frame of a film: drawn like any other, then handed to the encoder in the same turn.
 case "film":
   draw(args[0]);
   film??=filmMaker();
   await film.add(canvas);
   return;
 case "filmEnd":{
   const made=film;
   film=null;
   if(!args[0]){made?.stop();return null}
   return made.finish();
 }
 case "thumbnail":{
   draw(args[0]);
   const target=new OffscreenCanvas(380,236);
   const scale=Math.max(380/canvas.width,236/canvas.height);
   const w=canvas.width*scale,h=canvas.height*scale;
   target.getContext("2d").drawImage(canvas,(380-w)/2,(236-h)/2,w,h);
   return target.transferToImageBitmap();
 }
 case "vrmThumbnail":{
   draw(args[0]);
   const side=Math.min(canvas.width,canvas.height);
   const sx=Math.max(0,(canvas.width-side)/2),sy=Math.max(0,(canvas.height-side)/2);
   const target=new OffscreenCanvas(512,512);
   target.getContext("2d").drawImage(canvas,sx,sy,side,side,0,0,512,512);
   return target.convertToBlob({type:"image/png"});
 }
 case "touch_coat":return view.touch_coat(...args);
 case "needs_skin":return view.needs_skin(args[0]);
 case "install_skin":{
   const [row,bytes,capture]=args;
   if(!view.install_skin(row,unpack_edit(bytes)))throw Error("Invalid prepared design");
   return capture?bytes:null;
 }
 case "design_view":
   if(!view.design_view(...args))throw Error("Invalid design");
   return view.take_snapshot();
 default:
   if(view[op](...args)===false)throw Error("Invalid "+op);
 }
}
// All mutating commands execute synchronously up to their first await.
// The client waits for setup, but need not wait for PNG encoding or GPU completion.
self.onmessage=async({data})=>{
 const {id}=data;
 try{
   const result=data.op==="export_state"?view.export_state():await run(data);
   const transfer=result instanceof ImageBitmap?[result]:ArrayBuffer.isView(result)?[result.buffer]:[];
   postMessage({id,result},transfer);
 }catch(e){postMessage({id,error:String(e)})}
};
