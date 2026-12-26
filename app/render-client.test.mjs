// Test the scheduling contract with controlled completion order, without a GPU.
import {test} from "node:test";
import assert from "node:assert/strict";
import {startRenderer,stageExtent} from "./render-client.js";

test("capture layout does not replace the last real stage or block a genuine resize",()=>{
 const size=stageExtent();
 const transient={innerWidth:1,innerHeight:1};
 const minimum={clientWidth:166,clientHeight:240};
 const desktop={innerWidth:1360,innerHeight:900};
 assert.equal(size(minimum,transient),null);
 assert.deepEqual(size({clientWidth:848,clientHeight:632},desktop),{width:848,height:632});
 assert.deepEqual(size(minimum,transient),{width:848,height:632});
 assert.equal(size({clientWidth:0,clientHeight:0},desktop),null);
 assert.deepEqual(size({clientWidth:374,clientHeight:270},{innerWidth:390,innerHeight:844}),{width:374,height:270});
 assert.deepEqual(size(minimum,{innerWidth:390,innerHeight:0}),{width:374,height:270});
 // A small but real window can legitimately have the same CSS minimum.
 assert.deepEqual(size(minimum,{innerWidth:182,innerHeight:410}),{width:166,height:240});
});

test("inline fallback leaves the canvas alone",async()=>{
 assert.equal(await startRenderer({},null,{}),null);
});

test("slow GPU keeps only the latest pose, preserves elapsed time and freezes the captured pose",async t=>{
 const prior=globalThis.Worker;
 t.after(()=>{if(prior)globalThis.Worker=prior;else delete globalThis.Worker});
 const sent=[];
 globalThis.Worker=class {
   postMessage({id,op,args}){
     const reply=result=>this.onmessage({data:{id,result}});
     if(op==="probe"||op==="prepare")queueMicrotask(()=>reply(true));
     else sent.push({op,args,reply});
   }
 };
 const view=await startRenderer({transferControlToOffscreen:()=>({})},null,{fail:assert.fail,camera:()=>null});
 const draw=(angle,dt)=>view.draw(600,400,angle,0,4,0,dt);
 draw(1,0);
 draw(2,0.01);
 draw(3,0.02);
 assert.equal(sent.length,1);
 sent.shift().reply({ready:true,settling:false});
 await new Promise(resolve=>setImmediate(resolve));
 assert.equal(view.first_frame_done(),true);
 assert.equal(sent.length,1);
 assert.equal(sent[0].args[0].args[2],3);
 assert.equal(sent[0].args[0].args[6],0.03);
 draw(4,0.01);
 const capture=view.capture("thumbnail");
 draw(5,0.02);
 assert.equal(sent[1].op,"thumbnail");
 assert.equal(sent[1].args[0].args[2],4);
 sent[1].reply("saved");
 assert.equal(await capture,"saved");
 sent[0].reply({ready:true,settling:false});
 await new Promise(resolve=>setImmediate(resolve));
 assert.equal(sent[2].args[0].args[2],5);
 assert.equal(sent[2].args[0].args[6],0.02);
});

test("a lost GPU device is reported once and stops drawing",async t=>{
 const prior=globalThis.Worker;
 t.after(()=>{if(prior)globalThis.Worker=prior;else delete globalThis.Worker});
 const heard=[],failed=[],sent=[];let worker;
 globalThis.Worker=class {
   constructor(){worker=this}
   postMessage({id,op}){
     if(op==="probe"||op==="prepare")queueMicrotask(()=>this.onmessage({data:{id,result:true}}));
     else sent.push(op);
   }
   terminate(){this.ended=true}
 };
 const view=await startRenderer({transferControlToOffscreen:()=>({})},null,{fail:e=>failed.push(e),lost:e=>heard.push(e.message),camera:()=>null});
 view.draw(600,400,0,0,4,0,0);
 worker.onmessage({data:{lost:"reset"}});
 await new Promise(resolve=>setImmediate(resolve));
 assert.deepEqual(heard,["GPU device lost: reset"]);
 assert.equal(failed.length,1);
 assert.equal(worker.ended,true);
 assert.equal(view.draw(600,400,1,0,4,0,0),false);
 assert.deepEqual(sent,["frame"]);
 await assert.rejects(view.export_state());
});

test("rapid sculpting keeps the last complete shape, pigments, pose and matching cache key",async t=>{
 const prior=globalThis.Worker;
 t.after(()=>{if(prior)globalThis.Worker=prior;else delete globalThis.Worker});
 const sent=[],saved=[];
 globalThis.Worker=class {
   postMessage({id,op,args}){
     const reply=result=>this.onmessage({data:{id,result}});
     if(op==="probe"||op==="prepare")queueMicrotask(()=>reply(true));
     else sent.push({op,args,reply});
   }
 };
 const canvas={transferControlToOffscreen:()=>({}),setAttribute(){},removeAttribute(){}};
 const view=await startRenderer(canvas,null,{fail:assert.fail,camera:()=>null,save:(row,bytes)=>saved.push([[...row],bytes])});
 const tick=()=>new Promise(resolve=>setImmediate(resolve));
 function edit(n){
   view.design_view(Uint32Array.of(4,1),n,true,Uint32Array.of(n,97,99,10),true);
   view.set_palette(n,1);
   view.set_markings(Float32Array.of(n));
   view.draw(500,400,n,0,4,0,0);
 }
 for(let i=100;i<=120;i++)edit(i);
 const ops=()=>sent.map(m=>m.op);
 assert.deepEqual(ops(),["design_view","set_palette","set_markings"]);
 sent[0].reply("first");
 await tick();
 assert.equal(sent[3].args[1],120);
 assert.equal(sent[4].args[0],120);
 assert.equal(sent[5].args[0][0],120);
 sent[3].reply("last");
 await tick();
 assert.deepEqual(saved,[[[4,1,100,1,100,97,99,10],"first"],[[4,1,120,1,120,97,99,10],"last"]]);
 assert.equal(sent[6].op,"frame");
 assert.equal(sent[6].args[0].args[2],120);
 sent[6].reply({ready:true});
 await tick();
 sent.length=0;
 edit(101);edit(102);
 const photo=view.capture("photo");
 edit(103);edit(104);
 const model=view.export_state();
 edit(105);edit(106);
 assert.deepEqual(ops().filter(x=>!x.startsWith("set_")),["design_view","design_view","photo","design_view","export_state"]);
 assert.equal(sent[6].args[0].args[2],102);
 sent[6].reply("png");sent[10].reply("model");
 assert.deepEqual(await Promise.all([photo,model]),["png","model"]);
 for(const i of [0,3,7])sent[i].reply(null);
 await tick();
 assert.deepEqual(sent.filter(m=>m.op==="design_view").map(m=>m.args[1]),[101,102,104,106]);
 sent[11].reply(null);await tick();
});

test("a late CPU result cannot replace a resident undo or a captured design",async t=>{
 const prior=globalThis.Worker;
 t.after(()=>{if(prior)globalThis.Worker=prior;else delete globalThis.Worker});
 const tasks=[],sent=[],saved=[];
 globalThis.Worker=class {
   postMessage({id,op,args}){
     sent.push(op);
     const result=op==="needs_skin"?args[0].at(-6)!==100:op==="install_skin"?args[1]:op==="photo"?"shot":op==="probe"?true:null;
     queueMicrotask(()=>this.onmessage({data:{id,result}}));
   }
 };
 const tick=()=>new Promise(resolve=>setImmediate(resolve));
 const view=await startRenderer({transferControlToOffscreen:()=>({}),setAttribute(){},removeAttribute(){}},null,{
   camera:()=>null,fail:assert.fail,save:row=>saved.push(row.at(-6)),
   prepareSkin:(row,signal)=>new Promise(resolve=>tasks.push({resolve,signal}))
 });
 const change=async width=>{
   view.design_view(Uint32Array.of(1),width,false,Uint32Array.of(100,100,100,0),true);
   await tick();
 };
 await change(102);
 await change(102);
 assert.equal(tasks.length,1);
 await change(103);
 assert.ok(tasks[0].signal.aborted);
 await change(100);
 assert.ok(tasks[1].signal.aborted);
 tasks[0].resolve(new Uint8Array(10));
 tasks[1].resolve(new Uint8Array(10));
 await tick();
 assert.equal(sent.includes("install_skin"),false);
 await change(104);
 tasks[2].resolve(new Uint8Array(10));
 await tick();
 assert.deepEqual(saved,[104]);
 await change(105);
 view.draw(600,400,0,0,4,0,0);
 assert.equal(await view.capture("photo"),"shot");
 assert.ok(tasks[3].signal.aborted);
 assert.deepEqual(sent.slice(-2),["design_view","photo"]);
});

test("a slow GPU draws the light coat only while turning, and photos stay full",async t=>{
 const prior=globalThis.Worker,now=performance.now;
 let clock=0,cost=200;
 performance.now=()=>clock;
 t.after(()=>{performance.now=now;if(prior)globalThis.Worker=prior;else delete globalThis.Worker});
 const sent=[];
 globalThis.Worker=class {
   postMessage({id,op,args}){
     const reply=result=>this.onmessage({data:{id,result}});
     if(op==="probe"||op==="prepare")queueMicrotask(()=>reply(true));
     else sent.push({op,args,reply});
   }
 };
 const view=await startRenderer({transferControlToOffscreen:()=>({})},null,{fail:assert.fail,camera:()=>null});
 const frame=async(mode=18)=>{
   view.draw(600,400,0,0,4,0,0,mode);
   const {args,reply}=sent.shift();
   clock+=cost;
   reply({ready:true,settling:false});
   await new Promise(resolve=>setImmediate(resolve));
   return args[0].args[7];
 };
 view.turning(true);
 for(let i=0;i<3;i++)assert.equal(await frame(),18);
 cost=60;
 for(let i=0;i<4;i++)assert.equal(await frame(),31);
 assert.equal(await frame(6),6,"another chosen coat is left alone");
 const photo=view.capture("thumbnail");
 const {args,reply}=sent.shift();
 assert.equal(args[0].args[7],6);
 reply("saved");await photo;
 view.draw(600,400,0,0,4,0,0,18);
 const light=sent.shift();
 assert.equal(light.args[0].args[7],31);
 const still=view.capture("thumbnail");
 const full=sent.shift();
 assert.equal(full.args[0].args[7],18);
 full.reply("saved");await still;
 light.reply({ready:true,settling:false});
 await new Promise(resolve=>setImmediate(resolve));
 view.turning(false);
 assert.equal(await frame(),18);
 // One quick full frame is enough to stay with the full coat.
 view.turning(true);
 assert.equal(await frame(),18);
});
