// A mane, velvet and the Dutch pattern follow the same rest-space zones as the offline bake.
// Seasonal patches share one rest-space fraction for colour, loft and tip coverage.
// Lay short guard hairs over the flank and break up parallel streaks in the
// rest chart. Seasonal length and local pile, rather than breed, set the taper.
// Vary optical coverage across each long lock in rest space. Its core stays
// full while the fine edge transmits more background and scatters key light.
// Bend long tips with the waist and shoulder before floor contact. Roots stay skinned.
// Ear section offsets and breast expansion act on the coat roots before skinning.
// Transient face offsets precede skinning and leave the pigment chart unchanged.
// Body patches use the rest-frame arc from the spine, matching the offline bake.
// Paint local markings over both seasonal coats in rest space, before posing.
// In a stretch, distribute lumbar flexion and keep the upper haunch on the pelvis.
// Share the outer return as the paw swings outward, then round the exposed heel.
// Unroll the seated instep and its coat as the foot separates from the leg.
// Slide compact hock skin out of the thigh crease while the toes roll down.
// Ease the lateral slide across the fold and spare the shin the full rearward pull.
// Relax the upper part of the slide once the paw has cleared the thigh.
// Release compressed sole hair when a stretch rolls the foot off the floor.
// Let the belly coat meet the floor as the hind feet turn back.
// Restore the rotation midpoint at the hocks during a belly stretch.
// Release the broad instep from the folded thigh while the toes point down.
// Let the inner fold slide below the thigh and round the outer heel as it rolls.
// Taper that support onto the shin without disturbing the thigh contact.
// Bend the dorsal coat and skin together along the posed spine.
// Spread chest compression over the front of the neck during a rear.
// Across the throat and rolling hocks, blend skin lighting with scattering
// around the posed hair shaft. Bare hocks keep their skin normals.
// Chest and belly nap follows the torso weights and stays fixed in the coat chart.
// Short limb fur resists sag. Bind weights keep the nap on the feet as they lift.
// Let the chest attachment rise but keep the free fold hanging under gravity.
// A root mask carries the chest fold displacement through every layer of the coat.
// Body, guard hairs and cards use four joint weights. Explicit pairs have zero extras.
// Keep the short winter pile dense to the tail tip.
// Short rump hair follows the underside of the haunch without a second long drop.
// Rest-space folds attenuate ambient light where the short muzzle coat overlaps.
// Jaw motion and lip coverage use the oral blend without moving the eyelids.
// Outer fleece layers accumulate with the hair cards so isolated tips
// fade into the background instead of writing opaque dots.
// The inner fleece shares the long outer fibers’ comb and bends less
// under its own weight along the back than at the hanging sides.
// Shade the skinned surface and coat. On round ears the pale guard hairs
// cross the darker lining, which stays attached to the blade in rest space.
// Winter pile follows the chest into the forelegs and fades over the
// tail attachment so the tip does not carry a second layer of trunk fur.
// White hair in every marking: the same as the coat of a white rabbit (`ruby-eyed-white` in varieties.json), and as WHITE_HAIR in export.rs.
const WHITE_HAIR = vec3f(1.1,1.089,1.067);
struct Scene { camera:mat4x4f, bone:array<mat4x4f,37>, motion:vec4f, sniff:vec4f, eyelids:vec4f, coat:vec4f, molt:vec4f, summerColor:vec4f, winterColor:vec4f, pattern:vec4u, rgbDiffuse:u32, omitGrazing:u32, fiberSpecular:u32, omitEyePanel:u32, panelAngle:f32, keyAngle:f32, showNormals:u32, mouth:f32, stem:u32, loft:f32, buff:f32, plush:f32, brown:array<vec4f,6>, winter:vec4f, nose:vec4f, lip:vec4f, wool:f32, lipDetail:f32, paleBreast:f32, paleTips:f32, dewlap:vec4f, throat:vec4f, back:vec4f, hock:array<mat4x4f,2>, bowl:vec4f, blaze:vec4f, tips:vec4f, socks:vec4f, coatAxis:vec4f, chestEyes:vec4f, spots:array<vec4f,4>, blades:array<mat4x4f,2>, editShift:vec4f, editEye:vec4f, editChart:vec4f, editProfile:array<vec4f,32>, editParts:vec4f, shoulder:vec4f, foldSize:vec4f, earRing:array<vec4f,45>, earDelta:array<vec4f,45>, bib:array<vec4f,680>, drift:array<vec4f,2>, paleEar:vec4f, points:array<vec4f,9>, broken:vec4u }
@group(0) @binding(0) var<uniform> scene:Scene;
@group(0) @binding(1) var furVectorTex:texture_2d<f32>;
@group(0) @binding(2) var furMasks:texture_2d<f32>;
@group(0) @binding(3) var combSampler:sampler;
struct V { @builtin(position) clip:vec4f, @location(0) normal:vec3f, @location(1) color:vec3f, @location(2) point:vec3f, @location(3) layer:f32, @location(4) @interpolate(flat) mode:u32, @location(5) eye:vec3f, @location(6) world:vec3f, @location(7) flow:vec3f, @location(8) cardSide:f32, @location(9) @interpolate(flat) softEdge:u32, @location(10) worldFiber:vec3f, @location(11) coatMasks:vec4f, @location(12) shaftLight:f32, @location(13) summer:f32, @location(14) chestTip:f32 }
// How far the hair here is long, 0 to 1: the fleece of an Angora everywhere, a mane round the head
// only (scene.paleEar.z). The region is the same as mane_region in coat.rs.
fn mane_region(p:vec3f)->f32 {
 let head=smoothstep(0.97,1.08,p.y);
 let face=0.70+0.10*smoothstep(1.34,1.44,p.y);
 return (1.-smoothstep(face,face+0.13,p.x)*head)*smoothstep(0.10,0.42,p.x)*smoothstep(0.56,0.86,p.y)*(1.-smoothstep(0.98,1.10,p.x));
}
fn long_hair(p:vec3f)->f32 {
 return max(clamp(scene.wool/0.32,0.,1.),scene.paleEar.z*smoothstep(0.08,0.50,mane_region(p)));
}
fn safe_norm(v:vec3f)->vec3f { return v/max(length(v),1e-5); }
// Skin coordinates exclude the eyelid margins and the short central lip.
fn outer_cheek(p:vec3f,feature:vec3f)->f32 {
 let side=smoothstep(0.085,0.155,abs(feature.x));
 let height=smoothstep(0.97,1.045,feature.y)*(1.-smoothstep(1.19,1.275,feature.y));
 return select(0.,side*height*smoothstep(0.71,0.85,p.x),feature.z>=3.);
}
// The cheek-side margin stays nearly in place as the mountain hare squints.
// The later rise joins the existing closed pose.
fn lower_lid_phase(t:f32,u:f32)->f32 {
 // The cheek remains steady centrally; the temporal lower edge moves earlier.
 let temporal=1.-smoothstep(-0.72,-0.08,u);
 return mix(t,mix(t*t*t*t*t,t*t,temporal),scene.loft);
}
// The temporal portion has less distance to the seam but descends with
// the middle in the recorded squint. The two endpoints stay exact.
fn upper_lid_phase(t:f32,u:f32)->f32 {
 return t+scene.loft*t*(1.-t)*(0.90-1.22*smoothstep(-0.48,0.18,u));
}
// Forearms, metapodials and digits. Blend across the joint with the skin.
fn distal_fur(id:f32)->f32 {
 return select(0.,1.,id==8. || id==10. || id==11. || id==14. || id==16. || id==17. || id>=19.);
}
// Lathe a glazed bowl for the chin-marking preview. It shares the
// opaque depth buffer with the rabbit, but has no skin or hair weights.
// Negative radius selects a soft, broad-topped cushion on the same grid.
fn bowlVertex(id:u32)->V {
 var profile=array<vec2f,13>(
   vec2f(0.,0.),vec2f(.76,0.),vec2f(.85,.045),vec2f(.88,.15),
   vec2f(1.02,.78),vec2f(1.06,.92),vec2f(1.04,.98),vec2f(1.,1.),
   vec2f(.95,.98),vec2f(.93,.91),vec2f(.76,.28),vec2f(.66,.18),vec2f(0.,.18));
 let corner=array<vec2u,6>(vec2u(0,0),vec2u(0,1),vec2u(1,0),vec2u(1,0),vec2u(0,1),vec2u(1,1))[id%6u];
 let ring=id/384u+corner.y;
 let theta=6.2831853*f32(id/6u%64u+corner.x)/64.;
 let axis=vec3f(cos(theta),0.,sin(theta));
 if scene.bowl.z<0. {
   profile=array<vec2f,13>(vec2f(0.),vec2f(.66,0.),vec2f(.85,.06),vec2f(.95,.19),
     vec2f(.99,.34),vec2f(1.,.49),vec2f(.99,.52),vec2f(1.,.55),
     vec2f(.96,.75),vec2f(.86,.9),vec2f(.69,.97),vec2f(.42,1.),vec2f(0.,1.));
 }
 let size=abs(scene.bowl.zy);
 let q=profile[ring]*size;
 let d=(profile[min(12u,ring+1u)]-profile[max(1u,ring)-1u])*size;
 let normal=normalize(axis*d.y-vec3f(0.,d.x,0.));
 let pos=vec3f(scene.bowl.x,0.,0.)+scene.bowl.w*(axis*q.x+vec3f(0.,q.y,0.));
 var v:V;
 v.mode=42u;v.cardSide=4.;v.clip=scene.camera*vec4f(pos,1.);v.normal=normal;v.world=pos;
 v.point=vec3f(axis.x,profile[ring].y,axis.z);
 return v;
}
fn glaze(i:V)->vec4f {
 let n=normalize(i.normal);
 let uv=i.point;
 let outer=dot(n.xz,uv.xz)>0.;
 let y=uv.y;
 let stripe=1.-smoothstep(.012,.022,abs(y-.76));
 let wave=sin(14.*atan2(uv.z,uv.x));
 let leaf=1.-smoothstep(.10,.14,length(vec2f((y-.48)-.035*wave,.19*wave)));
 var pigment=mix(vec3f(.18,.48,.44),vec3f(.26,.63,.58),y);
 pigment=mix(pigment,vec3f(.99,.82,.48),max(stripe,leaf));
 pigment=select(vec3f(.94,.90,.79),pigment,outer && y<.91);
 let light=normalize(vec3f(.35,.86,.49));
 let h=normalize(light+normalize(scene.motion.yzw-i.world));
 let spec=.35*pow(max(dot(n,h),0.),52.);
 let shade=(.70+.29*max(0.,dot(n,light)))*mix(.77,1.,smoothstep(.02,.9,y));
 if scene.bowl.z<0. {
   let seam=1.-smoothstep(.012,.028,abs(y-.52));
   return vec4f(mix(vec3f(.88,.56,.49),vec3f(1.,.83,.65),seam)*shade,1.);
 }
 return vec4f(pigment*shade+vec3f(spec),1.);
}
// See layout_mask in the texture baker. Positive Z is animal right.
fn coat_layout(p:vec3f)->f32 {
 let a=scene.coatAxis;
 let m=scene.chestEyes;
 let x=0.56+(p.x-a.w)*1.25/(a.w-a.z);
 let edge=(noise(p*23.)-0.5)*0.035;
 var mask=0.;
 let neck=x-0.22*(p.y-0.78)+0.065*(1.-smoothstep(0.08,0.37,abs(p.z)));
 if m.x>0. {
   let d=min(min(x-0.57+0.24*m.x,0.08+0.31*m.x-abs(p.z)),min(p.y-0.85+0.56*m.x,1.055-p.y));
   mask=smoothstep(-0.025,0.025,d+edge);
 }
 if m.y>0. {
   let d=min(min(neck-0.47+0.55*m.y,0.61-neck),min(p.y-0.32,0.69-p.x));
   mask=max(mask,smoothstep(-0.024,0.024,d+edge));
 }
 let eye=select(m.z,m.w,p.z>0.);
 if eye!=0. && p.x>0.55 {
   let dx=p.x-a.x;
   let dist=length(vec2f(dx*0.83,p.y-a.y+0.14*dx));
   let w=smoothstep(-0.014,0.014,0.035+abs(eye)*0.125-dist-0.11*dx+edge*0.5)*smoothstep(0.045,0.095,abs(p.z));
   if w>0. {mask=sign(eye)*w;}
 }
 if x<0.56 && p.y>0.24 {
   let arc=atan2(p.z,p.y-0.64);
   for(var i=0u;i<4u;i++){
     let s=scene.spots[i];
     if s.z==0. {continue;}
     let r=abs(s.z)*0.32;
     let dx=(x+0.26-0.68*s.x)*r/(r+0.68*s.w);
     let d=r-length(vec2f(dx,(arc-2.15*s.y)*0.40));
     let w=smoothstep(-0.018,0.018,d+edge)*smoothstep(0.24,0.34,p.y)*(1.-smoothstep(0.44,0.56,x));
     mask=mix(mask,sign(s.z),w);
   }
 }
 return mask;
}
// Local pigment in rest space, matching export::marking. +Z is the rabbit's right.
// tips.xy are signed ear coverage and tips.zw the two digit III X anchors.
fn local_mark(p:vec3f, ocular:vec3f)->f32 {
 let side=select(0u,1u,p.z>0.);
 let b=scene.blaze;
 if ocular.z == -1.5 || ocular.z == -1.25 {
   let tip=scene.tips[side];
   if tip==0. {return 0.;}
   return sign(tip)*smoothstep(-0.035,0.035,ocular.y-1.+0.65*abs(tip)+(noise(p*29.)-0.5)*0.025);
 }
 if p.y<0.25 {
   let hind=p.x<(scene.tips.z+scene.tips.w)*0.5;
   let sock=scene.socks[side+select(0u,2u,hind)];
   if sock==0. {return 0.;}
   let depth=p.x-select(scene.tips.z,scene.tips.w,hind)+select(0.22,0.32,hind)*abs(sock)-0.42*(p.y-0.055);
   return sign(sock)*smoothstep(-0.024,0.024,depth+(noise(p*29.)-0.5)*0.025)*(1.-smoothstep(0.13,0.22,p.y));
 }
 if b.x==0. || p.x<0.64 || p.y<0.94 {return 0.;}
 let t=clamp((p.y-1.10)/(0.10+0.31*b.y),0.,1.);
 let radius=b.x*(0.18-0.14*t)*(1.-0.85*smoothstep(0.78,1.,t))*(0.55+0.45*smoothstep(0.98,1.09,p.y));
 let centre=b.z*(0.025+0.10*t);
 let d=min(radius-abs(p.z-centre),1.20+0.31*b.y-p.y);
 return smoothstep(-0.018,0.018,d+(noise(p*29.)-0.5)*0.025)*smoothstep(0.64,0.86,p.x)*smoothstep(0.94,1.05,p.y);
}

// Where a broken coat keeps its colour, off the ears. The same as broken_colour in export.rs.
fn broken_colour(seed:u32,p:vec3f,tail:f32)->f32 {
 let h=hash_u32(seed);
 let offset=vec3f(f32(h&1023u),f32((h>>10u)&1023u),f32(h>>20u))*0.125;
 let edge=0.030*(noise(p*27.+offset)-0.5);
 let nose=0.160-length(vec3f(1.0*(p.x-1.18),1.15*(p.y-1.13),0.58*p.z));
 let eye=min(0.088-length(vec2f(0.80*(p.x-scene.coatAxis.x),p.y-scene.coatAxis.y)),abs(p.z)-0.07);
 let head=smoothstep(-0.012,0.012,max(nose,eye)+edge)*smoothstep(0.60,0.70,p.x)*smoothstep(0.90,0.98,p.y);
 let field=noise(p*2.7+offset)+0.13*noise(p*9.+offset)+0.42*(p.y-0.86)-0.55*smoothstep(0.30,0.62,p.x);
 let back=smoothstep(0.52,0.57,field)*smoothstep(0.34,0.46,p.y);
 return max(max(head,back),tail);
}
// Where the Dutch pattern is white, off the ears. The same as dutch_white in export.rs.
fn dutch_white(share:f32,p:vec3f)->f32 {
 let edge=0.016*(noise(p*31.)-0.5);
 let t=clamp((p.x-0.66)/0.44,0.,1.);
 let blaze=0.010+0.070*t*t*sqrt(t);
 let back=0.63-0.15*smoothstep(1.14,1.32,p.y);
 let front=1.065-0.10*max(p.y-1.15,0.);
 let cheek=min(min(p.x-back,front-p.x),min(p.y-0.99-0.25*max(p.x-0.80,0.),abs(p.z)-blaze));
 let less=1.-share;
 let drawn=0.35*less*max(smoothstep(0.45,0.95,p.y),less*less*less);
 let fore=min(p.x-0.20-0.06*(p.y-0.7)-drawn,-cheek-0.10*less);
 let stop=min(min(p.x-scene.tips.w+0.21,0.24-p.y),0.20-p.x)-0.35*less;
 return smoothstep(-0.010,0.010,max(fore,stop)+edge);
}
// Rows increase in height, columns follow the arc from sternum to flank.
// The second plane tracks the combed hair and the original skin radius.
fn bibSample(i:u32, f:vec2f)->vec4f {
 return mix(mix(scene.bib[i],scene.bib[i+1u],f.x),
            mix(scene.bib[i+10u],scene.bib[i+11u],f.x),f.y);
}
@vertex fn vs(@location(0)restAt:vec3f,@location(1)restN:vec3f,@location(2)c:vec3f,@location(3)bind:vec3f,@location(4)restGroom:vec3f,@location(5)tip:f32,@location(6) ocular:vec3f,@location(7)twitch:vec3f,@location(8)chart:vec3f,@location(9)attachment:vec3f,@location(10)extra:vec4f,@builtin(instance_index) rawInstance:u32,@builtin(vertex_index) vertexIndex:u32)->V {
 if rawInstance==42u { return bowlVertex(vertexIndex); }
 var at=restAt;
 var n=restN;
 var groom=restGroom;
 let instep=attachment.x<0.;
 let fold=select(attachment,vec3f(0.),instep);
 if instep {
   // The foot turns away from both contact surfaces. A common rotation
   // of the whole leg leaves the crease intact. Release over ~10 degrees.
   let i=select(8u,14u,at.z>=0.);
   let along=scene.bone[i][0].xyz;
   let cosine=min(dot(along,scene.bone[i-1u][0].xyz),dot(along,scene.bone[i-2u][0].xyz));
   let open=smoothstep(0.,0.015,1.-cosine);
   let depth=-attachment.x;
   at.x+=open*depth;
   // Invert the seated warp only as far as it has opened. Recover the
   // vertical derivative from the unchanged height and quadratic falloff.
   let dy=-4.*sqrt(0.035*depth)*(at.y-0.17)/(0.075*0.075);
   let slope=vec3f(attachment.y,dy,attachment.z)*(open/(1.-attachment.y));
   n=normalize(restN-slope*(restN.x/(1.+slope.x)));
   let shaft=restGroom+vec3f(dot(slope,restGroom),0.,0.);
   groom=shaft*(length(restGroom)/max(length(shaft),1e-12));
 }
 // Every coat region below is read on the chart head, so it stays on the
 // same anatomy when the head changes. `at` is the vertex itself.
 var p=chart;
 // Apply the measured section change before the pose and coat extrusion.
 if scene.editParts.x>0. && (ocular.z== -1.5 || ocular.z== -1.25) {
   let k=clamp(ocular.y*44.,0.,44.);
   let j=min(43u,u32(k));
   let f=k-f32(j);
   let mirror=vec3f(1.,1.,select(-1.,1.,at.z>=0.));
   let ring=mix(scene.earRing[j],scene.earRing[j+1u],f);
   let offset=mix(scene.earDelta[j],scene.earDelta[j+1u],f);
   at+=(at-ring.xyz*mirror)*ring.w+offset.xyz*mirror;
 }
 if scene.editParts.y>0. && ocular.z>=3. && !instep {
   let local=at-scene.shoulder.xyz;
   let ids=vec4f(bind.xy,extra.xy);
   let breast=dot(select(vec4f(0.),vec4f(1.-bind.z-extra.z-extra.w,bind.z,extra.zw),
                         (ids==vec4f(1.)) | (ids==vec4f(2.))),vec4f(1.));
   let share=scene.editParts.z;
   let q=local+vec3f(0.12,0.34,0.);
   let row=q.y/0.0315;
   if share<1. {
     // Retain the continuous outer silhouette when the old dense coat
     // masks the underlying skin or a contracting fold closes on itself.
     let t=scene.foldSize.x;
     let r=scene.foldSize.y;
     let z=local.z/max(0.01,scene.shoulder.w);
     let h=local.y+0.035+0.045*t-0.08*t*z*z;
     let mask=smoothstep(-0.14,0.05,local.x)*(1.-smoothstep(0.045,0.215,abs(h)))
              *(1.-smoothstep(0.68,1.4,abs(z)))*smoothstep(0.,0.62,breast);
     let growth=mask*(r-t);
     let depth=0.095+0.05*(r+t-1.);
     at+=(1.-share)*growth*vec3f(depth,-0.018+0.035*z*z,scene.shoulder.w*0.49*z);
   }
   if share>0. && q.x>0. && row>0. && row<16. {
     let coord=vec2f(9.*abs(q.z)/(q.x+abs(q.z)),row);
     let cell=min(vec2u(coord),vec2u(8u,15u));
     let i=cell.x+10u*cell.y;
     let f=coord-vec2f(cell);
     let surface=bibSample(i,f);
     let hair=bibSample(i+170u,f);
     let radius=length(q.xz);
     let mask=smoothstep(0.,0.055,q.x)*smoothstep(0.,3.,row)*(1.-smoothstep(12.,16.,row))
              *smoothstep(0.,0.68,breast)*(1.-smoothstep(0.035,0.12,abs(radius-hair.w)));
     let mirror=vec3f(1.,1.,sign(q.z));
     // A radial section is reliable over the breast, but crosses the
     // shoulder near grazing angles. Retain the individual coat there.
     let weight=share*mask*smoothstep(0.12,0.72,q.x/max(radius,0.001));
     let shift=bibSample(i+340u,f);
     at+=weight*shift.xyz*mirror;
     p+=weight*bibSample(i+510u,f).xyz*mirror;
     let turn=weight*smoothstep(0.,0.06,abs(surface.w));
     n=safe_norm(mix(n,surface.xyz*mirror,turn));
     if length(groom)>0.0001 {
       let comb=safe_norm(hair.xyz*mirror)*length(groom);
       // Fleece gravity and coverage use shaft length as well as angle.
       // A small turn of a long lock must keep the individual card lean.
       let wool=clamp(scene.wool/0.32,0.,1.);
       let ratio=clamp(length(hair.xyz)/max(0.001,shift.w),0.4,1.6);
       let bent=safe_norm(mix(groom,comb,turn))*length(groom);
       groom=bent*mix(1.,ratio,turn*wool);
     }
   }
 }
 if scene.editShift.w>0. && rawInstance!=20u {
   let skull=select(0.,1.-bind.z-extra.z-extra.w,bind.x==3.)+select(0.,bind.z,bind.y==3.);
   let pinna=ocular.z== -1.5 || ocular.z== -1.25;
   let face=select(smoothstep(0.47,0.69,p.x)*smoothstep(0.83,1.00,p.y),0.,pinna);
   if face>0. || pinna {
     let side=vec3f(1.,1.,select(-1.,1.,p.z>=0.));
     let radius=length(p*side-scene.editChart.xyz);
     let eye=1.-smoothstep(0.066,0.16,radius);
     let u=clamp((p.x-0.40)/0.032,0.,31.);
     let j=min(u32(u),30u);
     let d=mix(scene.editProfile[j],scene.editProfile[j+1u],u-f32(j));
     let lateral=mix(at.z*d.y,side.z*d.z,eye);
     at+=face*((at-scene.editEye.xyz*side)*eye*scene.editEye.w+vec3f(d.x,0.,lateral));
     at+=scene.editShift.xyz*select(max(skull,face),1.,pinna);
   }
 }
 let standardJaw=rawInstance==33u;
 // Instance 34 selects plantar detail for the weighted fur base.
 let winterTuft=rawInstance>=35u;
 let plantarBase=rawInstance==34u;
 let drawInstance=select(select(rawInstance,25u,standardJaw),0u,plantarBase || winterTuft);
 let gravityCard=drawInstance>=21u && drawInstance<=32u;
 let instance=select(drawInstance,17u,gravityCard);
 let shell=instance>0u && instance<=16u;
 let layer=select(select(tip,f32(instance)/16.,shell),f32(rawInstance-min(rawInstance,34u))/6.,winterTuft);
 var skin=scene.bone[u32(bind.x)]*(1.-bind.z-extra.z-extra.w)+scene.bone[u32(bind.y)]*bind.z;
 if extra.z>0. {
   skin+=scene.bone[u32(extra.x)]*extra.z+scene.bone[u32(extra.y)]*extra.w;
 }
 // Same longitudinal weighting as pinna_motion. Exclude the scalp cuff.
 if (bind.y==4. || bind.y==5.) && bind.x==3. && ocular.z<=0. && ocular.y>0.30 {
   skin+=scene.blades[u32(bind.y)-4u]*smoothstep(0.30,1.,ocular.y);
 }
 // Negative back.w carries hind extension. Spread the lumbar bend across
 // the back and let the pelvis carry the upper haunch as the knee turns.
 if scene.back.w<0. && instance!=20u {
   let ids=vec4f(bind.xy,extra.xy);
   let weights=vec4f(1.-bind.z-extra.z-extra.w,bind.z,extra.zw);
   let pelvis=dot(select(vec4f(0.),weights,ids==vec4f(0.)),vec4f(1.));
   let ribs=dot(select(vec4f(0.),weights,ids==vec4f(1.)),vec4f(1.));
   let lumbar=at.xy-scene.back.xy;
   let loadRib=(pelvis+ribs)*smoothstep(-0.24,0.24,lumbar.x)-ribs;
   skin+=(scene.bone[1]-scene.bone[0])*(loadRib*smoothstep(-0.16,0.10,lumbar.y)*(-scene.back.w)*0.8);
 }
 // Only the overlap between shin and foot receives the midpoint correction.
 var hockPile=0.;
 if scene.throat.w>0. && instance!=20u {
   let ids=vec4f(bind.xy,extra.xy);
   let weights=vec4f(1.-bind.z-extra.z-extra.w,bind.z,extra.zw);
   for(var j=0u;j<2u;j++) {
     let foot=vec4f(8.+6.*f32(j));
     var a=dot(select(vec4f(0.),weights,ids==foot),vec4f(1.));
     var b=dot(select(vec4f(0.),weights,ids==foot-vec4f(1.)),vec4f(1.));
     let index=8u+6u*j;
     let turn=smoothstep(0.,0.65,-scene.bone[index][0].y);
     let leg=scene.throat.z;
     let broad=smoothstep(0.5,1.,scene.throat.x);
     let axis=scene.bone[index][0].xyz;
     let side=select(-1.,1.,j==1u);
     var thigh=dot(select(vec4f(0.),weights,ids==foot-vec4f(2.)),vec4f(1.));
     // Fade the transfer on the actual shin and instep weights.
     // Height alone cannot distinguish a raised shin from the haunch.
     if scene.back.w<0. && thigh>0. {
       let upper=smoothstep(-0.32,0.06,at.y-scene.back.z);
       let carry=upper*(-scene.back.w)*0.72*(1.-smoothstep(0.,0.5,a+b));
       skin+=(scene.bone[0]-scene.bone[index-2u])*(thigh*carry);
       thigh*=1.-carry;
     }
     if broad>0. && a+b+thigh>0. {
       // The foot fans out before it pitches down. Blend along the height
       // of the open fold, conserving the three bones' combined influence.
       let u=vec3f(restAt.x-min(attachment.x,0.)+scene.throat.w-0.14,
                   restAt.y-0.17,side*at.z-scene.throat.y-0.06)/vec3f(0.075,0.062,0.06);
       let fan=smoothstep(0.,0.3,side*axis.z)*(1.-smoothstep(0.4,0.9,-axis.x));
       let share=broad*fan*smoothstep(0.,1.,1.-dot(u,u));
       let lower=1.-smoothstep(0.14,0.20,at.y);
       let total=a+b+thigh;
       let da=(lower*total-a)*share;
       let db=(0.75*(1.-lower)*total-b)*share;
       skin+=(scene.bone[index]-scene.bone[index-2u])*da+
             (scene.bone[index-1u]-scene.bone[index-2u])*db;
       a+=da; b+=db;
       thigh=mix(thigh,0.25*(1.-lower)*total,share);
     }
     if (a+b)>0. && turn>0. && (leg<0.4 || scene.throat.x>0.) {
       // Only transfer existing thigh influence. Fade tiny foot weights
       // from diffusion and retain the inner edge as the leg turns over.
       let lateral=(abs(at.z)-scene.throat.y)/0.092;
       let inner=clamp(-lateral,0.,1.);
       let medial=inner*inner;
       let sweep=scene.throat.x*turn;
       // The inner crease is pinched only where all three bones pull.
       // On the outer side, fill the notch when the foot points back.
       // Use the original weights for both, before releasing the instep.
       let foldShare=4.*a*b;
       // Keep the crest over the shared fold. Lifting the shin side
       // equally would double the surface back as the toes turn rearward.
       // Preserve support on the outer rim that forms the heel silhouette.
       let rim=smoothstep(1./3.,2./3.,lateral);
       let shinShare=max(0.,b-thigh)*(1.-rim);
       let support=0.5*max(0.,-scene.bone[index][0].x)*(1.-medial)*(1.-shinShare);
       skin[3].y+=0.084*sweep*foldShare*(support-4.*thigh*medial);
       let release=sweep*(1.-medial)*(a+b)*a/(a+0.01);
       let moved=thigh*release;
       skin+=(scene.bone[index]-scene.bone[index-2u])*moved;
       // The short shin passes inside the thigh. Approximate compression
       // by sliding the skin back and out, fading before the toe joints.
       // Longer legs already clear the thigh along the skeletal arc.
       if leg<0.4 {
         let load=turn*(1.-smoothstep(0.14,0.30,at.x+scene.throat.w));
         let compact=1.-smoothstep(0.25,0.4,leg);
         let outward=1.-smoothstep(0.,0.25,leg);
         // Move neighbouring skin together instead of shearing the crest.
         // The lateral gradient tapers as the foot and shin take over.
         let lower=a+b;
         // The sole stays tilted even at rest. Holding the clearance offset
         // then stretches the thigh over the extended shin. Release it only
         // above the instep and forward of the heel, preserving the crease.
         let extended=smoothstep(0.55,0.90,-scene.bone[index][0].x);
         let upper=smoothstep(0.18,0.22,at.y)*smoothstep(-0.02,0.04,at.x+scene.throat.w);
         let clearance=outward*(1.-extended*upper);
         skin[3].z+=sign(at.z)*load*clearance*lower*(0.08+0.06*(1.-lower));
         // Draw the foot back, but let shin-dominant skin roll in place.
         // Share the relief with the thigh at the junction. Since
         // b² + lower*thigh <= lower, the pull cannot reverse direction.
         let relief=b*b+0.5*lower*thigh;
         skin[3].x-=load*compact*mix(0.025*lower,0.03*(lower-relief),outward);
         // Let the instep slide in the floor plane. Vertical transfer
         // would pull the thigh down with the toes and fold its surface.
         let slip=load*compact*smoothstep(0.,0.25,scene.throat.x)*(thigh-moved);
         if slip>0. {
           let slide=((scene.bone[index]-scene.bone[index-2u])*a+
                      (scene.bone[index-1u]-scene.bone[index-2u])*b)*slip;
           for(var col=0u;col<4u;col++) {
             skin[col]+=slide[col]*vec4f(1.,0.,1.,0.);
           }
         }
       }
       a+=moved;
     }
     if a*b>0. {
       let overlap=4.*a*b;
       skin+=scene.hock[j]*overlap;
       // The sole turns down during the swing. Follow each foot's
       // longitudinal axis and the same skin weights as its roots.
       hockPile=max(hockPile,overlap*turn);
     }
     if broad*turn*(a+b)>0. {
       // Compress only the crest above the moving ankle. The maximum
       // height gradient is 0.4, so this profile preserves vertical order.
       let ankle=vec4f(-scene.throat.w,0.13,side*scene.throat.y,1.);
       let offset=(skin*vec4f(at,1.)-scene.bone[index]*ankle).xy;
       let crest=smoothstep(0.018,0.078,offset.y)*(1.-smoothstep(0.04,0.14,abs(offset.x)));
       skin[3].y-=0.016*turn*broad*crest*(a+b);
     }
   }
 }
 // Spread flexion along the hip-shoulder chord. A quartic arc has
 // zero displacement and slope at both ends. Evaluate it at the root
 // so that the coat, its tangent and the underlying skin turn together.
 if scene.back.w>0. && instance!=20u {
   let ids=vec4f(bind.xy,extra.xy);
   let weights=vec4f(1.-bind.z-extra.z-extra.w,bind.z,extra.zw);
   let trunk=dot(select(vec4f(0.),weights,ids<=vec4f(2.)),vec4f(1.));
   let axis=scene.back.xy;
   let root=(skin*vec4f(at,1.)).xy;
   let u=clamp(dot(axis,root)+scene.back.z,0.,1.);
   let h=4.*u*(1.-u);
   // Taper before the lower rump. Carry more of the bend across
   // the upper pelvis and fade that share before the ribs.
   let amount=scene.back.w*trunk*smoothstep(0.64,0.83,p.y);
   if h*amount>0. {
     let normal=normalize(vec2f(-axis.y,axis.x));
     let gain=0.70;
     let span=0.25;
     let t=clamp((u-0.325)/span,0.,1.);
     let share=1.+gain*(1.-t*t*(3.-2.*t));
     let derivative=8.*h*(1.-2.*u)*share-(6.*gain/span)*h*h*t*(1.-t);
     let slope=amount*derivative*length(axis);
     let rot=mat2x2f(1.,slope,-slope,1.)*inverseSqrt(1.+slope*slope);
     for(var j=0u;j<3u;j++) {
       skin[j]=vec4f(rot*skin[j].xy,skin[j].zw);
     }
     skin[3]=vec4f(root+normal*(amount*h*h*share)-(skin*vec4f(at,0.)).xy,skin[3].zw);
   }
 }
 // A short, folded neck compresses the front of the chest during a rear.
 // Redistribute only ribcage and neck influence; do not displace the legs,
 // the rigid jaw, or the independent part of the dewlap.
 if scene.throat.w==0. && scene.throat.z>0. && instance!=20u {
   let height=at.y-scene.throat.y;
   let region=smoothstep(-0.27,-0.07,at.x-scene.throat.x)
       *(1.-smoothstep(0.08,0.27,abs(at.z)))
       *smoothstep(-0.72,-0.35,height)*(1.-smoothstep(-0.225,-0.15,height));
   let share=region*scene.throat.z;
   if share>0. {
     let ids=vec4f(bind.xy,extra.xy);
     let weights=vec4f(1.-bind.z-extra.z-extra.w,bind.z,extra.zw);
     let chest=max(0.,dot(select(vec4f(0.),weights,ids==vec4f(1.)),vec4f(1.))-fold.x);
     let neck=dot(select(vec4f(0.),weights,ids==vec4f(2.)),vec4f(1.));
     skin+=((scene.bone[3]-scene.bone[1])*chest+(scene.bone[3]-scene.bone[2])*neck)*share;
   }
 }
 if fold.x>0. && instance!=20u {
   // Replace the weighted chest rotation about the attachment with
   // translation. The same basis moves normals and the fur shafts.
   let dx=vec4f(1.,0.,0.,0.)-scene.bone[1][0];
   let dy=vec4f(0.,1.,0.,0.)-scene.bone[1][1];
   skin[0]+=dx*fold.x;
   skin[1]+=dy*fold.x;
   skin[3]-=dx*fold.y+dy*fold.z;
 }
 let head=smoothstep(0.78,1.24,p.y);
 let lag=vec3f(0.,0.,scene.motion.x*head*length(groom)*2.);
 let shaft=ocular.z == -3.;
 let root_y=select(select(p.y,ocular.y,ocular.z>=3.),ocular.x,shaft);
 let nasalT=min(1.,abs(ocular.x)/0.089);
 let nasalOpening=1.098+0.040*nasalT*(2.-nasalT);
 let ala=exp(-pow(abs(root_y-select(1.11,nasalOpening,ocular.z>=3.))/0.027,2.));
 let drive=mix(scene.sniff.y,scene.sniff.x,ala);
 let flex=select(0.,ocular.y*ocular.y*(scene.sniff.y-scene.sniff.z),shaft);
 let lid=abs(ocular.z-2.5)<0.01 || abs(ocular.z-2.6)<0.01;
 let t=scene.eyelids.x;
 let lidU=(p.x-0.863)/0.084;
 let upperPhase=upper_lid_phase(t,lidU);
 let closure=select(t,select(upperPhase,lower_lid_phase(t,lidU),twitch.y>0.),lid);
 let ocular_surface=abs(abs(ocular.z)-1.)<0.01 || ocular.z == -2.;
 let retract=select(0.,-sign(p.z)*0.002*scene.eyelids.y,ocular_surface);
 let offset=select(0.,ocular.y*closure*(1.-closure),lid)+retract;
 var contact=(1.-smoothstep(0.03,0.11,p.y))*smoothstep(0.30,0.90,-n.y)*scene.eyelids.z;
 if scene.throat.w>0. && contact>0. {
   let root=(skin*vec4f(at,1.)).y;
   // Measure lift relative to this follicle's resting height. At
   // either end of the action the seated compression is unchanged.
   contact*=1.-smoothstep(0.,0.08,root-at.y);
 }
 let jaw=smoothstep(0.60,0.85,p.x)*smoothstep(0.70,0.90,p.y)*(1.-smoothstep(1.10,1.18,p.y))*smoothstep(0.08,0.62,-n.y);
 var furOffset=groom-0.79*contact*n*dot(n,groom);
 if drawInstance>=24u && jaw>0. && length(furOffset)>0.00001 {
     let towardChest=normalize(vec3f(-0.88,-0.38,0.16*n.z));
     furOffset=length(furOffset)*normalize(mix(normalize(furOffset),towardChest,0.70*jaw));
 }
 // Lay cheek roots along the skin. World-space gravity bends the outer segment after skinning.
 var cheekWeight=0.;
 if drawInstance>=26u || standardJaw {
     cheekWeight=smoothstep(0.52,0.78,p.x)*(1.-smoothstep(1.02,1.20,p.x))
         *smoothstep(0.65,0.88,p.y)*(1.-smoothstep(1.12,1.26,p.y))*smoothstep(0.18,0.65,abs(n.z));
     if standardJaw {cheekWeight=0.;}
     if drawInstance>=31u || standardJaw {
         // Fade out before the muzzle and blend into the cheek without a seam.
         let lowerJaw=jaw*(1.-smoothstep(0.92,1.09,p.x));
         cheekWeight+=lowerJaw*(1.-cheekWeight);
     }
     let normal=n/max(length(n),0.0001);
     let comb=vec3f(-0.8,-0.25,0.);
     var surfaceFlow=comb-normal*dot(comb,normal);
     if drawInstance>=29u {
         // Two segments share twelve vertices and one stable root direction.
         let seed=hash_u32(vertexIndex/12u);
         let angle=(f32(seed >> 8u)/16777216.-0.5)*0.9;
         surfaceFlow=surfaceFlow*cos(angle)+cross(normal,surfaceFlow)*sin(angle);
     }
     let along=surfaceFlow+0.12*normal;
     furOffset=mix(furOffset,length(furOffset)*normalize(along),cheekWeight);
 }
 // Shorten the long trunk coat in summer; retain the plantar brush and face detail.
 let trunk=smoothstep(0.25,0.55,p.y)*(1.-smoothstep(0.53,0.91,p.x));
 var summerFraction=scene.molt.y;
 if scene.molt.x!=0. {
 // Same progression as moult_share in the texture baker. The ears and
 // feet whiten before the dorsal saddle. Spring has larger irregular patches.
 let cranial=smoothstep(0.52,0.79,p.x)*smoothstep(0.78,1.04,p.y);
 let saddle=smoothstep(0.56,1.17,p.y)*(1.-smoothstep(-0.18,0.60,p.x));
 let bodyRank=0.15+0.26*smoothstep(0.10,0.66,p.y)+0.43*saddle;
 let faceRank=0.31+0.42*smoothstep(0.76,1.06,p.x);
 let rank=select(mix(bodyRank,faceRank,cranial),0.22,ocular.z == -1.5 || ocular.z == -1.25);
 let spring=scene.molt.x>0.;
 let grain=(noise(p*6.)-0.5)*select(0.30,0.48,spring)+(noise(p*23.)-0.5)*0.16;
 let phase=abs(scene.molt.x);
 let advance=select(select(0.5,0.24,phase==2.),0.77,phase==3.);
 let edge=select(advance,1.-advance,spring);
 summerFraction=smoothstep(edge-0.115,edge+0.115,rank+grain);
 }
 let coatLength=1.-0.34*summerFraction*scene.coat.w*trunk;
 // Dense winter underfur follows the crown; the outer cheek coat hangs below it.
 let haired=select(0.,1.,dot(groom,groom)>1e-9 && !shaft && !lid);
 // Respect the tapered follicle mask at the cheek/lid junction when lifting the winter coat.
 let orbitalFade=select(1.,smoothstep(0.,0.012,length(groom)),ocular.z>=2. && abs(p.z)>0.09);
 let winter=scene.molt.w*(1.-summerFraction)*haired*orbitalFade;
 let crown=smoothstep(1.24,1.41,p.y)*(1.-smoothstep(1.49,1.60,p.y));
 // scene.loft: share of the detailed eyelids in this head. scene.molt.w:
 // share of the white winter coat. On that head the coat thins the cheek pile,
 // the mantle on the neck just behind the jaw, and the bib under the mandible.
 let sideCheek=smoothstep(0.055,0.13,abs(p.z))*(1.-smoothstep(1.04,1.27,p.y))*(1.-0.45*scene.loft);
 let field=smoothstep(0.52,0.73,p.x)*(1.-smoothstep(0.94,1.12,p.x))*smoothstep(0.84,1.01,p.y);
 let nap=winter*field*max(crown,sideCheek);
 let ear=select(0.,1.,ocular.z == -1.5);
 let anyEar=select(0.,1.,ocular.z == -1.5 || ocular.z == -1.25);
 let tailShare=mix(select(0.,1.,bind.x==18.),select(0.,1.,bind.y==18.),bind.z);
 // The lower haunch turns underneath the pelvis. Reduce pile here
 // before adding the comb map, leaving long fleece and feet intact.
 let haunch=(1.-smoothstep(-0.46,-0.13,p.x))*smoothstep(0.12,0.29,p.y)
     *(1.-smoothstep(0.64,0.98,p.y))*(1.-long_hair(p));
 let tuck=haunch*smoothstep(-0.25,0.65,-n.y);
 let torso=(1.-0.60*tuck)*(1.-0.88*tailShare)*(1.-smoothstep(0.54,0.89,p.x))*smoothstep(0.20,0.54,p.y)*(1.-smoothstep(1.00,1.30,p.y))
     *(1.-0.60*scene.loft*smoothstep(0.50,0.66,p.x)*smoothstep(0.92,1.02,p.y));
 let bib=smoothstep(0.48,0.78,p.x)*(1.-smoothstep(0.91,1.12,p.y))*smoothstep(0.45,0.72,p.y)
     *(1.-0.72*scene.loft*smoothstep(0.66,0.94,p.x)*smoothstep(0.78,0.97,p.y));
 let brisket=smoothstep(0.32,0.73,p.x)*(1.-smoothstep(0.83,1.08,p.y));
 let mantle=winter*max(torso,bib)*(1.-0.46*brisket);
 let lip=cos(6.2831853*ocular.x);
 let fringeWeight=abs(lip)*(0.86+0.14*lip);
 let earNap=winter*ear*(1.-0.76*smoothstep(0.14,0.45,ocular.y))*(0.24+0.76*fringeWeight);
 let region=select(mix(mix(3.,2.,bib),1.,field),0.,ear>0.);
 let uv=(vec2f(region,3.*clamp(select((p.y-0.32)/0.79,ocular.y,ear>0.),0.,1.))+0.5)/4.;
 let masks=textureSampleLevel(furMasks,combSampler,uv,0.).rgb;
 let encoded=textureSampleLevel(furVectorTex,combSampler,uv,0.);
 let xy=vec2f(encoded.r*encoded.a,encoded.g)*2.-1.;
 let normal=n/max(length(n),0.0001);
 let ventralChest=smoothstep(0.10,0.60,-normal.y)*(1.-smoothstep(0.72,0.94,p.y))*smoothstep(0.05,0.24,p.x)*(1.-smoothstep(0.78,0.96,p.x));
 let cheekDrop=(1.-smoothstep(1.08,1.30,p.y))*smoothstep(0.09,0.20,abs(p.z));
 let faceComb=vec3f(-0.86,-0.78*cheekDrop,0.55*tanh(p.z*12.));
 // Preserve the local comb where the broad winter cheek and crown
 // meet the shorter periocular coat. The same tangent guides the map and pile.
 let eyeDistance=length(vec2f((p.x-0.863)/0.128,(p.y-1.278)/0.102));
 let periocular=winter*(1.-anyEar)*(1.-smoothstep(0.56,1.40,eyeDistance))
     *smoothstep(0.075,0.15,abs(p.z));
 let headGuide=mix(vec3f(-1.,0.,0.),faceComb,winter*field);
 let rootedComb=groom/max(length(groom),0.00001);
 let guide=select(mix(headGuide,rootedComb,periocular),groom,anyEar>0.);
 let along=guide-normal*dot(guide,normal);
 let tangentOS=along/max(length(along),0.00001);
 let across=cross(normal,tangentOS);
 let down=across*select(-1.,1.,across.y<0.);
 let mapped=tangentOS*xy.x+down*xy.y+normal*sqrt(max(0.,1.-dot(xy,xy)));
 let coverage=winter*clamp(max(ear,max(field,max(torso,bib))),0.,1.);
 // The short, stiff basal fan follows the ear even when it is raised.
 let fleece=long_hair(p)*smoothstep(0.09,0.23,length(groom))*(1.-anyEar)*haired;
 let distal=haired*clamp(distal_fur(bind.x)*(1.-bind.z-extra.z-extra.w)+distal_fur(bind.y)*bind.z
     +distal_fur(extra.x)*extra.z+distal_fur(extra.y)*extra.w,0.,1.);
 // Keep the hair between the paws on the torso as the limbs move away.
 let torsoWeights=select(vec4f(0.),vec4f(1.-bind.z-extra.z-extra.w,bind.z,extra.zw),
     vec4f(bind.xy,extra.xy)<vec4f(1.5));
 let brisketFacing=max(-normal.y,normal.x*smoothstep(0.18,0.54,p.x));
 let underside=haired*dot(torsoWeights,vec4f(1.))*smoothstep(-0.10,0.54,brisketFacing)
     *(1.-smoothstep(0.88,1.09,p.y))*smoothstep(-0.86,-0.52,p.x);
 // Follow the neck past the last torso weights and fade before the lip.
 let throat=haired*(1.-distal)*(1.-anyEar)*smoothstep(0.40,0.63,p.x)
     *(1.-smoothstep(0.89,1.08,p.x))*smoothstep(0.60,0.81,p.y)
     *(1.-smoothstep(1.0,1.13,p.y))*smoothstep(-0.10,0.58,brisketFacing)
     *(1.-smoothstep(0.63,0.94,abs(normal.z)))*select(0.,1.,ocular.z==0. || ocular.z==3.);
 // Use the same root direction on all layers, including the plush shells.
 // A bent tip would otherwise light differently from its own undercoat.
 let rootAxis=safe_norm((skin*vec4f(groom,0.)).xyz);
 let axisLight=dot(rootAxis,key_direction());
 let shaftLight=0.60+0.27*sqrt(max(0.,1.-axisLight*axisLight));
 let pileLight=max(throat,select(0.,haired*hockPile,plantarBase || gravityCard || shell || winterTuft));
 // Settle the free ends of short lower brisket fur in bind space. The same root
 // must retain its length and taper as the paws uncover it.
 var chestTip=0.;
 if gravityCard && long_hair(p)<1. {
   chestTip=(1.-distal)*(1.-anyEar)*(1.-long_hair(p))
       *smoothstep(-0.35,-0.04,p.x)*(1.-smoothstep(0.39,0.65,p.x))
       *smoothstep(0.085,0.21,p.y)*(1.-smoothstep(0.43,0.68,p.y));
 }
 let gravity=(1.-0.60*chestTip)*(1.-0.86*distal)*(1.-max((0.78-0.40*winter)*tuck,0.78*tailShare))*mix(select(mix(0.7,masks.b,coverage)*(1.-0.74*ventralChest),0.06,ocular.z == -1.25),0.51-0.22*smoothstep(0.12,0.78,rootedComb.y),fleece);
 let mantleLay=normalize(vec3f(-0.9*torso-0.2-0.55*ventralChest,(-0.28-0.65*bib)*(1.-0.68*ventralChest),0.12*sign(p.z)));
 let earLay=normalize(vec3f(-0.2,0.97,0.16*sign(p.z))-0.45*n);
 let localLay=mantle*(1.-0.55*ventralChest)*0.055*mantleLay+earNap*0.022*earLay;
 let underfur=n*(mantle*(1.-0.55*ventralChest)*0.052+earNap*0.004);
 // Keep the undercoat close to the scalp between the ear attachments.
 let templeNap=winter*(1.-anyEar)*field*(1.-smoothstep(0.16,0.25,abs(p.y-1.27)))*smoothstep(0.06,0.17,abs(p.z));
 let crownLift=mix(0.025,0.006,(1.-anyEar)*(1.-smoothstep(0.045,0.145,abs(p.z))));
 // Keep the winter coat seated on the moving lip. At rest the lips
 // still carry their original cover; the lining revealed inside has no pile.
 let lipSeam=1.054-0.017*(1.-exp(-pow(abs(ocular.x)/0.046,2.)));
 let lipSurface=smoothstep(3.,4.,ocular.z)*(1.-smoothstep(0.095,0.135,abs(ocular.x)))
     *(1.-smoothstep(0.021,0.051,abs(ocular.y-lipSeam)));
 let lipCover=1.-0.91*lipSurface*smoothstep(0.,0.55,scene.mouth);
 let lift=lipCover*(underfur+n*(1.-0.65*periocular)*(0.011*templeNap)+n*(1.-0.65*periocular)*nap*select(1.,0.20,anyEar>0.)*(crownLift*crown+0.035*sideCheek));
 let lay=normalize(vec3f(-0.45,crown-0.95*sideCheek,0.8*sign(p.z)));
 if winterTuft || gravityCard {furOffset+=localLay+lift+select(1.,0.18,anyEar>0.)*nap*(0.022+0.020*sideCheek)*mix(lay-n*dot(lay,n),tangentOS,periocular);}
 // A plush face (scene.plush, the depth of the species' face coat in model units): the nested
 // samples of the winter head coat are drawn out from the skin of the forehead, the crown and
 // the cheeks to that depth, leaning with the lay of the hair. The coat thins to nothing at the
 // rims of the lids, so the eye lies in a hollow of it, and towards the nose and the lips.
 let plushRegion=scene.plush*(1.-anyEar)*haired*(1.-clamp(winter,0.,1.))
     *smoothstep(0.60,0.72,p.x)*smoothstep(0.93,1.02,p.y)
     *smoothstep(0.85,1.75,eyeDistance)*select(1.,0.,ocular.z>=2. && ocular.z<3.)
     *(1.-0.75*smoothstep(1.00,1.16,p.x))*(1.-smoothstep(3.,4.,ocular.z)*0.8);
 let plushOn=select(0.,1.,plushRegion>0.);
 // Restrict 3D winter tufts on pinnae to the basal fur cuff so free ear rims never feather coarsely.
 let outerEar=1.-smoothstep(-0.15,0.25,sin(6.2831853*ocular.x));
 let earBase=ear*(1.-smoothstep(0.02,0.20+0.18*outerEar,ocular.y));
 let tuftRegion=max(max(fleece,haired*tailShare),max(lipCover*winter*max(earBase,max(field,torso+ bib)),plushOn*plushRegion/max(scene.plush,0.00001)));
 if winterTuft {
   let comb=normalize(groom+vec3f(0.,1e-6,0.));
   furOffset=mix(0.58*furOffset,(0.006*n+comb*(0.008+0.010*(1.-ocular.y)))*(0.28+0.72*fringeWeight),earBase)*clamp(tuftRegion,0.,1.);
   furOffset=mix(furOffset,0.89*groom,fleece);
   if plushRegion>0. {
     let lean=groom-normal*dot(groom,normal);
     furOffset=plushRegion*(normal+0.45*lean/max(length(lean),0.00001));
   }
 }
 // Let the bib fall over the forelegs where it leaves the brisket.
 if fleece>0. && (gravityCard || winterTuft) {
   let bibWool=fleece*smoothstep(0.38,0.68,p.x)*(1.-smoothstep(0.88,1.12,p.y));
   furOffset.x*=1.-0.42*bibWool;
   furOffset.y-=0.27*bibWool*length(groom);
 }
 if gravityCard || winterTuft {
   let extent=length(furOffset)*masks.r;
   furOffset=mix(furOffset,extent*mapped,coverage*mix(0.78,0.22,ear));
   // The winter mantle sweeps back over the loin, then follows the
   // curved thigh toward the hock. Avoid a shelf behind the pelvis.
   let turn=winter*haunch*(1.-tailShare)*(1.-smoothstep(0.38,0.80,normal.y));
   let follow=0.55*groom+0.025*normal;
   furOffset=mix(furOffset,follow,0.72*turn);
   // Retain the tail comb instead of extending the back over its tip.
   furOffset=mix(furOffset,groom,haired*tailShare);
   // On small bodies a normal millimetre pile spans much of the haunch.
   // Turn the free end back onto the coat instead of growing a long skirt.
   let shortPile=1.-long_hair(p);
   let back=shortPile*(1.-anyEar)*(1.-distal)*(1.-tailShare)
       *(1.-smoothstep(0.34,0.66,p.x))*smoothstep(0.16,0.40,p.y);
   if chestTip>0. {
     let stride=select(6u,12u,drawInstance>=29u);
     let stagger=f32(hash_u32(vertexIndex/stride+739u)>>8u)/16777216.;
     furOffset*=1.-chestTip*(0.49+0.25*stagger);
   }
   if gravityCard && back>0. {
     let excess=smoothstep(0.105,0.29,length(groom)*coatLength);
     let down=1.-smoothstep(0.32,0.78,p.y);
     let settle=back*excess;
     furOffset*=1.-settle*(0.21+0.34*down);
     furOffset.y+=settle*down*0.19*length(furOffset);
   }
 }
 // A minority of longer, lighter guard hairs rise through the winter head coat.
 let headCoat=winter*(1.-anyEar)*smoothstep(0.65,0.82,p.x)*(1.-smoothstep(1.18,1.31,p.x))
     *smoothstep(1.03,1.18,p.y);
 var flyaway=0.;
 if gravityCard && headCoat>0. {
   let stride=select(6u,12u,drawInstance>=29u);
   let root=vertexIndex/stride;
   flyaway=headCoat*smoothstep(0.75,0.97,f32(hash_u32(root)>>8u)/16777216.);
   let drift=f32(hash_u32(root+911u)>>8u)/16777216.-0.5;
   furOffset+=flyaway*(0.026*normal+0.026*tangentOS+0.035*drift*across);
 }
 var cheekTip=0.;
 if gravityCard {
   let cheek=winter*outer_cheek(p,ocular);
   if cheek>0. {
     let cluster=noise(p*54.);
     let root=vertexIndex/select(6u,12u,drawInstance>=29u);
     let lengthSample=f32(hash_u32(root+533u)>>8u)/16777216.;
     cheekTip=cheek*smoothstep(0.58,0.96,lengthSample);
     furOffset*=1.+cheek*(0.55*(lengthSample-0.5)+0.42*(cluster-0.5));
     furOffset+=cheekTip*layer*(0.013*normal+0.010*(cluster-0.5)*across);
   }
 }
 // The lip has its own short groom. The winter cheek/bib card extensions and
 // their gravity would otherwise hang into the opening as the jaw rotates.
 if gravityCard && ocular.z>3. {
   let lipY=1.054-0.017*(1.-exp(-pow(abs(ocular.x)/0.046,2.)));
   let lipEdge=(1.-smoothstep(0.016,0.034,abs(ocular.y-lipY)))
       *(1.-smoothstep(0.09,0.12,abs(ocular.x)))*smoothstep(3.,4.,ocular.z);
   furOffset=mix(furOffset,groom,scene.lipDetail*lipEdge);
 }
 // The hair of a rex stands so dense that its ends make one even surface: the skin is drawn out most of
 // the way to them, and only the last of each hair shows by itself.
 let velvet=scene.paleEar.w*haired*(1.-distal)*(1.-anyEar)*smoothstep(1.0,2.0,eyeDistance)*select(0.,1.,ocular.z==0.)*select(1.,0.,shaft);
 let position=at+velvet*0.72*coatLength*groom*(1.-layer)+select(vec3f(0.),lift,plantarBase || gravityCard || winterTuft)+vec3f(0.,0.,offset)+vec3f(0.018,0.038,0.)*flex+twitch*select(drive,closure,lid)+coatLength*(furOffset*layer+lag*layer*layer);
 var coatColor=c;
 if (scene.coat.x+scene.coat.y)>0. && instance<18u && (length(groom)>0. || ocular.z==2.5) {
 // Where the pale of the underside begins is the species' own (the fourth number of the pattern block, a float in its bits).
 let paleFrom=bitcast<f32>(scene.pattern.w);
 let ventral=smoothstep(paleFrom,max(0.80,paleFrom+0.2),-n.y);
 let limb=1.-smoothstep(0.25*scene.brown[2].w,0.62*scene.brown[2].w,p.y);
 let tail=max(select(0.,1.-bind.z,bind.x==18.),select(0.,bind.z,bind.y==18.));
 // On the head and the front of the chest only skin that faces straight down is pale: the cheek
 // and the breast of a summer hare are coloured, the lips, the chin and the underside of the jaw are not.
 let fore=smoothstep(0.52,0.70,p.x);
 let face=smoothstep(0.62,0.74,p.x)*smoothstep(0.90,1.00,p.y)*(1.-anyEar);
 let under=mix(ventral,smoothstep(0.60,0.95,-n.y),fore)*(1.-(1.-scene.paleBreast)*smoothstep(0.16,0.44,p.x)*(1.-face));
 let chin=face*smoothstep(1.12,1.22,p.x)*(1.-smoothstep(1.04,1.09,p.y));
 // A white strip runs up one margin of the ear, just inside the rim, and stops short of the black tip.
 let margin=ear*smoothstep(0.88,0.98,cos(6.2831853*ocular.x))*(1.-smoothstep(0.62,0.80,ocular.y));
 // The colours of the brown coat are the species' own (scene.brown: back, flank, limb, cheek,
 // muzzle, eye ring), and so is how far its underside is left white (the fourth number).
 // The pad of the nose keeps its own colour, also where its folds face down.
 let pad=scene.nose.w*face*smoothstep(1.16,1.20,p.x)*exp(-pow(p.z/0.045,2.))*smoothstep(1.09,1.11,p.y)*(1.-smoothstep(1.155,1.185,p.y));
 let pale=scene.brown[0].w*(1.-pad)*max(margin*scene.paleEar.x,(1.-anyEar)*max(tail,max(chin,under*max(fore,1.-limb))));
 // Zones of the summer face, read off a profile and a front photograph: a tawny muzzle, greyer
 // cheeks, a cream ring round the eye that is narrow towards the nose and broad behind.
 let aside=smoothstep(0.06,0.14,abs(p.z));
 let muzzle=face*smoothstep(1.08,1.26,p.x)*smoothstep(1.03,1.10,p.y);
 let cheek=face*aside*(1.-smoothstep(1.02,1.14,p.x))*(1.-smoothstep(1.12,1.24,p.y));
 let reach=0.40-0.05*(p.x-0.863)/(0.128*max(eyeDistance,0.01));
 // Feather the natural cream marking into the cheek at full-body scale.
 let ring=0.76*face*aside*(1.-smoothstep(reach-0.13,reach+0.16,eyeDistance));
 // Summer brown as a share of white fur in the same light; greyer down the flank and thigh.
 let flank=1.-smoothstep(0.70,0.98,p.y);
 // A patch on the side of the neck and over the shoulder, behind the cheek and above the foreleg:
 // its colour rides in the fourth numbers of the flank, the cheek and the muzzle, its share in that of the eye ring.
 let shoulder=scene.brown[5].w*(1.-anyEar)*smoothstep(-0.10,0.45,p.x)*(1.-smoothstep(0.72,0.88,p.x))*smoothstep(0.50,0.62,p.y)*(1.-smoothstep(0.95,1.12,p.y))*smoothstep(0.05,0.15,abs(p.z));
 let body=mix(mix(mix(scene.brown[0].rgb,scene.brown[1].rgb,flank),vec3f(scene.brown[1].w,scene.brown[3].w,scene.brown[4].w),shoulder),scene.brown[2].rgb,limb);
 // The pad of the nose and, round it, the front of the muzzle with the lips: a pika's nose is a gray
 // pad in a pale muzzle (scene.nose, scene.lip: the colour, and in the fourth number how far it shows).
 let lips=scene.lip.w*face*smoothstep(1.12,1.18,p.x)*(1.-smoothstep(1.15,1.20,p.y));
 let brown=mix(mix(mix(mix(mix(body,scene.brown[3].rgb,cheek),scene.brown[4].rgb,muzzle),scene.brown[5].rgb,ring),scene.lip.rgb,lips),scene.nose.rgb,pad);
 // The gray summer coat, read off a profile photograph as shares of the white fur beside it: a
 // blue-gray back, flank and thigh, a tan head that browns towards the nose, and white kept
 // on the lower legs and feet, the breast, the belly and the tail.
 let grayShare=scene.coat.y/(scene.coat.x+scene.coat.y);
 let breast=(1.-face)*smoothstep(0.42,0.58,p.x)*smoothstep(0.15,0.55,n.x);
 // The buff summer coat, read off a profile photograph as shares of the white foot: a
 // yellow-gray back, a grayer flank and thigh, a buff breast and neck, a tan head, white feet.
 let buffShare=min(scene.buff/max(scene.coat.x,1e-4),1.);
 let collar=(1.-face)*smoothstep(0.42,0.58,p.x)*smoothstep(-0.2,0.4,n.x);
 let buffBody=mix(mix(vec3f(0.52,0.48,0.40),vec3f(0.44,0.42,0.36),flank),vec3f(0.80,0.68,0.48),collar);
 let buffCoat=mix(mix(buffBody,vec3f(0.66,0.58,0.44),face),vec3f(0.94,0.88,0.80),ring);
 let foot=1.-smoothstep(0.16,0.30,p.y);
 // The inside of the ear within the furred cuff and margin is translucent concha skin.
 let earCuff=smoothstep(0.10,0.28,ocular.y)*(1.-smoothstep(0.82,0.96,ocular.y))*(1.-smoothstep(0.65,0.88,abs(cos(6.2831853*ocular.x))));
 let lumen=ear*earCuff*smoothstep(0.14,0.55,sin(6.2831853*ocular.x));
 let tan=mix(vec3f(0.58,0.56,0.54),vec3f(0.53,0.48,0.40),smoothstep(1.0,1.2,p.x));
 let gray=mix(mix(vec3f(0.60,0.60,0.70),tan,face),vec3f(0.94,0.88,0.80),ring);
 // What a named variety adds: a mask from the nose, the ears, and the inside of the ears.
 let muzzleDistance=length(vec3f(p.x-1.20,p.y-1.12,0.8*p.z))+0.05*(noise(p*17.)-0.5);
 let maskReach=scene.points[7].w;
 // A small mark ends in a line, a mask over the whole face fades out.
 let soft=smoothstep(0.20,0.40,maskReach);
 let mask=scene.points[2].w*face*(1.-smoothstep((0.85-0.20*soft)*maskReach,(1.12+0.18*soft)*maskReach,muzzleDistance));
 let masked=mix(mix(mix(brown,scene.points[2].rgb,mask),scene.points[1].rgb,scene.points[1].w*anyEar),scene.points[4].rgb,scene.points[4].w*lumen);
 let shade=mix(mix(masked,buffCoat,buffShare),gray,grayShare);
 // The ear stays white above its tan base; its black tip is in the base colour.
 let white=max(max(pale,grayShare*max(ear*smoothstep(0.10,0.30,ocular.y),(1.-anyEar)*max(limb,breast))),(1.-grayShare)*buffShare*max(lumen,(1.-anyEar)*foot));
 // The shares of the brown and the gray coat are those of the coat that is worn, winter or summer (a pika
 // is brown all year); only in a molt do the patches of the other season take the colour away.
 let dyed=select(1.,mix(summerFraction,1.,scene.winter.w*scene.coat.x/max(1e-6,scene.coat.x+scene.coat.y)),scene.molt.x!=0.);
 // The winter coat of a species that grays (scene.winter.w): the colour gives way to the gray of its own
 // brightness, and the coat behind the shoulder and above the legs takes the tint of the underfur (scene.winter.rgb).
 let wintry=scene.winter.w*(1.-summerFraction);
 let worn=mix(shade,vec3f(dot(shade,vec3f(0.299,0.587,0.114))),wintry)*mix(vec3f(1.),scene.winter.rgb,wintry*(1.-fore)*(1.-limb)*(1.-anyEar));
 // The underside in its own colour, the nape behind the ears, the line between flank and belly, and the tail.
 var varied=mix(worn,mix(scene.points[0].rgb,vec3f(1.),clamp((white-pale)/max(white,1e-4),0.,1.)),white);
 let nape=scene.points[5].w*(1.-anyEar)*smoothstep(0.40,0.50,p.x)*(1.-smoothstep(0.62,0.72,p.x))*smoothstep(1.02,1.12,p.y)*(1.-smoothstep(0.05,0.13,abs(p.z)));
 let border=scene.points[8].x*(1.-anyEar)*(1.-tail)*clamp(4.*pale*(1.-pale),0.,1.);
 varied=mix(varied,scene.points[5].rgb,max(nape,border));
 varied=mix(varied,scene.points[3].rgb,scene.points[3].w*tail*smoothstep(-0.55,0.05,n.y));
 coatColor*=mix(vec3f(1.),varied,dyed*(scene.coat.x+scene.coat.y));
 }
 // The bare skin of the nose between and round the nostrils takes the colour of the pad too.
 if (scene.coat.x+scene.coat.y)>0. && instance<18u && length(groom)==0. && ocular.z!=2.5 {
 let bare=scene.nose.w*smoothstep(1.12,1.16,p.x)*exp(-pow(p.z/0.05,2.))*smoothstep(1.08,1.10,p.y)*(1.-smoothstep(1.16,1.19,p.y));
 coatColor=mix(coatColor,0.87*scene.nose.rgb,bare*select(1.,mix(summerFraction,1.,scene.winter.w*scene.coat.x/max(1e-6,scene.coat.x+scene.coat.y)),scene.molt.x!=0.)*(scene.coat.x+scene.coat.y));
 }
 if ocular.z == -1.25 {
   // Lighten individual long shafts, not the skin beneath their roots.
   let fan=select(0.,smoothstep(0.044,0.096,length(groom))*smoothstep(0.,0.4,tip),instance==17u);
   coatColor=mix(coatColor,vec3f(0.86,0.83,0.77),mix(ocular.x,1.,fan));
 }
 if scene.coat.z>0. && instance<18u {
 if shaft {
 // White vibrissae are one documented variant of the blue winter morph.
 coatColor=mix(coatColor,vec3f(0.90,0.89,0.86),scene.coat.z);
 } else if length(groom)>0. || ocular.z==2.5 {
 let footSide=1.-smoothstep(0.12,0.16,abs(abs(p.z)-0.33));
 let hind=footSide*(1.-smoothstep(0.24,0.32,p.x))*(1.-smoothstep(0.13,0.20,p.y));
 let belly=smoothstep(0.15,0.9,-n.y)*(1.-smoothstep(0.80,1.0,p.x));
 let forehead=smoothstep(0.89,1.02,p.x)*smoothstep(1.09,1.19,p.y)*(1.-smoothstep(0.055,0.14,abs(p.z)));
 let blue=mix(vec3f(0.65,0.69,0.74),vec3f(0.94,0.93,0.90),belly);
 let ground=mix(blue,vec3f(0.62,0.35,0.20),forehead);
 let toeA=(bind.x>=19. && bind.x<=22.) || (bind.x>=28. && bind.x<=31.);
 let toeB=(bind.y>=19. && bind.y<=22.) || (bind.y>=28. && bind.y<=31.);
 let between=select(0.,smoothstep(0.20,0.48,bind.z),toeA && toeB && abs(bind.x-bind.y)==1.);
 coatColor*=mix(vec3f(1.),mix(ground,mix(vec3f(1.),vec3f(0.64,0.37,0.23),between),hind),scene.coat.z);
 }
 }
 if instance<18u && (length(groom)>0. || ocular.z==2.5) {
 if scene.molt.z>0. {
 let rump=1.-smoothstep(-0.85,-0.28,p.x);
 // Pigmented dorsal fur continues over the paws up to the claws.
 let dark=mix(vec3f(0.20,0.15,0.11),vec3f(0.23,0.165,0.12),rump);
 // The inside of the ear is paler skin within the furred cuff and margin, with basal head coat transitioning cleanly.
 let earCuff=smoothstep(0.10,0.28,ocular.y)*(1.-smoothstep(0.82,0.96,ocular.y))*(1.-smoothstep(0.65,0.88,abs(cos(6.2831853*ocular.x))));
 let lumen=select(0.,1.,ocular.z == -1.5)*earCuff*smoothstep(0.14,0.55,sin(6.2831853*ocular.x));
 coatColor=mix(coatColor,c*mix(dark,vec3f(0.80),lumen),scene.molt.z);
 }
 let summerWeight=scene.summerColor.w*summerFraction;
 let winterWeight=scene.winterColor.w*(1.-summerFraction);
 coatColor=coatColor*(1.-summerWeight-winterWeight)+c*(summerWeight*scene.summerColor.rgb+winterWeight*scene.winterColor.rgb);
 // Long hair holds its pigment thinly: a mane is paler than the face.
 if scene.paleEar.z>0. && !shaft && anyEar<0.5 {
   coatColor=mix(coatColor,c*vec3f(1.,0.93,0.83),(0.10+0.24*dot(coatColor,vec3f(0.299,0.587,0.114)))*scene.paleEar.z*smoothstep(0.08,0.50,mane_region(p)));
 }
 if scene.points[8].y>0. && scene.broken.y==0u && !shaft && anyEar<0.5 {
   let onTail=max(select(0.,1.-bind.z,bind.x==18.),select(0.,bind.z,bind.y==18.));
   coatColor=mix(coatColor,c*WHITE_HAIR,dutch_white(scene.points[8].y,p)*(1.-onTail));
 }
 if scene.broken.y!=0u && !shaft && anyEar<0.5 {
   let onTail=max(select(0.,1.-bind.z,bind.x==18.),select(0.,bind.z,bind.y==18.));
   coatColor=mix(c*WHITE_HAIR,coatColor,broken_colour(scene.broken.x,p,onTail));
 }
 if scene.pattern.y!=0u {
 let h=hash_u32(scene.pattern.x);
 let offset=vec3f(f32(h&1023u),f32((h>>10u)&1023u),f32(h>>20u))*0.125;
 let field=noise(p*3.2+offset)+0.12*noise(p*9.+offset);
 let patchMask=smoothstep(0.53,0.60,field);
 coatColor=mix(coatColor,c*vec3f(0.24,0.14,0.10),patchMask);
 }
 if (scene.blaze.w==1. || scene.blaze.w==3.) && !shaft {
   let mask=local_mark(p,ocular);
   coatColor=mix(coatColor,c*select(WHITE_HAIR,vec3f(0.18,0.15,0.16),mask<0.),abs(mask));
 }
 let onTail=max(select(0.,1.-bind.z,bind.x==18.),select(0.,bind.z,bind.y==18.));
 if scene.blaze.w>=2. && !shaft && anyEar<0.5 && onTail<0.5 {
   let mask=coat_layout(p);
   coatColor=mix(coatColor,c*select(WHITE_HAIR,vec3f(0.18,0.15,0.16),mask<0.),abs(mask));
 }
 }
 var posed=position;
 // Light the fleece across the haunch instead of tracing the thigh underneath it.
 var oralNormal=mix(n,rootedComb,select(0.,0.82*fleece,gravityCard || winterTuft));
 if scene.lipDetail>0. && (ocular.z>=3. || ocular.z == -5.) {
    let seam=lipSeam;
    let front=smoothstep(0.94,1.12,p.x);
    let side=smoothstep(0.039,0.098,abs(ocular.x));
    // Keep the floor on the jaw up to the corner. Spreading the hinge above
    // and below the slit pins the lower margin to the cheek before it turns.
    let hingeWidth=0.004+0.003*side*scene.mouth;
    let lower=select((1.-smoothstep(seam-hingeWidth,seam+hingeWidth,ocular.y))*front,1.,ocular.z == -5.);
    // A rounded lower margin descends most at the midline and progressively
    // less toward each commissure. The incisors stay rigid on the jaw.
    let span=abs(ocular.x)/0.089;
    let corner=select(exp(-span*span),1.,ocular.z == -5.);
    let angle=-0.21*scene.mouth*lower*scene.lipDetail*(0.07+0.93*corner);
    let arm=position.xy-vec2f(0.89,1.17);
    posed=vec3f(vec2f(0.89,1.17)+vec2f(cos(angle)*arm.x-sin(angle)*arm.y,sin(angle)*arm.x+cos(angle)*arm.y),position.z);
    oralNormal=vec3f(cos(angle)*n.x-sin(angle)*n.y,sin(angle)*n.x+cos(angle)*n.y,n.z);
    if ocular.z != -5. {
       let rim=exp(-pow(abs(ocular.y-seam)/0.031,2.)-pow(abs(ocular.x)/0.084,4.))*front*scene.lipDetail;
       posed.y+=rim*mix(0.0085*(2.*lower-1.),0.020*(1.-lower),scene.mouth);
       if scene.stem!=0u {
          // The study stem enters from +Z. Its contact lifts only the upper lip on that side.
          let contact=smoothstep(0.,0.024,ocular.x)*(1.-smoothstep(0.05,0.10,ocular.x));
          let holding=1.-smoothstep(0.15,0.55,scene.mouth);
          posed.y+=0.018*rim*(1.-lower)*contact*holding;
       }
    }
 }
 var world=skin*vec4f(posed,1.);
 if instance!=20u { world+=scene.dewlap*fold.x; }
 if gravityCard || winterTuft {
     let worldHair=skin*vec4f(coatLength*furOffset,0.);
     world.y-=gravity*length(worldHair.xyz)*layer*layer;
 }
 if fleece>0. && layer>0. && (shell || instance==17u || winterTuft) {
     let follow=mix(scene.drift[0].xyz,scene.drift[1].xyz,smoothstep(-0.38,0.42,p.x));
     let free=fleece*(1.-distal)*(1.-tailShare)*smoothstep(0.42,0.75,p.y);
     let bend=follow-rootAxis*dot(rootAxis,follow);
     world=vec4f(world.xyz+bend*(free*layer*layer*coatLength*length(groom)),world.w);
 }
 // Keep crouched lower-chest/plantar shells and cards above the support plane.
 // Long side fibers can reach the floor from above the wrist.
 if scene.eyelids.z>0.5 && (((shell || instance==17u) && p.y<0.52) ||
     ((gravityCard || winterTuft) && fleece>0.)) {
     world.y=max(0.002,world.y);
 } else if scene.throat.w>0. && scene.eyelids.z>0.5 && (shell || instance==17u || winterTuft) {
     // Standing coat coordinates cannot predict which flank hairs
     // touch down. Blend into floor contact during the leg sweep.
     let down=smoothstep(0.,1.,1.-scene.bone[8][0].x);
     world.y=mix(world.y,max(0.002,world.y),down);
 }
 let corner=vertexIndex%6u;
 let cardSide=select(-1.,1.,corner==2u || corner==3u || corner==5u);
 // Narrow the visible card about its centerline across the underside of the jaw.
 let side=cardSide/select(1.,mix(1.,0.45,jaw),drawInstance==23u)*(1.+1.8*flyaway+0.9*cheekTip*layer);
 var tangent=(skin*vec4f(coatLength*furOffset,0.)).xyz;
 if gravityCard { tangent.y-=2.*gravity*length(tangent)*layer; }
 if drawInstance==30u {coatColor=mix(vec3f(0.,0.,1.),vec3f(1.,0.,0.),cheekWeight);}
 var clip=scene.camera*world;
 if ocular.z == -7. && scene.stem==0u {clip=vec4f(2.,2.,2.,1.); }
 let surfaceSide=select(4.,4.+clamp(tuftRegion,0.,1.)*mix(masks.g,1.,plushOn),winterTuft);
 return V(clip,safe_norm((skin*vec4f(oralNormal,0.)).xyz),coatColor,p,layer,select(instance,35u,winterTuft),ocular,world.xyz,select(groom,furOffset,drawInstance>=24u),select(surfaceSide,side,drawInstance>=22u && drawInstance<=32u),select(0u,1u+drawInstance-min(drawInstance,26u),drawInstance>=25u),tangent,vec4f(select(1.,n.y,plantarBase),select(vec2f(0.),vec2f(distal,max(underside,throat)),plantarBase),pileLight),shaftLight,summerFraction,chestTip);
}
// Integer avalanche from UNAvatar's MIT Compute Fur Cards shader.
fn hash_u32(input:u32)->u32 {var x=input;x=x^(x>>16u);x*=2146121005u;x=x^(x>>15u);x*=2246822507u;return x^(x>>16u);}
fn cell(p:vec3i)->f32 {return f32(hash_u32((bitcast<u32>(p.x)*73856093u) ^ (bitcast<u32>(p.y)*19349663u) ^ (bitcast<u32>(p.z)*83492791u))>>8u)/16777216.;}
fn noise(p:vec3f)->f32 {let i=vec3i(floor(p));let t=smoothstep(vec3f(0.),vec3f(1.),fract(p));
 return mix(mix(mix(cell(i),cell(i+vec3i(1,0,0)),t.x),mix(cell(i+vec3i(0,1,0)),cell(i+vec3i(1,1,0)),t.x),t.y),
 mix(mix(cell(i+vec3i(0,0,1)),cell(i+vec3i(1,0,1)),t.x),mix(cell(i+vec3i(0,1,1)),cell(i+vec3i(1,1,1)),t.x),t.y),t.z);}
fn key_direction()->vec3f {
 let baseKey=vec3f(0.45,0.85,0.59);
 let cs=cos(scene.keyAngle);
 let sn=sin(scene.keyAngle);
 return normalize(vec3f(cs*baseKey.x+sn*baseKey.z,baseKey.y,cs*baseKey.z-sn*baseKey.x));
}
// Approximate the hare upper free margin in the same orbital coordinates as the iris.
// A ray from the recessed pigment toward the key samples the rim at a shifted x.
fn lid_seam(u:f32)->f32 {
 let x=clamp(u/0.82,-1.,1.);
 return -0.14*(1.-x*x)-scene.loft*x*(0.20+0.13*x)*(0.55+0.45*x*x);
}
fn upper_lid_visibility(uv:vec2f, right:vec3f, up:vec3f, outward:vec3f)->f32 {
 let key=key_direction();
 let depth=0.14;
 let incidence=max(0.35,dot(key,outward));
 let sample=uv*0.85+depth*vec2f(dot(key,right),dot(key,up))/incidence;
 let x=clamp(sample.x/0.82,-1.,1.);
 let arc=sqrt(max(0.,1.-x*x));
 let radius=0.82-0.065*arc-0.21*max(-x,0.)*arc;
 let open=radius*arc*(0.99-0.13*arc)*(1.-0.35*pow(max(x,0.),4.))
          -0.20*x-0.13*x*x+(0.045-0.12*x)*arc*arc;
 let seam=lid_seam(sample.x);
 let t=scene.eyelids.x;
 let phase=upper_lid_phase(t,sample.x);
 let clearance=mix(open,seam,phase)-sample.y;
 let penumbra=smoothstep(-0.10,0.12,clearance);
 return 1.-0.57*scene.loft*(1.-penumbra)*smoothstep(0.,0.4,dot(key,outward));
}
// Refract into a recessed iris plane in head-local coordinates. Reflect
// the studio's fixed area light off the curved anterior corneal surface.
fn eye_color(i:V,uv:vec2f,side:f32)->vec3f {
 let skull=scene.bone[3];
 let plane=normalize((skull*vec4f(normalize(vec3f(0.78,0.12,side)),0.)).xyz);
 let right=normalize((skull*vec4f(normalize(vec3f(1.,0.,-side*0.78)),0.)).xyz);
 let up=normalize(cross(plane,right))*side;
 let normal=normalize(plane+0.72*uv.x*right+0.72*uv.y*up);
 let view=normalize(scene.motion.yzw-i.world);
 let ray=refract(-view,normal,1./1.376);
 let travel=(0.11+0.10*max(0.,1.-dot(uv,uv)))/max(0.28,-dot(ray,plane));
 let iris=uv+travel*vec2f(dot(ray,right),dot(ray,up));
 let r=length(iris);
 // Circular coordinates keep the pigment continuous across the angular seam.
 let radial=iris/max(r,0.001);
 let sector=noise(vec3f(radial*7.,r*2.1));
 let warp=radial+0.038*vec2f(-radial.y,radial.x)*sin(9.*r+6.*sector);
 let strands=noise(vec3f(warp*49.,r*5.));
 let collar=0.61+0.075*(sector-0.5);
 let relief=exp(-pow((r-collar)/0.051,2.));
 let gold=scene.sniff.w;
 let dark=mix(vec3f(0.145,0.083,0.043),vec3f(0.21,0.16,0.045),gold);
 let light=mix(vec3f(0.43,0.29,0.15),vec3f(0.60,0.47,0.13),gold);
 let grain=clamp(0.54*sector+0.44*strands+0.14*relief,0.,1.);
 let bronze=mix(mix(dark,light,grain)*scene.eyelids.w,scene.points[6].rgb*(0.62+0.76*grain),scene.points[6].w);
 let pigment=mix(scene.points[7].rgb,bronze,smoothstep(0.466,0.496,r))
              *(1.-0.44*smoothstep(0.79,1.03,r));
 let reflected=reflect(-view,normal);
 let cs=cos(scene.panelAngle);let sn=sin(scene.panelAngle);
 let lamp=normalize(vec3f(0.54*cs+0.55*sn,0.70,0.55*cs-0.54*sn));
 let horizontal=normalize(cross(vec3f(0.,1.,0.),lamp));let vertical=cross(lamp,horizontal);
 let window=vec2f(dot(reflected,horizontal),dot(reflected,vertical))/max(0.01,dot(reflected,lamp));
 let panel=(1.-smoothstep(0.25,0.29,abs(window.x)))*(1.-smoothstep(0.17,0.21,abs(window.y)))*step(0.,dot(reflected,lamp));
 let fresnel=0.035+0.965*pow(1.-clamp(dot(view,normal),0.,1.),5.);
 let sky=mix(vec3f(0.06,0.05,0.04),vec3f(0.81,0.88,0.96),smoothstep(-0.10,0.45,reflected.y));
 return upper_lid_visibility(uv,right,up,plane)*pigment*(1.-fresnel)+fresnel*(sky+vec3f(12.,11.7,11.4)*select(panel,0.,scene.omitEyePanel!=0u));
}
fn surface_output(color:vec3f, n:vec3f, coverage:f32)->vec4f {
 return vec4f(select(color, n*0.5+0.5, scene.showNormals!=0u),coverage);
}
// Same two gathering phases as coat::groom_off_ground. The widest part is
// where neighbouring shafts converge, not where the moving tips happen to be.
fn lock_core(q:vec3f)->f32 {
 let u=48.*q.x+15.*q.y+1.6*sin(17.*q.z+9.*q.x);
 let v=53.*q.y-31.*abs(q.z)+1.4*sin(13.*q.x-8.*q.y);
 return 0.5+0.25*(cos(u)+cos(v));
}
fn shade(i:V, weighted:bool)->vec4f {
 // Rest-space section coordinates follow the rolled surface even where its
 // two lips lie close in world space. Vary the comb smoothly along each lip.
 let section=6.2831853*i.eye.x;
 let lateral=cos(section);
 let height=i.eye.y;
 let p=vec3f(i.point.x-0.72,i.point.y-1.5,abs(i.point.z)-0.20);
 // Sample both fixed directions and blend their intensities. Rotating
 // coordinates by the local comb here would stretch noise across the bowl.
 let bank=smoothstep(-0.27,0.27,lateral);
 let coords=vec3f(p.x-0.53*p.y,p.y*0.32,p.z-0.26*p.y);
 let opposite=vec3f(p.x+0.39*p.y,p.y*0.32,p.z-0.12*p.y);
 let grainWidth=length(fwidth(coords*430.))+length(fwidth(opposite*430.));
 // A lining card seen end-on can project to less than a pixel. Let
 // the underlying nap carry its colour instead of drawing an opaque dot.
 let layerPixel=fwidth(i.layer);
 let roundEar=abs(i.eye.z+1.25)<0.01;
 let strandPoint=vec3f(i.point.x*95.,i.point.y*120.,(i.point.z-0.15*sign(i.point.z)*i.point.x)*260.);
 let lidPixel=max(length(dpdx(i.point*vec3f(175.,780.,140.))),length(dpdy(i.point*vec3f(175.,780.,140.))));
 let strandPixel=max(length(dpdx(strandPoint)),length(dpdy(strandPoint)));

 let travel=length(vec2f(i.eye.x,i.point.x-1.41));
 let napCoord=vec3f((i.eye.y+0.25*travel)*2600.,i.eye.x*155.,i.point.x*165.);
 let napWidth=max(length(dpdx(napCoord)),length(dpdy(napCoord)));
 // Mid-length fibers wrap around the convex pad and descend towards the cheek.
 let padDistance=length(vec2f(i.eye.x,max(0.,1.15-i.point.x)));
 let cheekCoord=vec3f((i.eye.y+0.24*padDistance+0.30*padDistance*padDistance)*1350.,i.eye.x*76.,i.point.x*85.);
 let cheekWidth=max(length(dpdx(cheekCoord)),length(dpdy(cheekCoord)));
 // Along and across the lay of the guard hairs on the trunk.
 let guardAcross=i.point.y-(0.25+0.28*smoothstep(0.09,0.28,abs(i.point.z)))*i.point.x+0.010*noise(i.point*21.);
 let guardLay=vec3f(guardAcross*330.,(i.point.x+0.4*i.point.y)*34.,(abs(i.point.z)+0.15*i.point.x)*180.);
 let guardWidth=max(length(dpdx(guardLay)),length(dpdy(guardLay)));
 let plushShare=clamp(scene.plush/0.016,0.,1.);
 var plushTuft=0.;
 var tuftAlpha=1.;
 var veil=0.;
 var core=0.5;
 if weighted && max(scene.wool,scene.paleEar.z)>0. && (i.mode==35u || i.softEdge!=0u) {
   veil=long_hair(i.point)*smoothstep(0.11,0.24,length(i.flow))
       *smoothstep(0.45,0.73,i.point.y)*smoothstep(0.24,0.78,i.layer);
   if veil>0. { core=lock_core(i.point); }
 }
 if i.mode==35u {
   // Nested fur samples thin towards their tips. The noise volume lies in
   // rest space and follows the local comb, including the two auricular lips.
   let dir=normalize(i.flow+vec3f(0.,1e-6,0.));
   let samplePoint=i.point-dir*i.layer*0.022;
   plushTuft=noise(samplePoint*130.)*0.40+noise(samplePoint*420.)*0.60;
   let wool=long_hair(i.point)*smoothstep(0.09,0.23,length(i.flow));
   let outer=wool>0. && i.layer>0.5;
   if weighted!=outer || i.cardSide<=4.01 {discard;}
   let density=plushTuft-(0.31+0.46*i.layer-0.075*wool+0.12*(5.-i.cardSide));
   if outer {
     // Keep a soft continuous shoulder behind the more transparent guard hairs.
     tuftAlpha=smoothstep(-0.16-0.10*veil,0.16,density+veil*0.13*(core-0.4))
         *mix(0.82,0.12,smoothstep(0.5,1.,i.layer));
   } else if density<0. {discard;}
   else if i.layer>0.5 && scene.molt.w>0. {
     // A sparse white tip should not appear as a solid pixel the instant
     // it clears the density threshold. Preserve the depth-tested inner nap.
     let back=smoothstep(0.29,0.55,i.point.y)*(1.-smoothstep(0.38,0.66,i.point.x));
     let whitePile=scene.molt.w*(1.-i.summer)*(1.-long_hair(i.point));
     tuftAlpha=1.-0.76*whitePile*back*smoothstep(0.5,0.94,i.layer)*(1.-smoothstep(0.,0.18,density));
   }
 }
 if i.cardSide<3. {
  // Taper the card and break its tip contour in rest space.
  let width=1.-select(0.88,0.50,i.softEdge==2u)*i.layer*i.layer;
  // On a pet's coat a card parts into fine hairs towards its tip instead of ending in one spike.
  let parted=clamp(max(scene.paleTips,scene.paleEar.y),0.,1.)*(1.-long_hair(i.point))*smoothstep(0.25,0.65,i.layer)*select(0.,1.,i.softEdge!=7u && i.eye.z>=0.);
  let hair=abs(2.*fract(1.5*i.cardSide+0.5)-1.);
  if parted>0. && hair<parted*(0.25+0.70*i.layer) {discard;}
  if abs(i.cardSide)>width || (i.softEdge!=7u && noise(i.point*230.)<0.48*i.layer*i.layer*i.layer) {discard;}
 }
 if abs(i.eye.z-2.6)<0.01 && i.mode==19u {discard;}
 let faceNormal=cross(dpdx(i.world),dpdy(i.world));
 let geometric=faceNormal*inverseSqrt(max(dot(faceNormal,faceNormal),1e-20));
 let facing=select(-geometric,geometric,dot(geometric,i.normal)>0.);
 let movingLid=abs(i.eye.z-2.5)<0.01 && i.mode!=17u;
 let n=safe_norm(mix(safe_norm(i.normal),facing,select(0.,0.65*scene.eyelids.x*smoothstep(0.,0.008,abs(i.eye.y)),movingLid)));
 let key=key_direction();
 // The light of the view: an even light from all round, the key, the sky, and a little thrown up from the
 // ground onto the feet. The even part is set so that white fur in the shade of the key still shows as
 // light as photographs taken in open shade show it (some three quarters of full white).
 let light=0.60+0.16*(1.-smoothstep(0.16,0.36,i.point.y))*max(dot(n,normalize(vec3f(0.32,-0.76,0.45))),0.)+0.34*max(dot(n,key),0.)+0.12*max(n.y,0.);
 let face=smoothstep(0.6,0.92,i.point.x)*smoothstep(0.90,1.1,i.point.y);
 let across=i.point.z*(1.-0.75*(i.point.y-1.15))+0.18*i.point.x*i.point.z;
 let phase=mix(i.point.y+0.15*i.point.x+0.42*i.point.z,across,face)*2650.;
 let footprint=fwidth(phase);
 // Rest-space fibers remain attached during a blink. Short longitudinal
 // correlation lets the hair break into tips instead of continuous bands.
 let acrossLid=i.point.y+0.27*i.point.x+0.004*noise(i.point*79.);
 let lidFiber=vec3f(acrossLid*960.,i.point.x*275.,abs(i.point.z)*180.);
 let lidFootprint=max(length(dpdx(lidFiber)),length(dpdy(lidFiber)));
 // Derivatives above must run in uniform control flow.
 if i.mode==42u {return glaze(i);}
 // At grazing angles the outer edge of the corneal cap can peek behind the
 // moving lids. Bound its visible area by a slightly oversized lid opening.
 if scene.eyelids.x>0. && (abs(i.eye.z+2.)<0.01 || abs(abs(i.eye.z)-1.)<0.01) {
     let chord=max(0.,1.-(i.eye.x/0.85)*(i.eye.x/0.85));
     let seam=lid_seam(i.eye.x);
     let height=0.90*sqrt(chord);
     let lowerPhase=lower_lid_phase(scene.eyelids.x,i.eye.x);
     let t=scene.eyelids.x;
     let upperBound=mix(height,seam,upper_lid_phase(t,i.eye.x));
     let lowerBound=mix(-height,seam,lowerPhase);
     if i.eye.y>upperBound+0.015 || i.eye.y<lowerBound-0.015 {discard;}
 }
 if abs(i.eye.z+2.)<0.01 {
 let front=mix(1.08,-1.08,scene.eyelids.y)+0.14*i.eye.y*i.eye.y-0.08*i.eye.y;
 if i.eye.x<front {discard;}
 if scene.eyelids.x>0.997 {discard;}
 let uv=i.eye.xy;
 let view=normalize(scene.motion.yzw-i.world);
 let incidence=max(0.24,abs(dot(view,n)));
 let tissue=noise(vec3f(uv*4.,1.3));
 let depth=(0.52+0.40*smoothstep(-0.65,0.8,uv.x)+0.12*tissue)/incidence;
 let transmit=exp(-depth*vec3f(1.20,1.44,1.55));
 let blur=0.027*depth;
 let under=(eye_color(i,(uv+vec2f(blur,0.))/0.85,sign(i.point.z))+
            eye_color(i,(uv-vec2f(blur,0.))/0.85,sign(i.point.z))+
            eye_color(i,(uv+vec2f(0.,blur))/0.85,sign(i.point.z))+
            eye_color(i,(uv-vec2f(0.,blur))/0.85,sign(i.point.z)))*0.25;
 let edge=1.-smoothstep(0.,0.055,uv.x-front);
 let wet=pow(max(0.,dot(reflect(-view,n),key)),48.);
 let scatter=vec3f(0.80,0.72,0.71)*(0.61+0.33*max(dot(n,key),0.))*(0.95+0.07*tissue);
 return surface_output(under*transmit+scatter*(1.-transmit)+vec3f(0.48,0.46,0.44)*wet+0.026*edge,n,1.);
 }
 if abs(abs(i.eye.z)-1.)<0.01 {
 if scene.eyelids.x>0.997 {discard;}


 return surface_output(eye_color(i,i.eye.xy/0.85,sign(i.eye.z)),n,1.);
 }
 if abs(i.eye.z+0.5)<0.01 {
 let view=normalize(scene.motion.yzw-i.world);
 let horn=noise(i.point*vec3f(72.,300.,300.));
 let sheen=pow(max(dot(n,normalize(key+view)),0.),21.);
 return surface_output(i.color*light*(0.96+0.07*horn)+vec3f(0.07,0.064,0.055)*sheen,n,1.);
 }
 var color=i.color;
 if i.mode==35u {
   color*=0.91+0.13*i.layer+0.14*(plushTuft-0.5);
 }
 let sole=(1.-smoothstep(0.09,0.18,i.point.y))*smoothstep(0.45,0.85,-i.coatMasks.x);
 // From the throat to the belly the comb turns from down to tailward.
 // The sum of the two chart axes runs along both stretches of that curve.
 if i.mode==0u && i.coatMasks.z>0. {
     let q=i.point;
     let along=q.x+q.y;
     let lock=noise(vec3f(along*17.,q.z*52.,q.y*13.))-0.5;
     let crossHair=q.z*(1.+0.16*along)+0.010*lock;
     let pile=noise(vec3f(along*48.,crossHair*310.,q.y*26.))-0.5;
     let detail=1.-smoothstep(0.6,2.1,strandPixel);
     color*=1.+i.coatMasks.z*(0.22*detail*pile+0.09*lock*(1.-smoothstep(1.5,4.,strandPixel)));
 }
 // On the shaft the grain runs down, then turns forward over the paw.
 // Cross-fade two rest-space fields so the pattern cannot swim with the rig.
 if i.mode==0u && i.coatMasks.y>0. && sole<1. {
     let q=i.point;
     let wave=0.004*noise(q*62.);
     let arm=noise(vec3f((q.x+0.22*q.y)*255.,q.y*42.,(abs(q.z)+wave)*290.));
     let foot=noise(vec3f(q.x*43.,(q.y+0.12*q.x)*190.,(abs(q.z)-0.11*q.x+wave)*290.));
     let nap=mix(foot,arm,smoothstep(0.14,0.27,q.y));
     color*=1.+i.coatMasks.y*(1.-sole)*0.20*(nap-0.5)*(1.-smoothstep(0.65,2.2,strandPixel));
 }
 if i.mode==0u && sole>0. && dot(i.flow,i.flow)>0.000001 {
     let contrast=(noise(strandPoint)-0.5)*(1.-smoothstep(0.65,1.8,strandPixel));
     color*=1.+0.24*sole*contrast;
 }
 if abs(i.eye.z-2.5)<0.01 && i.mode!=19u {
 let nap=((noise(lidFiber)-0.5)*0.20*(1.-smoothstep(0.45,1.5,lidFootprint))
         +0.10*(noise(i.point*360.)-0.5))*i.eye.x;
 color*=1.+nap;
 }
 if i.mode==19u && abs(i.eye.z-2.5)<0.01 {
 color=mix(vec3f(0.27,0.20,0.16),vec3f(0.58,0.43,0.40),i.eye.x);
 }
 if i.mode>=1u && i.mode<=16u {
 if abs(i.eye.z-2.5)<0.01 && i.eye.x<0.07 {discard;}
 let p=i.point;
 // Elongate the density field along the local lay of the hair.
 let dir=normalize(i.flow+vec3f(0.000001,0.,0.));
 let straight=p-0.90*dir*dot(p-vec3f(0.88,1.20,0.),dir);
 let fibers=noise(straight*360.);
 // Streamlines fan from the bridge over the pads; integrate contrast away
 // once a strand becomes narrower than the pixel footprint.
 let lock=noise(p*32.);
 let strand=sin(phase+4.0*lock+0.42*sin(phase*0.39));
 let detail=(1.-smoothstep(1.3,3.5,footprint))*strand;
 if fibers<0.29+0.52*i.layer {discard;}
 color=i.color*(0.89+0.10*fibers+0.075*detail);
 } else if i.mode==18u { color=vec3f(0.58,0.43,0.40); }
 var rimReflection=0.;
 let padBorder=select(0.,exp(-pow(abs(padDistance-0.15)/0.14,4.)-pow(abs(i.eye.y-1.12)/0.093,4.)),i.eye.z>=3.);
 var lipNap=0.;
 if i.eye.z>3. {
 // Keep the vestibular opening clear of shells. Skin shading comes from
 // the meshed alar rim, recess and lip folds in both viewing modes.
 let z=abs(i.eye.x);let t=min(1.,z/0.089);
 let opening=1.098+0.040*t*(2.-t);
 let aperture=length(vec2f((z-0.045)/0.046,(i.eye.y-opening)/0.009));
 if (i.mode<18u || i.mode==35u) && (scene.molt.w>0. || plushShare>0.) {
 let winter=scene.molt.w*(1.-i.summer)*smoothstep(3.,4.,i.eye.z);
 let muzzleGrain=max(winter,0.68*plushShare*smoothstep(3.,4.,i.eye.z));
 let y=i.eye.y;
 let nose=exp(-pow(z/0.054,2.)-pow(abs(y-opening-0.012)/0.019,2.));
 let pad=1.-smoothstep(-0.005,0.025,y-opening);
 // Comb nasally pigmented fibers down and in, then comb the two lip pads
 // outward. Keep the flow continuous across the midline.
 let curl=noise(i.point*87.)-0.5;
 let across=mix(z-0.38*(y-1.14),(y-1.13)+0.32*z,pad)+0.006*curl;
 let fleck=noise(vec3f(across*730.,y*140.+i.eye.x*113.,i.point.x*159.));
 let clump=noise(vec3f(across*187.,y*66.,i.point.x*71.));
 let detail=(fleck-0.5)/(1.+strandPixel);
 let shortCoat=1.-smoothstep(1.17,1.22,y);
 let lipY=1.054-0.017*(1.-exp(-pow(z/0.046,2.)));
 let seam=exp(-pow(z/0.009,2.)-pow(abs(y-1.076)/0.026,4.));
 let lowerLip=exp(-pow(z/0.037,2.)-pow(abs(y-1.039)/0.014,2.));
 let vestibule=1.-smoothstep(0.43,0.97,aperture);
 let skin=max(0.5*lowerLip,vestibule);
 // Follow the paired pads around the muzzle in rest space. Height changes
 // slowly along a hair; its short tip fades into a different neighboring hair.
 lipNap=muzzleGrain*pad*smoothstep(lipY-0.008,lipY+0.008,y)*(1.-max(vestibule,seam));
 let shortHair=(noise(napCoord)-0.5)*(1.-smoothstep(1.2,3.8,napWidth));
 color*=1.+0.44*lipNap*shortHair;
 let tip=smoothstep(0.41,0.78,fleck+0.24*(clump-0.5));
 color*=1.+muzzleGrain*shortCoat*(1.-skin)*(1.-lipNap)*(1.-padBorder)*(0.28*detail+0.13*(clump-0.5));
 color=mix(color,color*vec3f(1.6,1.49,1.34)+vec3f(0.055,0.045,0.035),0.52*winter*nose*tip);
 color*=1.-muzzleGrain*0.18*seam;
 // The exposed skin between the lip pads joins the inner ends of the nares.
 let cleft=max(0.,scene.lipDetail-scene.loft)*smoothstep(3.,4.,i.eye.z);
 let septum=exp(-pow(z/0.024,2.)-pow(abs(y-1.101)/0.014,2.));
 color=mix(color,vec3f(0.33,0.17,0.16),cleft*0.63*septum);
 color*=1.-cleft*(0.48*seam+0.26*vestibule);
 // The bridge meets the two whisker pads above the nares. The shadow
 // spreads out below each pad and fades as the jaw drops.
 if cleft>0. {
   let bridge=exp(-pow(abs(z-0.088-0.24*(y-1.14))/0.044,2.)-pow(abs(y-1.163)/0.059,2.));
   let under=exp(-pow(abs(y-lipY+0.008)/0.016,2.)-pow(z/0.103,4.));
   let fold=exp(-pow(abs(y-lipY)/0.008,2.)-pow(z/0.077,4.));
   color*=1.-cleft*(0.27*bridge+(1.-smoothstep(0.,0.6,scene.mouth))*(0.12*under+0.36*fold));
 }
 // The inside of the slit is dark, moist skin in shadow: the darkest mark
 // on the muzzle in life.
 color=mix(color,vec3f(0.115,0.085,0.080),0.90*muzzleGrain*vestibule);
 let halfVector=normalize(key+normalize(scene.motion.yzw-i.world));
 rimReflection=muzzleGrain*vestibule*0.075*pow(max(0.,dot(n,halfVector)),22.);
 }
 if i.mode>=1u && i.mode<=16u && aperture<smoothstep(3.,4.,i.eye.z) {discard;}
 }
 if abs(i.eye.z+1.5)<0.01 && (i.mode < 18u || i.mode==35u) {
 let inner=smoothstep(-0.05,0.42,sin(section));
 let winter=scene.molt.w*(1.-i.summer);
 let strands=(mix(noise(coords*430.),noise(opposite*430.),bank)-0.5)*(1.-smoothstep(1.1,3.6,grainWidth));
 let locks=mix(noise(coords*180.),noise(opposite*180.),bank);
 let detail=0.35*(locks-0.5)+0.80*strands;
 let margin=smoothstep(0.04,0.65,abs(lateral));
 let tips=(0.15+0.62*margin)*smoothstep(0.31,0.81,locks+strands*0.65);
 let earLight=1.-smoothstep(0.74,0.98,height);
 color*=1.+detail*mix(0.38,1.,winter);
 // Pigmented shafts interleave with pale guard hairs on both sides of the
 // margin. Scale the selected coat colour to retain the recipe tint.
 let feather=smoothstep(0.16,0.52,height)*(1.-smoothstep(0.87,1.,height));
 let darkShaft=smoothstep(0.23,0.74,locks-strands*0.9);
 color*=mix(vec3f(1.),vec3f(0.61,0.56,0.50),winter*0.72*feather*darkShaft*(1.-0.45*inner));
 let tint=mix(vec3f(1.),scene.winterColor.rgb,scene.winterColor.w);
 color=mix(color,tint*vec3f(0.82,0.75,0.65),winter*inner*earLight*(0.70*tips+0.22*smoothstep(0.36,0.76,locks+strands)));
 // Subtle warm cartilage translucency through the thin inner concha when backlit or shaded.
 let concha=inner*smoothstep(0.12,0.30,height)*(1.-smoothstep(0.80,0.96,height))*(1.-smoothstep(0.74,0.94,abs(lateral)));
 let backlit=concha*(0.28+0.72*clamp(0.45-0.55*dot(n,key),0.,1.));
 color*=mix(vec3f(1.),vec3f(1.07,0.96,0.95),backlit*0.52);
 }
 if roundEar && (i.mode < 18u || i.mode==35u) {
  let fringe=vec3f(i.eye.y*63.,(i.point.x+0.12*i.eye.y)*310.,abs(i.point.z)*150.);
  let strands=(noise(fringe)-0.5)*(1.-smoothstep(1.1,3.6,grainWidth));
  let locks=noise(fringe*0.38)-0.5;
  color*=1.+0.82*strands+0.36*locks;
 }
 // Directional underfur is visible in the gaps between the outer hair cards.
 let winterUnder=scene.molt.w*(1.-i.summer);
 let faceUnder=max(winterUnder,0.72*plushShare);
 if faceUnder>0. && (i.mode<18u || i.mode==35u) && dot(i.flow,i.flow)>1e-9 && i.eye.z>=0. {
   let zone=smoothstep(0.50,0.72,i.point.x)*smoothstep(0.84,1.04,i.point.y);
   let fade=faceUnder*zone;

   let f=vec3f(i.point.x*0.45+i.point.y*0.35,i.point.y*0.36,abs(i.point.z)+0.27*i.point.x);
   // Short guard hairs fan away from the bridge; longer cheek locks turn down.
   // Incline their texture relative to the local head axes so it follows the cards.
   let side=smoothstep(0.05,0.20,abs(i.point.z));
   let drop=1.-smoothstep(1.08,1.30,i.point.y);
   let crossHair=mix(abs(i.point.z)+0.35*i.point.x,
       i.point.y-(0.12+0.52*drop)*i.point.x,side);
   let lockWave=0.011*noise(i.point*55.);
   let strands=noise(vec3f((crossHair+lockWave)*320.,i.point.x*58.,i.point.y*58.))-0.5;
   let face=smoothstep(0.64,0.83,i.point.x)*(1.-smoothstep(1.23,1.36,i.point.x));
   let grain=mix(noise(f*104.)-0.5,strands*2.4/(1.+strandPixel),face);
   let fiber=(noise(f*360.)-0.5)*(1.-smoothstep(0.6,2.4,strandPixel));
   let torso=(1.-smoothstep(0.56,0.92,i.point.x))*smoothstep(0.23,0.48,i.point.y);
   // Coat runs caudally on the back and down the flanks. Use continuous
   // rest coordinates so the dense undercoat is also present between cards.
   let p=i.point;
   // On the flanks the nap descends more steeply than along the spine.
   let nap=(1.-long_hair(i.point))*(1.-winterUnder);
   let slope=0.25+nap*(0.28*smoothstep(0.09,0.28,abs(p.z))-0.10);
   let locks=vec3f(0.32*p.x, p.y-slope*p.x, abs(p.z)+0.15*p.x);
   let wave=noise(p*17.)*0.011;
   let coarse=noise((locks+vec3f(0.,wave,-wave))*88.)-0.5;
   let ends=noise(locks*245.)-0.5;
   let overcoat=(noise(cheekCoord)-0.5)*(1.-smoothstep(1.2,3.8,cheekWidth));
   // Short, staggered tips overlay the laid coat, following the same local sweep.
   let cheek=outer_cheek(i.point,i.eye);
   let bend=0.9*noise(i.point*92.)+0.38*noise(i.point*165.);
   let fineTips=noise(cheekCoord*vec3f(1.30,1.55,1.55)+vec3f(bend,0.,0.));
   let tips=(smoothstep(0.46,0.88,fineTips)-0.28)*(1.-smoothstep(1.,3.,cheekWidth));
   let laid=mix(0.18*grain+0.23*fiber,0.38*overcoat,padBorder);
   color*=1.+fade*(1.-lipNap)*mix(laid,0.74*laid+0.16*tips,cheek)
       +torso*(winterUnder+0.90*nap*plushShare)*(0.20*coarse+0.15*ends/(1.+strandPixel));
 }
 // Pigmented hair is banded: a dark coat is flecked lock by lock, a white one is not.
 // The flecks follow the lay of the trunk coat, back along the body and down the flanks.
 if i.mode<18u && dot(i.flow,i.flow)>1e-9 && i.eye.z>=0. {
   let pigment=max(1.-smoothstep(0.30,0.70,max(i.color.r,max(i.color.g,i.color.b))),
       scene.points[0].w*(1.-smoothstep(0.70,0.84,min(i.color.r,min(i.color.g,i.color.b)))));
   let q=vec3f(0.32*i.point.x,i.point.y-0.25*i.point.x,abs(i.point.z)+0.15*i.point.x);
   let flank=(1.-smoothstep(0.39,0.68,i.point.x))*smoothstep(0.25,0.55,i.point.y)
       *(1.-long_hair(i.point));
   let speckle=flank*max(scene.molt.z,scene.molt.w*i.summer);
   let grain=q+speckle*vec3f(0.45*(i.point.x-0.53),-0.09*(i.point.x-0.53),0.);
   color*=1.+(1.-0.7*scene.paleEar.w)*pigment*(0.75*(noise(grain*88.)-0.5)+0.45*(noise(grain*245.)-0.5));
 }
 // Pale-tipped guard hairs over a darker ground: thin uneven streaks along the lay of the coat,
 // back over the trunk and down the flanks and the neck. They fade where they are narrower than
 // a pixel, and average to the colour of the coat.
 if scene.paleTips>0. && i.mode<18u && dot(i.flow,i.flow)>1e-9 && i.eye.z>=0. {
   let p=i.point;
   let body=smoothstep(0.10,0.24,p.y)*(1.-0.75*smoothstep(0.70,0.84,p.x)*smoothstep(0.92,1.02,p.y));
   let streak=smoothstep(0.42,0.80,noise(guardLay))-0.33;
   let fine=noise(guardLay*2.3)-0.5;
   let ground=noise(vec3f(guardAcross*26.,p.x*7.,abs(p.z)*17.))-0.5;
   let show=scene.paleTips*body*mix(0.7,1.,i.layer);
   color*=1.+show*(0.36*streak*(1.-smoothstep(1.2,3.4,guardWidth))+0.26*fine*(1.-smoothstep(0.6,1.7,guardWidth))+0.20*ground);
   color=mix(color,color*vec3f(1.0,1.07,1.18),clamp(show*streak,0.,1.));
 }
 // A tousled coat falls into tufts that overlap like shingles down the lay: each grows lighter
 // to its tip and shades the root of the next. Noise along and across the lay breaks up the rows.
 if scene.paleEar.y>0. && i.mode<18u && dot(i.flow,i.flow)>1e-9 && (i.eye.z==0. || i.eye.z==3.) {
   let p=i.point;
   let head=smoothstep(0.62,0.78,p.x)*smoothstep(0.92,1.04,p.y);
   let tufts=scene.paleEar.y*(1.-long_hair(i.point))*smoothstep(0.14,0.30,p.y)*(1.-0.45*head)*(1.-smoothstep(0.96,1.10,p.x)*smoothstep(0.86,0.96,p.y))
       *max(smoothstep(1.1,1.9,length(vec2f((p.x-0.863)/0.128,(p.y-1.278)/0.102))),1.-smoothstep(0.05,0.09,abs(p.z)));
   let run=-0.80*p.x-0.60*p.y;
   let row=vec3f(guardAcross*23.,run*5.,(abs(p.z)+0.15*p.x)*19.);
   let hairs=noise(guardLay*vec3f(0.8,0.6,0.8))-0.5;
   let phase=fract(run*(8.5+9.*head)+2.6*noise(row)+0.9*noise(row*2.3)+0.22*hairs);
   let shingle=smoothstep(0.,0.74,phase)*(1.-smoothstep(0.80,1.,phase));
   color*=1.+tufts*(0.35+0.65*noise(row*0.7+7.))*(0.60*shingle-0.24);
   color=mix(color,color*vec3f(1.03,1.09,1.18),tufts*shingle);
 }
 // Banded hair on the cards of the coat: each hair of a pigmented coat ends in a dark tip over a
 // pale band, and the hairs end at different heights, so the tips scatter as dark points and
 // short streaks. A card carries one colour from its root, so the bands go by the height along
 // it. Pale hair (a white foot, a winter coat) has no dark tip.
 let tipBand=bitcast<f32>(scene.pattern.z);
 // The round ear's fine lining does not carry the trunk's black-tipped hairs.
 if i.mode==17u && tipBand>0. && !roundEar {
   let pigmented=tipBand*(1.-smoothstep(0.55,0.75,max(i.color.r,max(i.color.g,i.color.b))));
   let tipAt=0.55+0.45*noise(i.point*300.);
   let band=smoothstep(tipAt-0.40,tipAt-0.22,i.layer)*(1.-smoothstep(tipAt-0.16,tipAt-0.04,i.layer));
   let tip=smoothstep(tipAt-0.14,tipAt-0.02,i.layer);
   // The dark tips lie on top and take more of the picture than of the hair: the whole hair is
   // lightened so that the coat keeps the colour the species gives it (measured on the trunk).
   color*=(1.+0.25*pigmented*band)*(1.-0.60*pigmented*tip)*(1.+0.08*pigmented);
 }
 var reflected=vec3f(rimReflection);
 if i.mode<18u && dot(i.flow,i.flow)>1e-10 {
 let dark=1.-smoothstep(0.008,0.08,max(color.r,max(color.g,color.b)));
 let view=normalize(scene.motion.yzw-i.world);
 let grazing=pow(1.-abs(dot(n,view)),2.);
 let lit=max(0.,dot(n,key));
 reflected+=dark*(0.012+0.085*lit+select(0.055*grazing,0.,scene.omitGrazing!=0u))*(0.80+0.20*noise(i.point*90.))*vec3f(0.91,0.94,1.);
 if scene.fiberSpecular!=0u && dot(i.worldFiber,i.worldFiber)>1e-10 {
     let halfVector=view+key;
     let tangentHalf=dot(normalize(i.worldFiber),halfVector)/max(length(halfVector),0.0001);
     let lobe=pow(max(0.,1.-tangentHalf*tangentHalf),12.);
     reflected+=vec3f(0.065)*dark*lit*lobe;
 }
 }
 var coverage=select(1.,pow(1.-clamp(abs(i.cardSide),0.,1.),select(1.65,0.75,i.softEdge==3u)),i.softEdge!=0u);
 if weighted && i.softEdge!=0u && long_hair(i.point)<1. {
   let back=(1.-smoothstep(0.36,0.66,i.point.x))*smoothstep(0.18,0.42,i.point.y)
       *(1.-long_hair(i.point))*(1.-i.coatMasks.y);
   let fine=smoothstep(0.10,0.26,length(i.flow));
   coverage*=1.-0.90*i.chestTip*smoothstep(0.32,0.96,i.layer);
   coverage*=1.-back*smoothstep(0.52,1.,i.layer)*(0.30+0.55*fine);
 }
 if i.softEdge!=0u && max(scene.wool,scene.paleEar.z)>0. {
   let wool=long_hair(i.point)*smoothstep(0.10,0.24,length(i.flow));
   coverage*=1.-wool*smoothstep(0.51,1.,i.layer);
   // Narrow the optical profile without changing card geometry or root density.
   let edge=clamp(abs(i.cardSide),0.,1.);
   coverage*=1.-veil*(1.-core)*(0.68+0.30*edge);
 }
 if roundEar && i.softEdge!=0u {
   coverage*=1.-smoothstep(0.25,1.,layerPixel);
 }
 if i.softEdge==5u {return surface_output(i.color,n,coverage);}
 // Around the orbit the dense winter undercoat has short, overlapping
 // fibers. Blend its grain into the longer cheek coat over the entire margin.
 if i.mode==0u && i.eye.z>=0. && i.eye.z<=2.5 {
     let q=vec2f((i.point.x-0.863)/0.135,(i.point.y-1.278)/0.098);
     let zone=(1.-smoothstep(0.57,1.45,length(q)))*smoothstep(0.08,0.16,abs(i.point.z));
     let eyeCoat=max(scene.molt.w*(1.-i.summer),0.72*plushShare);
     // Bend the grain above and below the opening. Higher longitudinal
     // frequency near the rim breaks up the short tips before the cheek takes over.
     let dx=i.point.x-0.863;
     let turn=tanh(2.8*q.y);
     let across=i.point.y-0.18*dx+2.48*dx*dx*turn+0.0025*noise(i.point*66.);
     let grain=vec3f(across*780.,dx*mix(175.,85.,smoothstep(0.,1.3,-q.y)),abs(i.point.z)*140.);
     let footprint=lidPixel;
     let tips=noise(grain)-0.5;
     let locks=noise(grain*vec3f(0.38,0.60,0.55))-0.5;
     let nap=i.color*(1.+0.32*tips*(1.-smoothstep(0.55,1.6,footprint))
                        +0.13*locks*(1.-smoothstep(1.,3.2,footprint)));
     color=mix(color,nap,0.92*zone*eyeCoat);
 }
 var diffuse=color*light;
 if scene.rgbDiffuse!=0u {
  diffuse=avatar_diffuse(color,vec3f(0.4,0.5,0.6),vec3f(1.,0.8,0.6),dot(n,key));
 }
 if (i.mode<18u || i.mode==35u) && i.coatMasks.w>0. {
     diffuse=mix(diffuse,color*i.shaftLight,0.54*i.coatMasks.w);
 }
 // At subpixel widths a shaft samples only one side of its round section.
 // Approximate light averaged around the short winter hairs at the lid margin.
 if abs(i.eye.z-2.6)<0.01 && scene.molt.w>0. {
     let outward=normalize(vec3f(0.22,0.30,sign(i.point.z)));
     let scattered=color*(0.58+0.31*max(dot(outward,key),0.));
     diffuse=mix(diffuse,scattered,0.74*scene.molt.w*(1.-i.summer));
 }
 if veil>0. {
   let sight=safe_norm(scene.motion.yzw-i.world);
   let rim=1.-abs(dot(n,sight));
   let through=0.5-0.5*dot(key,sight);
   diffuse+=color*(0.19*veil*rim*rim*through*(1.-0.65*core));
 }
 return surface_output(diffuse+reflected,n,coverage*tuftAlpha);
}



@fragment fn fs(i:V)->@location(0) vec4f {
 return shade(i,false);
}
@fragment fn fs_weighted(i:V)->@location(0) vec4f {
 let hair=shade(i,true);
 let opticalDepth=-log(max(1.-hair.a,0.0001));
 return vec4f(hair.rgb*opticalDepth,opticalDepth);
}
