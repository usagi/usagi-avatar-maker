// The canvas is clear around the rabbit, so the page's room shows behind it.
// Compare the export worker's actual atlas and bind mesh in the live camera.
// The importer uses Unity's noise asset. Here we synthesize a seeded mask
// with similar grain. Lighting, compression and filtering are approximations.
export function readCoat(bytes) {
  const {buffer,byteOffset,byteLength}=bytes;
  const words=new Uint32Array(buffer,byteOffset,byteLength/4);
  const floats=new Float32Array(buffer,byteOffset,words.length);
  const [length,wool,edge]=floats;
  const count=words[3];
  if (!count || count*11+4>=words.length || !(length>0 && wool>=0 && wool<=1 && edge>0)) throw Error("被毛データが不正です");
  const mesh=new Float32Array(count*16);
  for(let i=0;i<count;i++){
    const j=i*16;
    for(let k=0;k<3;k++){
      const src=4+3*(k*count+i);
      mesh.set(floats.subarray(src,src+3),j+k*4);
    }
    mesh[j+3]=1;
    const uv=4+9*count+2*i;
    mesh[j+12]=floats[uv];mesh[j+13]=1-floats[uv+1];
  }
  let cursor=4+11*count;
  if(words[cursor++]!==2)throw Error("材質数が一致しません");
  const indices=[0,1].map(()=>{
    const size=words[cursor++];
    if(!size || size%3 || size>words.length-cursor)throw Error("三角形が不正です");
    const index=words.slice(cursor,cursor+size);
    cursor+=size;
    // Unity mirrors the mesh and reverses the last two indices.
    for(let j=0;j<size;j+=3){const b=index[j+1];index[j+1]=index[j+2];index[j+2]=b;}
    return index;
  });
  const maps=Array.from({length:4},()=>{
    const size=words[cursor++];
    if(!size || size*size>words.length-cursor)throw Error("毛色画像が不正です");
    const pixels=bytes.subarray(cursor*4,(cursor+size*size)*4);
    cursor+=size*size;
    return {size,pixels};
  });
  if(cursor!==words.length)throw Error("被毛データの長さが一致しません");
  return {mesh,indices,maps,length,wool,edge};
}

export function grain(){
  const pixels=new Uint8Array(128*128*4);
  let s=215;
  function random(){s=(Math.imul(1664525,s)+1013904223)>>>0;return s/4294967296;}
  for(let i=0;i<pixels.length;i+=4)pixels[i]=Math.max(0,(random()+random()+random()-.45)*60);
  return {size:128,pixels};
}

export async function mountCoat(canvas,bytes,onError){
  const data=readCoat(bytes);
  const adapter=await navigator.gpu.requestAdapter();
  if(!adapter)throw Error("WebGPU が利用できません");
  const d=await adapter.requestDevice();
  const ctx=canvas.getContext("webgpu");
  let disposed=false;
  function dispose(){if(!disposed){disposed=true;ctx?.unconfigure();d.destroy();}}
  d.lost.then(()=>{if(!disposed)onError(new Error("描画デバイスが切断されました"));});
  try{
    const source=await fetch(new URL("./unity-coat.wgsl",import.meta.url));
    if(!source.ok)throw Error("被毛シェーダーを読み込めません");
    const module=d.createShaderModule({code:await source.text()});
    const errors=(await module.getCompilationInfo()).messages.filter(m=>m.type==="error");
    if(errors.length)throw Error(errors[0].message);
    d.pushErrorScope("validation");
    const format=navigator.gpu.getPreferredCanvasFormat();
    ctx.configure({device:d,format,alphaMode:"premultiplied"});
    const U=GPUBufferUsage;
    function buffer(size,usage,src){
      const buf=d.createBuffer({size,usage:usage|U.COPY_DST});
      if(src)d.queue.writeBuffer(buf,0,src);
      return buf;
    }
    function texture({size,pixels}){
      const t=d.createTexture({size:[size,size],format:"rgba8unorm",usage:GPUTextureUsage.TEXTURE_BINDING|GPUTextureUsage.COPY_DST});
      d.queue.writeTexture({texture:t},pixels,{bytesPerRow:size*4},[size,size]);
      return t.createView();
    }
    const {mesh,indices,maps,length,wool,edge}=data;
    const uniform=buffer(96,U.UNIFORM);
    d.queue.writeBuffer(uniform,64,new Float32Array([length,.34*wool,.8-.41*wool,-1+.3*wool,edge/((1-wool)/256+wool/7),0,0,0]));
    const vertices=buffer(mesh.byteLength,U.STORAGE,mesh);
    const [coat,parts]=indices.map(i=>buffer(i.byteLength,U.INDEX|U.STORAGE,i));
    const ends=buffer(indices[0].length*32,U.STORAGE);
    const [colour,mask,lay,small]=maps.map(texture);
    const linear=d.createSampler({minFilter:"linear",magFilter:"linear"});
    const repeat=d.createSampler({minFilter:"linear",magFilter:"linear",addressModeU:"repeat",addressModeV:"repeat"});
    const noise=texture(grain());
    function bind(p,entries){return d.createBindGroup({layout:p.getBindGroupLayout(0),entries:Object.entries(entries).map(([k,resource])=>({binding:Number(k),resource:resource instanceof GPUBuffer?{buffer:resource}:resource}))});}
    const pipeline=(vs,fs,transparent=false)=>d.createRenderPipelineAsync({
      layout:"auto",vertex:{module,entryPoint:vs},primitive:{topology:vs==="surface"?"triangle-list":"triangle-strip"},
      multisample:{count:4,alphaToCoverageEnabled:vs==="core"},
      depthStencil:{format:"depth24plus",depthWriteEnabled:!transparent,depthCompare:"less-equal"},
      fragment:{module,entryPoint:fs,targets:[{format,blend:transparent?{color:{srcFactor:"src-alpha",dstFactor:"one-minus-src-alpha"},alpha:{srcFactor:"one",dstFactor:"one-minus-src-alpha"}}:undefined}]}
    });
    const [grow,base,core,fringe]=await Promise.all([
      d.createComputePipelineAsync({layout:"auto",compute:{module,entryPoint:"grow"}}),
      pipeline("surface","opaque"),pipeline("core","solidHair"),pipeline("fringe","softHair",true)]);
    const common={0:uniform,1:vertices,6:linear};
    const surfaces=[colour,small].map(t=>bind(base,{...common,8:t}));
    const layers=[core,fringe].map(p=>[p,bind(p,{...common,2:coat,7:ends,8:colour,9:noise,10:repeat})]);
    const enc=d.createCommandEncoder(),pass=enc.beginComputePass();
    pass.setPipeline(grow);pass.setBindGroup(0,bind(grow,{...common,2:coat,3:ends,4:lay,5:mask}));
    pass.dispatchWorkgroups(Math.ceil(indices[0].length/64));pass.end();d.queue.submit([enc.finish()]);
    const error=await d.popErrorScope();if(error)throw Error(error.message);
    d.addEventListener("uncapturederror",e=>{if(!disposed)onError(new Error(e.error.message));});
    let last,ms,depth;
    function draw(matrix,w,h){
      if(disposed||!w||!h)return;
      const ratio=Math.min(1,1536/Math.max(w,h));
      w=Math.max(1,Math.round(w*ratio));h=Math.max(1,Math.round(h*ratio));
      if(!ms||w!==canvas.width||h!==canvas.height){
        ms?.destroy();depth?.destroy();canvas.width=w;canvas.height=h;
        const target=format=>d.createTexture({format,size:[w,h],sampleCount:4,usage:GPUTextureUsage.RENDER_ATTACHMENT});
        ms=target(format);depth=target("depth24plus");
      }else if(last&&matrix.every((x,i)=>x===last[i]))return;
      last=matrix;d.queue.writeBuffer(uniform,0,matrix);
      const cmd=d.createCommandEncoder();
      const p=cmd.beginRenderPass({colorAttachments:[{view:ms.createView(),resolveTarget:ctx.getCurrentTexture().createView(),loadOp:"clear",clearValue:[0,0,0,0],storeOp:"discard"}],
        depthStencilAttachment:{view:depth.createView(),depthClearValue:1,depthLoadOp:"clear",depthStoreOp:"discard"}});
      p.setPipeline(base);
      for(const [i,index] of [coat,parts].entries()){p.setBindGroup(0,surfaces[i]);p.setIndexBuffer(index,"uint32");p.drawIndexed(indices[i].length);}
      for(const [pipe,group] of layers){p.setPipeline(pipe);p.setBindGroup(0,group);p.draw(26,indices[0].length/3);}
      p.end();d.queue.submit([cmd.finish()]);
    }
    return {draw,dispose};
  }catch(e){dispose();throw e;}
}
