// Body hair inherits joint influences at the same barycentric point as
// its pigment chart. This runs once when the coat is built, not per frame.
// Fleece varies the length and sideways lean once per root so the two
// halves bend together. Short fibers keep their original comb.
// Packed model::Vertex records preserve the skin bindings of each card root.
// A basal ear tuft varies in length per card, with one scale for both
// edges and all segments so its outline stays continuous as the ear moves.
struct PackedVertex { words:array<f32,32> }
@group(0) @binding(0) var<storage,read> skin:array<PackedVertex>;
@group(0) @binding(1) var<storage,read_write> cards:array<PackedVertex>;
@group(0) @binding(2) var<storage,read> roots:array<u32>;
@compute @workgroup_size(64)
fn generate(@builtin(global_invocation_id) id:vec3u) {
 let first=id.x*6u;
 if first+5u>=arrayLength(&cards) {return;}
 let source=roots[id.x];
 let pattern=array<u32,6>(0,0,1,1,0,1);
 let layer=array<f32,6>(0,1,0,0,1,1);
 for(var i=0u;i<6u;i++){
   var vertex=skin[source+pattern[i]];
   vertex.words[15]=layer[i];
   cards[first+i]=vertex;
 }
}

fn fraction(seed:u32)->f32 {
 var x=seed^(seed>>16u);
 x*=2146121005u;
 x^=x>>15u;
 x*=2221713035u;
 return f32((x^(x>>16u))>>8u)/16777216.;
}

// Joint slots can change order across a triangle. Sum by joint before
// packing the four largest influences into the live vertex layout.
fn bind_root(source:u32,w:vec3f,root:ptr<function,PackedVertex>) {
 var ids:array<f32,12>;
 var weights:array<f32,12>;
 var count=0u;
 for(var i=0u;i<3u;i++){
   let v=skin[source+i].words;
   let bones=vec4f(v[9],v[10],v[28],v[29]);
   let amount=w[i]*vec4f(1.-v[11]-v[30]-v[31],v[11],v[30],v[31]);
   for(var j=0u;j<4u;j++){
     if amount[j]<=0. {continue;}
     var k=0u;
     while k<count && ids[k]!=bones[j] { k++; }
     if k==count {ids[k]=bones[j]; count++;}
     weights[k]+=amount[j];
   }
 }
 var joints=vec4f(0.);
 var blend=vec4f(0.);
 for(var j=0u;j<min(count,4u);j++){
   var best=0u;
   for(var k=1u;k<count;k++){
     if weights[k]>weights[best] {best=k;}
   }
   joints[j]=ids[best];
   blend[j]=weights[best];
   weights[best]=0.;
 }
 if count==0u {return;}
 blend/=dot(blend,vec4f(1.));
 (*root).words[9]=joints.x;
 (*root).words[10]=joints.y;
 (*root).words[11]=blend.y;
 (*root).words[28]=joints.z;
 (*root).words[29]=joints.w;
 (*root).words[30]=blend.z;
 (*root).words[31]=blend.w;
}

fn sample_root(source:u32,w:vec3f)->PackedVertex {
 // Bone IDs and feature tags are discrete; carry them from the closest corner.
 let corner=select(select(0u,1u,w.y>w.x),2u,w.z>max(w.x,w.y));
 var root=skin[source+corner];
 // Position, normal, colour, groom, and the chart position (22..24) and dewlap attachment (25..27).
 for(var k=0u;k<28u;k++){
   // On a round blade the head/ear pair is constant. Interpolate the
   // skin weight, lining colour and height, keeping the feature tag exact.
   // Interpolate length, never the wrapped circumference of a long ear.
   let earField=(root.words[18]==-1.25 && (k==11u || k==16u || k==17u))
     || (root.words[18]==-1.5 && k==17u);
   if k<9u || (k>=12u && k<15u) || k>=22u || earField {
    root.words[k]=dot(w,vec3f(skin[source].words[k],skin[source+1u].words[k],skin[source+2u].words[k]));
   }
 }
 // Preserve the ordered head/ear pair and the tail attachment used by
 // the specialist bending paths. Restrict this to ordinary body surfaces.
 if root.words[18]==3. && root.words[10]!=18. && root.words[9]!=18. {
   bind_root(source,w,&root);
 }
 return root;
}

fn generate_in_face(id:vec3u, scatter:bool, reverse:bool, segments:u32, lengthSpread:f32, fleece:bool) {
 let stride=6u*segments;
 let first=id.x*stride;
 if id.x>=arrayLength(&roots){return;}
 let source=roots[id.x];
 let output=select(first,arrayLength(&cards)-stride-first,reverse);
 let seed=source*747796405u+id.x;
 let root=skin[source];
 let basal=root.words[18]==-1.25 && root.words[17]<0.5;
 let spread=select(lengthSpread,0.36,basal);
 let comb=vec3f(root.words[12],root.words[13],root.words[14]);
 let wool=select(0.,smoothstep(0.10,0.26,length(comb)),fleece && !basal);
 let lean=cross(comb,vec3f(0.53,0.81,0.23))*wool*(fraction(seed+919u)-0.5)*0.42;
 let lengthScale=1.+select(spread,0.09*wool,fleece && !basal)*(2.*fraction(seed^0x6c8e9cf5u)-1.);
 let r=sqrt(fraction(seed));
 let v=fraction(seed+277803737u);
 let center=select(vec3f(1./3.),vec3f(1.-r,r*(1.-v),r*v),scatter);
 // Contract both endpoints towards the same sampled point to stay inside the face.
 let left=sample_root(source,mix(center,vec3f(1,0,0),0.48));
 let right=sample_root(source,mix(center,vec3f(0,1,0),0.48));
 let layer=array<f32,6>(0,1,0,0,1,1);
 for(var i=0u;i<stride;i++){
  let corner=i%6u;
  var vertex=left;
  if corner==2u || corner==3u || corner==5u {vertex=right;}
  for(var k=12u;k<15u;k++){vertex.words[k]=vertex.words[k]*lengthScale+lean[k-12u];}
  vertex.words[15]=(f32(i/6u)+layer[corner])/f32(segments);
  cards[output+i]=vertex;
 }
}

@compute @workgroup_size(64)
fn generate_scattered(@builtin(global_invocation_id) id:vec3u) {generate_in_face(id,true,false,1u,0.,false);}
@compute @workgroup_size(64)
fn generate_centered(@builtin(global_invocation_id) id:vec3u) {generate_in_face(id,false,false,1u,0.,false);}

@compute @workgroup_size(64)
fn generate_reverse(@builtin(global_invocation_id) id:vec3u) {generate_in_face(id,true,true,1u,0.,false);}

@compute @workgroup_size(64)
fn generate_curved(@builtin(global_invocation_id) id:vec3u) {generate_in_face(id,true,false,2u,0.,false);}

@compute @workgroup_size(64)
fn generate_varied_length(@builtin(global_invocation_id) id:vec3u) {generate_in_face(id,true,false,2u,0.30,false);}

@compute @workgroup_size(64)
fn generate_fleece(@builtin(global_invocation_id) id:vec3u) {generate_in_face(id,true,false,2u,0.,true);}
