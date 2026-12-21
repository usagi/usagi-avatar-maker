// Static RabbitRig inspection. Adapted from UNAvatar Compute Fur Cards.
// Cache the three endpoints of each triangle, then expand the 12 segments
// per triangle in the vertex stage without storing a second full mesh.
// MIT License
// 
// Copyright (c) 2026 usagi / USAGI.NETWORK
// 
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
// 
// The above copyright notice and this permission notice shall be included in all
// copies or substantial portions of the Software.
// 
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
// SOFTWARE.
// 
// Third-party components:
// 
struct Camera { vp:mat4x4f, coat:vec4f, extra:vec4f }
struct Vertex { p:vec4f,n:vec4f,t:vec4f,uv:vec4f }
struct Tips { outer:vec4f,inner:vec4f }
@group(0) @binding(0) var<uniform> cam:Camera;
@group(0) @binding(1) var<storage,read> skin:array<Vertex>;
@group(0) @binding(2) var<storage,read> indices:array<u32>;
@group(0) @binding(3) var<storage,read_write> ends:array<Tips>;
@group(0) @binding(4) var lay:texture_2d<f32>;
@group(0) @binding(5) var lengths:texture_2d<f32>;
@group(0) @binding(6) var linear:sampler;
@group(0) @binding(7) var<storage,read> tips:array<Tips>;
@group(0) @binding(8) var colour:texture_2d<f32>;
@group(0) @binding(9) var noise:texture_2d<f32>;
@group(0) @binding(10) var repeatLinear:sampler;

@compute @workgroup_size(64)
fn grow(@builtin(global_invocation_id) gid:vec3u){
 let i=gid.x;
 if i>=arrayLength(&ends){return;}
 let v=skin[indices[i]];
 let start=i-i%3u;
 let j=indices[start]+indices[start+1u]+indices[start+2u]+indices[i]*2u;
 let seed=j*vec3u(1597334677u,3812015801u,2912667907u);
 // Unity exchanges X and Z. All camera-space geometry here stays in maker axes.
 let scatter=normalize(vec3f(seed.zyx)*(2./4294967295.)-1.)*cam.coat.y;
 let d=textureSampleLevel(lay,linear,v.uv.xy,0.).xy*2.-1.;
 let n=v.n.xyz;
 let axis=normalize(v.t.xyz*d.x+cross(n,v.t.xyz)*d.y+n*sqrt(max(0.,1.-dot(d,d)))*1.001);
 let reach=cam.coat.x*textureSampleLevel(lengths,linear,v.uv.xy,0.).r;
 ends[i]=Tips(vec4f((axis+scatter)*reach,0.),vec4f((axis*cam.coat.z+scatter)*reach,0.));
}

struct Out {@builtin(position) pos:vec4f,@location(0) uv:vec2f,@location(1) n:vec3f,@location(2) layer:f32}
@vertex fn surface(@builtin(vertex_index) i:u32)->Out{
 let v=skin[i];
 return Out(cam.vp*v.p,v.uv.xy,v.n.xyz,0.);
}
// Order of the closed strip for FurLayerNum 3, in sixths.
const path=array<vec3f,13>(vec3f(6,0,0),vec3f(0,3,3),vec3f(0,6,0),vec3f(3,0,3),vec3f(0,0,6),vec3f(3,3,0),vec3f(1,4,1),vec3f(0,3,3),vec3f(1,1,4),vec3f(3,0,3),vec3f(4,1,1),vec3f(3,3,0),vec3f(6,0,0));
fn card(id:u32,tri:u32,pre:bool)->Out{
 let i=tri*3u;
 let w=path[id/2u]/6.;
 let a=skin[indices[i]];let b=skin[indices[i+1u]];let c=skin[indices[i+2u]];
 let layer=f32(id%2u);
 var p=a.p*w.x+b.p*w.y+c.p*w.z;
 if layer>0. {
  let x=tips[i];let y=tips[i+1u];let z=tips[i+2u];
  p+=select(x.outer,x.inner,pre)*w.x+select(y.outer,y.inner,pre)*w.y+select(z.outer,z.inner,pre)*w.z;
 }
 return Out(cam.vp*p,a.uv.xy*w.x+b.uv.xy*w.y+c.uv.xy*w.z,a.n.xyz*w.x+b.n.xyz*w.y+c.n.xyz*w.z,layer);
}
@vertex fn core(@builtin(vertex_index) id:u32,@builtin(instance_index) tri:u32)->Out{return card(id,tri,true);}
@vertex fn fringe(@builtin(vertex_index) id:u32,@builtin(instance_index) tri:u32)->Out{return card(id,tri,false);}

fn lit(i:Out)->vec3f{
 let base=textureSample(colour,linear,i.uv).rgb;
 let angle=dot(normalize(i.n),normalize(vec3f(.65,.8,.7)));
 return base*(.56+.44*smoothstep(-.30,.78,angle));
}
@fragment fn opaque(i:Out)->@location(0) vec4f{return vec4f(lit(i),1.);}
fn strand(i:Out,pre:bool)->vec4f{
 let grain=textureSample(noise,repeatLinear,i.uv*cam.extra.x).r;
 let layer=clamp(i.layer,.00001,1.);
 let shift=mix(cam.coat.w,1.,layer);
 let a=grain-shift*shift*shift*select(1.,abs(shift),pre)+select(0.,.25,pre);
 let alpha=select(a,a*5.-2.,pre);
 let ao=select(.8+.25*clamp(1.-grain+grain*layer,0.,1.),1.+.2*(2.*layer-1.)*clamp(1.-fwidth(i.layer),0.,1.),pre);
 let rgb=lit(i)*ao;
 if alpha<=select(.015,0.,pre){discard;}
 return vec4f(rgb,clamp(alpha,0.,1.));
}
@fragment fn solidHair(i:Out)->@location(0) vec4f{return strand(i,true);}
@fragment fn softHair(i:Out)->@location(0) vec4f{return strand(i,false);}
