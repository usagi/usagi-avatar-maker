// Compile the heavy WGSL entry points asynchronously on the canvas device.
// These descriptors only warm the browser cache. Rendering stays in wgpu.
export async function warm(device,format,code) {
 const module=device.createShaderModule({code});
 const attributes=[3,3,3,3,3,1,3,3,3,3,4];let offset=0;
 const layout=attributes.map((n,shaderLocation)=>{const entry={format:n===1?"float32":"float32x"+n,offset,shaderLocation};offset+=4*n;return entry});
 const plus={srcFactor:"one",dstFactor:"one"};
 const alpha={srcFactor:"src-alpha",dstFactor:"one-minus-src-alpha"};
 const pipeline=(write,weighted)=>device.createRenderPipelineAsync({
   layout:'auto',vertex:{module,entryPoint:'vs',buffers:[{arrayStride:offset,attributes:layout}]},
   fragment:{module,entryPoint:weighted?'fs_weighted':'fs',targets:[{format:weighted?'rgba16float':format,blend:weighted?{color:plus,alpha:plus}:{color:alpha,alpha:{srcFactor:"one",dstFactor:"one-minus-src-alpha"}}}]},
   depthStencil:{format:"depth24plus",depthWriteEnabled:write,depthCompare:"less"}
 });
 return Promise.all([pipeline(true,false),pipeline(false,false),pipeline(false,true)]);
}
