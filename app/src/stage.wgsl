// The room behind the rabbit: light on the wall, a pool of light on the floor, and the shade the
// body leaves there. One triangle fills the picture before the rabbit is drawn over it.
// The shade is the light each sphere along the posed bones keeps from the floor, so it is dark
// and tight under a paw that rests, soft under the belly, and thins as a jump leaves the ground.
struct Stage {
 unproject:mat4x4f,
 pool:vec4f, // floor centre x and z, radius, strength
 light:vec4f, // wall colours: at the light, halfway, and in the corners
 middle:vec4f,
 corner:vec4f,
 floor_light:vec4f,
 shade:vec4f, // colour, strength
 bodies:array<vec4f,24>, // centre, radius; a radius of 0 is empty
}
@group(0) @binding(0) var<uniform> stage:Stage;
struct Corner {@builtin(position) position:vec4f,@location(0) screen:vec2f}
@vertex fn vs(@builtin(vertex_index) i:u32)->Corner {
 let corners=array<vec2f,3>(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3));
 return Corner(vec4f(corners[i],0,1),corners[i]);
}
fn point(screen:vec2f,depth:f32)->vec3f {
 let p=stage.unproject*vec4f(screen,depth,1);
 return p.xyz/p.w;
}
@fragment fn fs(in:Corner)->@location(0) vec4f {
 let reach=length((in.screen-vec2f(0.14,0.46))*vec2f(0.74,0.62));
 var colour=mix(stage.light.rgb,stage.middle.rgb,smoothstep(0.,0.55,reach));
 colour=mix(colour,stage.corner.rgb,smoothstep(0.45,1.15,reach));
 let near=point(in.screen,0.);
 let way=point(in.screen,1.)-near;
 // The floor is y=0. Rays that miss it, or look up from beneath, see only the wall.
 let t=-near.y/way.y;
 if(near.y>0. && way.y<0. && t<1.) {
  let at=(near+way*t).xz;
  let away=length(at-stage.pool.xy)/stage.pool.z;
  let lit=1.-smoothstep(0.35,1.,away);
  colour=mix(colour,stage.floor_light.rgb,stage.pool.w*lit);
  var open=1.;
  for(var i=0;i<24;i++) {
   let body=stage.bodies[i];
   if(body.w<=0.){continue;}
   let height=max(body.y,body.w*0.55);
   let d=length(vec3f(at.x-body.x,height,at.y-body.z));
   open*=1.-min(body.w*body.w*height/(d*d*d),0.86);
  }
  colour=mix(colour,stage.shade.rgb,stage.shade.w*(1.-open)*(1.-smoothstep(0.8,1.3,away)));
 }
 // Less than one step of noise keeps the slow gradients from banding.
 let noise=fract(52.9829189*fract(dot(in.position.xy,vec2f(0.06711056,0.00583715))))-0.5;
 return vec4f(colour+noise/255.,1);
}
