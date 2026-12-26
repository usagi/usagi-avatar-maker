// A full-page capture can temporarily give the document a 1×1 viewport.
// CSS minimum sizes still produce a plausible but unrelated portrait surface.
// Keep the last usable CSS extent, independent of DPR and photo resolution.
export function stageExtent(){
 const size={width:0,height:0};
 return (canvas,viewport)=>{
   if(viewport.innerWidth>1 && viewport.innerHeight>1){
     const width=canvas.clientWidth,height=canvas.clientHeight;
     if(!width||!height)return null;
     size.width=width;
     size.height=height;
   }
   return size.width?size:null;
 };
}

// Pending skin work delays automatic greetings until the new body is visible.
// During precision builds the last committed mesh stays interactive with a GPU shape preview.
// Abort obsolete CPU skin workers, never the owner of the GPU canvas.
// Keep one replaceable pose and one replaceable full design behind work in
// flight. The editor owns undo history. Captures, exports and partial geometry
// operations first submit the design they depend on, in worker message order.
// While the rabbit is being turned, a GPU that takes too long over the standard coat draws a lighter one.
// Photos, films and exports always get the full coat.
// `lost` hears once when the GPU device is gone. Nothing is drawn after that.
// The standard coat, the same coat with fewer pile layers (TURNING in lib.rs), and the frame time in ms that calls for it.
const STANDARD=18,TURNING=31,SLOW=80;
export async function startRenderer(canvas,module,{fail,save,camera,spots=()=>null,prepareSkin,lost=fail}){
 if(!canvas.transferControlToOffscreen || !globalThis.Worker)return null;
 const worker=new Worker(new URL("./render-worker.js",import.meta.url),{type:"module"});
 let serial=0,dead=false;
 const pending=new Map();
 function call(op,args=[],transfer=[]){
   return new Promise((resolve,reject)=>{
     if(dead)throw Error("描画が停止しました");
     const id=++serial;
     worker.postMessage({id,op,args},transfer);
     pending.set(id,{resolve,reject});
   });
 }
 worker.onmessage=({data:{id,result,error,lost:reason}})=>{
   if(reason!==undefined){
     const gone=Error("GPU device lost: "+reason);
     lost(gone);
     stop(gone);
     return;
   }
   const task=pending.get(id);
   pending.delete(id);
   if(error)task.reject(Error(error));else task.resolve(result);
 };
 const stop=error=>{
   if(dead)return;
   dead=true;
   worker.terminate();
   for(const task of pending.values())task.reject(error);
   pending.clear();
 };
 worker.onerror=e=>{const error=Error(e.message||"描画を開始できません");stop(error);fail(error)};
 try{
   if(!await call("probe",[module])){stop();return null}
   const target=canvas.transferControlToOffscreen();
   await call("prepare",[target],[target]);
 }catch(error){stop(error);throw error}
 let mouth,ears,last,next,busy=false,settling=false,ready=false,issue;
 let turning=false;
 const pace=[];
 // The fastest of three frames, so that compiling a shader or a busy moment does not count.
 const slow=()=>pace.length===3&&Math.min(...pace)>SLOW;
 // Keep only the latest absolute slider vector while the GPU is busy.
 const controls=([,width,rounded,shape])=>[...shape,width,rounded];
 let preview=null,shown=null,cover=null;
 function discardCover(){
   cover?.remove();
   cover=null;
 }
 function holdPreview(){
   discardCover();
   if(matchMedia("(prefers-reduced-motion: reduce)").matches || !canvas.clientWidth)return;
   const image=document.createElement("canvas");
   image.width=canvas.width;
   image.height=canvas.height;
   Object.assign(image.style,{position:"absolute",pointerEvents:"none",left:canvas.offsetLeft+"px",
     top:canvas.offsetTop+"px",width:canvas.clientWidth+"px",height:canvas.clientHeight+"px",
     borderRadius:getComputedStyle(canvas).borderRadius});
   image.setAttribute("aria-hidden","true");
   const ctx=image.getContext("2d");
   if(!ctx)return;
   try{ctx.drawImage(canvas,0,0)}catch(error){console.warn("Preview unavailable",error);return}
   canvas.after(image);
   cover=image;
 }
 function send(frame){
   if(shown!==preview){
     call("preview_shape",preview??[0,0,0,0,0,false]).catch(fail);
     shown=preview;
   }
   const transition=cover;

   busy=true;
   const full=frame.args[7]===STANDARD,light=full&&turning&&slow(),began=performance.now();
   if(light)frame={...frame,args:frame.args.with(7,TURNING)};
   call("frame",[frame,!!camera(),!!spots()]).then(result=>{
     busy=false;
     if(full&&!light&&pace.push(performance.now()-began)>3)pace.shift();
     if(transition&&cover===transition){
       cover=null;
       const fade=transition.animate([{opacity:1},{opacity:0}],{duration:115,easing:"ease-out"});
       fade.onfinish=fade.oncancel=()=>transition.remove();
     }
     ready=result.ready;
     settling=result.settling;
     if(result.matrix)camera()?.(result.matrix,frame.args[0],frame.args[1]);
     spots()?.update(result.spots);
     pump();
   }).catch(error=>{discardCover();issue=error;fail(error)});
 }
 let rebuilding=0, timer, queued, job;
 const appearance=new Map();
 function stopJob(){
   job?.abort();
   job=null;
 }
 function finish(){
   if(rebuilding||queued)return;
   clearTimeout(timer);
   timer=null;
   canvas.removeAttribute("data-rebuilding");
 }
 async function prepare(){
   const controller=job=new AbortController();
   const [weights,width,rounded,shape]=queued;
   const row=Uint32Array.from([...weights,width,Number(rounded),...shape]);
   try{
     const need=await call("needs_skin",[row]);
     if(controller.signal.aborted)return;
     const bytes=need?await prepareSkin(row,controller.signal):null;
     if(controller.signal.aborted)return;
     job=null;
     submit(bytes,row);
   }catch(error){
     if(controller.signal.aborted)return;
     job=null;
     queued=next=null;
     appearance.clear();
     preview=null;discardCover();
     finish();
     fail(error);
   }
 }
 function submit(skin,row){
   if(!queued)return;
   // Explicit captures cannot be superseded. If preparation is unfinished,
   // use the synchronous full builder ahead of that capture in worker order.
   stopJob();
   const args=queued;
   queued=null;
   if(preview&&controls(args).every((v,i)=>v===preview[i])){
     if(skin&&shown)holdPreview();
     preview=null;
   }else discardCover();
   shown=null;
   if(cover&&!next&&last){
     next={...last,args:last.args.slice()};
     next.args[6]=0;
   }
   rebuilding++;
   const done=skin?call("install_skin",[row,skin,args[4]],[skin.buffer]):call("design_view",args);
   done.then(bytes=>{
     if(bytes&&args[4]){
       const [weights,width,rounded,shape]=args;
       save(Uint32Array.from([...weights,width,Number(rounded),...shape]),bytes);
     }
   }).catch(error=>{discardCover();fail(error)}).finally(()=>{
     if(--rebuilding===0){
       pump();
       finish();
     }
   });
   for(const [op,values] of appearance)call(op,values).catch(fail);
   appearance.clear();
 }
 function pump(){
   if(rebuilding||dead)return;
   if(queued&&prepareSkin){
     if(!job)void prepare();
     if(preview&&!busy&&next){const latest=next;next=null;send(latest)}
     return;
   }
   submit();
   if(!rebuilding&&!busy&&next){const latest=next;next=null;send(latest)}
 }
 const view={
   async open(bytes,row){
     return call("open",[bytes,row],[bytes.buffer]);
   },
   preview_shape(...values){
     discardCover();
     preview=values[0]?values:queued?controls(queued):null;
   },
   set_mouth(...args){mouth=args},
   set_ear_posture(...args){ears=args},
   turning(on){turning=on},
   draw(...args){
     if(dead)return false;
     // Pose times are absolute, but the dewlap integrates elapsed seconds.
     // Carry the skipped interval forward when replacing a queued frame.
     if(next)args[6]+=next.args[6];
     last={args,mouth,ears};
     if(busy||rebuilding||queued&&!preview)next=last;else send(last);
     return settling;
   },
   capture(op){
     submit();
     // If already submitted, drawing the same pose for capture must not
     // advance the simulation a second time.
     const frame=next??{...last,args:last.args.slice()};
     if(!next)frame.args[6]=0;
     next=null;
     return call(op,[frame]);
   },
   film(done){return call("filmEnd",[done])},
   export_state(){submit();return call("export_state")},
   // The coat under a point of the last picture, once the frames before it are drawn.
   touch_coat(x,y){return call("touch_coat",[x,y])},
   changingBody(){return !!(queued||rebuilding||cover)},
   first_frame_done(){if(issue)throw issue;return ready},
   design_view(weights,width,rounded,shape,capture){
     if(preview&&![...shape,width,rounded].every((v,i)=>v===preview[i]))preview=null;
     next=null;
     if(queued&&queued[1]===width&&queued[2]===rounded&&queued[0].join()===weights.join()&&queued[3].join()===shape.join()){
       queued[4]=capture;
       return true;
     }
     stopJob();
     queued=[weights.slice(),width,rounded,shape.slice(),capture];
     timer??=setTimeout(()=>canvas.setAttribute("data-rebuilding",""),180);
     pump();
     return true;
   }
 };
 for(const op of ["set_normal_view","set_coat_choice","set_background","set_daylight","set_crouch",
   "set_ear_shape","set_shape","set_design","set_palette","set_variety","set_markings","set_pattern","set_comparing"]){
   view[op]=(...args)=>{
     next=null;
     if(queued&&["set_coat_choice","set_palette","set_variety","set_markings","set_pattern"].includes(op)){
       appearance.set(op,args);
     }else{
       submit();
       call(op,args).catch(fail);
     }
     return true;
   };
 }
 return view;
}
