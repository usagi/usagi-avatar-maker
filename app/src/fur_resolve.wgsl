@group(0) @binding(0) var accumulation:texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4f {
 let corners=array<vec2f,3>(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3));
 return vec4f(corners[i],0,1);
}
@fragment fn fs(@builtin(position) pixel:vec4f)->@location(0) vec4f {
 let sum=textureLoad(accumulation,vec2i(pixel.xy),0);
 return vec4f(sum.rgb/max(sum.a,0.00001),1.-exp(-sum.a));
}
