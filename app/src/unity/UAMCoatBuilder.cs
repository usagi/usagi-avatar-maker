/*
MIT License

Copyright (c) 2026 usagi / USAGI.NETWORK

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
*/
// Editor-only option: curved two-segment ribbons on top of the original lilToon coat.
// Grow from triangle interiors; keep their skin and corrective frames at the roots.
using UnityEngine;
using UnityEditor;
using System.IO;
using System.Linq;
using System.Collections.Generic;

namespace UsagiNetwork.Lagomorphs {
public static class UAMCoatBuilder {
 public static void Apply(SkinnedMeshRenderer skin,string dir){ApplyWithMode(skin,dir,false);}
 public static void ApplyHumanoid(SkinnedMeshRenderer skin,string dir){ApplyWithMode(skin,dir,true);}
 static void ApplyWithMode(SkinnedMeshRenderer skin,string dir,bool humanoid){
  var mesh=MakeWithMode(skin,dir,out var mats,humanoid);
  if(mesh==skin.sharedMesh)return;
  skin.sharedMesh=mesh;
  skin.sharedMaterials=mats;
  var bounds=skin.localBounds;
  bounds.Encapsulate(mesh.bounds);
  skin.localBounds=bounds;
 }
 struct Root {
  public int a,b,c;
  public float x,y,z;
  public Vector3 At(Vector3[] v)=>v[a]*x+v[b]*y+v[c]*z;
  public BoneWeight Blend(List<BoneWeight> weights){
   var w=new Dictionary<int,float>();
   void Add(int id,float part){
    var bw=weights[id];
    void Plus(int i,float f){if(f>0)w[i]=(w.TryGetValue(i,out float old)?old:0)+part*f;}
    Plus(bw.boneIndex0,bw.weight0);Plus(bw.boneIndex1,bw.weight1);
    Plus(bw.boneIndex2,bw.weight2);Plus(bw.boneIndex3,bw.weight3);
   }
   Add(a,x);Add(b,y);Add(c,z);
   var list=w.OrderByDescending(k=>k.Value).Take(4).ToList();
   float total=list.Sum(k=>k.Value);
   if(total<=1e-6f)return default;
   while(list.Count<4)list.Add(default);
   return new BoneWeight{boneIndex0=list[0].Key,boneIndex1=list[1].Key,boneIndex2=list[2].Key,boneIndex3=list[3].Key,
    weight0=list[0].Value/total,weight1=list[1].Value/total,weight2=list[2].Value/total,weight3=list[3].Value/total};
  }
 }
 struct Ribbon {
  public Root blend;
  public BoneWeight skinWeight;
  public Vector3 anchor,shaft,bend,normal;
  public Vector2 st;
  public float phase,width;
 }

 public static Mesh Make(SkinnedMeshRenderer skin,string dir,out Material[] materials){return MakeWithMode(skin,dir,out materials,false);}
 public static Mesh MakeHumanoid(SkinnedMeshRenderer skin,string dir,out Material[] materials){return MakeWithMode(skin,dir,out materials,true);}
 static Mesh MakeWithMode(SkinnedMeshRenderer skin,string dir,out Material[] materials,bool humanoid){
  var src=skin.sharedMesh;
  materials=skin.sharedMaterials;
  float reach,wool,unit;
  using(var r=new BinaryReader(File.OpenRead(dir+"/Rabbit.usagirig.bytes"))){
   r.ReadBytes(8);int version=r.ReadInt32();r.ReadBytes(r.ReadByte());
   unit=r.ReadSingle();reach=unit*r.ReadSingle();r.ReadSingle();wool=version>=6?r.ReadSingle():0;
  }
  if(wool<=0 || !materials[0].HasProperty("_FurLengthMask"))return src;
  int maxRibbons=36000;
  if(humanoid){
   int srcTris=0;
   for(int s=0;s<src.subMeshCount;s++)srcTris+=src.GetTriangles(s).Length/3;
   // Keep total triangles strictly under VRChat PC Good limit (70,000 tris).
   maxRibbons=Mathf.Max(0,(69600-srcTris)/4);
   if(maxRibbons==0)return src;
  }
  Texture2D Load(string name){
   var tex=new Texture2D(2,2,TextureFormat.RGBA32,false,true);
   if(!tex.LoadImage(File.ReadAllBytes(dir+"/"+name+".png")))throw new IOException(name);
   tex.wrapMode=TextureWrapMode.Clamp;return tex;
  }
  var length=Load("FurLength");var lay=Load("FurLay");
  var rng=new System.Random(127);
  float Rand()=> (float)rng.NextDouble();
  var pos=src.vertices.ToList();var uv=src.uv.ToList();var normals=src.normals.ToList();
  var tangents=src.tangents.ToList();var weights=src.boneWeights.ToList();
  int original=pos.Count;
  var tuft=Enumerable.Repeat(Vector4.zero,original).ToList();
  var bones=skin.bones;var roots=new List<Root>();var faces=new List<int>();
  // Blend the coat across joints in bind space. Keep it attached as the limbs move.
  var zones=bones.Select(b=>{
   var id=b.name;
   if(id=="Chest"||id=="Neck"||id.StartsWith("UpperArm"))return Vector2.right;
   if(id.StartsWith("Thigh")||id=="Hips")return Vector2.up;
   return Vector2.zero;
  }).ToArray();
  Vector2 Zone(BoneWeight w)=>zones[w.boneIndex0]*w.weight0+zones[w.boneIndex1]*w.weight1
    +zones[w.boneIndex2]*w.weight2+zones[w.boneIndex3]*w.weight3;
  var coat=weights.Select(Zone).ToArray();
  // Sample short, outward-facing down separately so the original random
  // sequence (including the haunch and back) survives a change to the bib.
  var arms=bones.Select(b=>b.name.StartsWith("Forearm")||b.name.StartsWith("UpperArm")?1f:0f).ToArray();
  var sleeve=weights.Select(w=>arms[w.boneIndex0]*w.weight0+arms[w.boneIndex1]*w.weight1
    +arms[w.boneIndex2]*w.weight2+arms[w.boneIndex3]*w.weight3).ToArray();
  var legMask=humanoid?bones.Select(b=>b.name.StartsWith("Thigh")||b.name.StartsWith("Shin")?1f:0f).ToArray():null;
  var legW=humanoid?weights.Select(w=>legMask[w.boneIndex0]*w.weight0+legMask[w.boneIndex1]*w.weight1+legMask[w.boneIndex2]*w.weight2+legMask[w.boneIndex3]*w.weight3).ToArray():null;
  var headMask=humanoid?bones.Select(b=>b.name=="Head"?1f:0f).ToArray():null;
  var headW=humanoid?weights.Select(w=>headMask[w.boneIndex0]*w.weight0+headMask[w.boneIndex1]*w.weight1+headMask[w.boneIndex2]*w.weight2+headMask[w.boneIndex3]*w.weight3).ToArray():null;
  var tri=src.GetTriangles(0);
  var bodyCands=humanoid?new List<Ribbon>():null;
  var downCands=humanoid?new List<Ribbon>():null;
  void EmitRibbon(Ribbon rb){
   int start=pos.Count;
   for(int row=0;row<=2;row++){
    float layer=row*.5f;
    var tangent=(rb.shaft+2*layer*rb.bend).normalized;
    for(int edge=-1;edge<=1;edge+=2){
     pos.Add(rb.anchor+rb.shaft*layer+rb.bend*layer*layer);uv.Add(rb.st);normals.Add(rb.normal);weights.Add(rb.skinWeight);
     tangents.Add(new Vector4(tangent.x,tangent.y,tangent.z,1));
     tuft.Add(new Vector4(edge,layer,rb.phase,rb.width*(1-.47f*layer)));roots.Add(rb.blend);
    }
    if(row==0)continue;
    int q=start+(row-1)*2;
    faces.AddRange(new[]{q,q+2,q+1,q+1,q+2,q+3});
   }
  }
  void Grow(bool down){
   var target=humanoid?(down?downCands:bodyCands):null;
   float densityScale=humanoid?.42f:1f;
   float sweepScale=humanoid?.16f:.36f;
   float widthScale=humanoid?.92f:1f;
   float minAnchorY=humanoid?.16f:.13f;
   float minTipY=humanoid?.05f:.035f;
   for(int k=0;k<tri.Length && (humanoid || roots.Count<36000);k+=3){
    int a=tri[k],b=tri[k+1],c=tri[k+2];
    float patch=0;
    if(down){
     patch=Mathf.Clamp01((sleeve[a]+sleeve[b]+sleeve[c])*.72f);
     if(patch<=0)continue;
    }
    var area=Vector3.Cross(pos[b]-pos[a],pos[c]-pos[a]).magnitude/(unit*unit);
    int samples=Mathf.Min(16,(int)(Rand()+area*(down?1080*patch:555)*Mathf.Sqrt(wool)*densityScale));
    for(int j=0;j<samples;j++){
     float x=Rand(),y=Rand();if(x+y>1){x=1-x;y=1-y;}
     float z=1-x-y;
     int root=x>y?(x>z?a:c):(y>z?b:c);
     var st=uv[a]*x+uv[b]*y+uv[c]*z;
     float l=length.GetPixelBilinear(st.x,st.y).r;
     var region=coat[a]*x+coat[b]*y+coat[c]*z;
     float bib=Mathf.SmoothStep(0,1,Mathf.Clamp01(region.x*1.65f));
     float skirt=Mathf.SmoothStep(0,1,Mathf.Clamp01(region.y*1.45f));
     float join=Mathf.Clamp01(bib+skirt);
     float threshold=.27f-.17f*bib-.10f*skirt;
     var anchor=pos[a]*x+pos[b]*y+pos[c]*z;
     if(down){if(l<.015f||anchor.y<unit*(humanoid?.16f:.10f))continue;}
     else if(l<threshold || anchor.y<unit*minAnchorY || Rand()>Mathf.Lerp(.87f*l,1,join))continue;
     var blend=new Root{a=a,b=b,c=c,x=x,y=y,z=z};
     var skinWeight=blend.Blend(weights);
     var n=(normals[a]*x+normals[b]*y+normals[c]*z).normalized;
     float thighHere=(humanoid&&!down)?(legW[a]*x+legW[b]*y+legW[c]*z):0f;
     float headHere=(humanoid&&!down)?(headW[a]*x+headW[b]*y+headW[c]*z):0f;
     if(humanoid && !down && thighHere>.15f && Mathf.Abs(anchor.x)<.22f*unit && n.x*Mathf.Sign(anchor.x)<-.10f)continue;
     var t=(Vector3)tangents[root];var bit=Vector3.Cross(n,t)*tangents[root].w;
     var tex=lay.GetPixelBilinear(st.x,st.y);
     float u=2*tex.r-1,v=2*tex.g-1;
     var axis=(t*u+bit*v+n*Mathf.Sqrt(Mathf.Max(0,1-u*u-v*v))).normalized;
     float size=reach*l;
     // Follow the coat down the sides instead of adding a radial halo.
     // The underside rolls into the floor during the stretch clip.
     float underside=.28f+.26f*join;
     if(!down && !humanoid && n.y< -underside)continue;
     var fall=Vector3.ProjectOnPlane(Vector3.down,n);
     var sweep=Vector3.ProjectOnPlane(Vector3.back,n);
     float drape=.76f+.32f*join;
     float flow=humanoid?1f:Mathf.SmoothStep(0,1,Mathf.Clamp01((n.y+underside)/.6f));
     size=(size+unit*(.005f+.017f*join)*wool)*(.32f+.68f*flow);
     axis=(axis+n*.09f+fall*drape+sweep*sweepScale).normalized;
     if(humanoid && !down){
      if(thighHere>.05f){
       float th=Mathf.Clamp01(thighHere);
       size*=Mathf.Lerp(1f,.72f,th);
       axis=(axis+fall*(.48f*th)).normalized;
      }
      if(headHere>.06f){
       float hd=Mathf.Clamp01(headHere*2.5f);
       size*=Mathf.Lerp(1f,.45f,hd);
       if(axis.y>-.12f)axis=new Vector3(axis.x,Mathf.Lerp(axis.y,-.18f,hd),axis.z).normalized;
      }
     }
     float phase=Rand()*90;
     // Fade into the short pile instead of stopping at a hard length threshold.
     float margin=Mathf.SmoothStep(0,1,Mathf.Clamp01((l-threshold)/.3f));
     float width=size*(.105f+.071f*Rand()+.026f*join)*Mathf.Lerp(.38f,1,margin)*widthScale;
     if(down){
      // Lift the tips out of the inner fold. Taper toward the paw and
      // retain the baked root colour as the arm rotates into the light.
      float inner=1-Mathf.SmoothStep(0,1,Mathf.Clamp01(n.x*Mathf.Sign(anchor.x)));
      size=unit*wool*Mathf.Lerp(.026f,.085f,Mathf.Clamp01(l*2+region.x*.45f))*(.45f+.55f*inner);
      axis=(n*.62f+axis*.48f+fall*.55f).normalized;
      width=size*(.10f+.065f*Rand())*widthScale;
      phase=-phase;
     }
     float spread=1+.09f*(2*Rand()-1);
     var lean=Vector3.Cross(axis,new Vector3(.53f,.81f,.23f))*(Rand()-.5f)*.42f;
     var shaft=(axis*spread+n*.10f+lean)*size*(1.04f+.14f*join);
     var bend=(fall*.28f+sweep*(humanoid?.08f:.15f))*size;
     if(anchor.y+shaft.y+bend.y<minTipY*unit)continue;
     if(humanoid && !down && thighHere>.20f && Mathf.Abs(anchor.x)>.03f*unit && Mathf.Sign(anchor.x)*(anchor.x+shaft.x+bend.x)<.02f*unit)continue;
     var rb=new Ribbon{blend=blend,skinWeight=skinWeight,anchor=anchor,shaft=shaft,bend=bend,normal=n,st=st,phase=phase,width=width};
     if(humanoid)target.Add(rb);
     else EmitRibbon(rb);
    }
   }
  }
  Grow(false);Grow(true);
  if(humanoid){
   // Deterministically stride-sample across the whole body and sleeves so no region goes bald.
   int total=bodyCands.Count+downCands.Count;
   if(total>0){
    int bodyQuota=total<=maxRibbons?bodyCands.Count:Mathf.RoundToInt((float)maxRibbons*bodyCands.Count/total);
    bodyQuota=Mathf.Clamp(bodyQuota,0,Mathf.Min(bodyCands.Count,maxRibbons));
    int downQuota=Mathf.Min(downCands.Count,maxRibbons-bodyQuota);
    void EmitSampled(List<Ribbon> cands,int quota){
     if(quota<=0 || cands.Count==0)return;
     if(quota>=cands.Count){foreach(var rb in cands)EmitRibbon(rb);return;}
     double step=(double)cands.Count/quota;
     for(int i=0;i<quota;i++)EmitRibbon(cands[(int)(i*step)]);
    }
    EmitSampled(bodyCands,bodyQuota);
    EmitSampled(downCands,downQuota);
   }
  }
  Object.DestroyImmediate(length);Object.DestroyImmediate(lay);
  if(roots.Count==0)return src;
  // Compact pruned Humanoid sit-contact ribbons out of vertices so no orphan vertices remain in BakeMesh.
  var sit=humanoid?AssetDatabase.LoadAssetAtPath<AnimationClip>(dir+"/Rabbit Sit.anim"):null;
  var sitDown=humanoid?AssetDatabase.LoadAssetAtPath<AnimationClip>(dir+"/Rabbit Sit Down.anim"):null;
  if(humanoid && (sit||sitDown)){
   var probe=new Mesh{indexFormat=UnityEngine.Rendering.IndexFormat.UInt32};
   probe.SetVertices(pos);probe.boneWeights=weights.ToArray();probe.bindposes=src.bindposes;
   probe.SetTriangles(src.GetTriangles(0),0);
   var copy=Object.Instantiate(skin.transform.root.gameObject);
   var baked=new Mesh();
   var contact=new bool[roots.Count/6];
   try{
    var check=copy.GetComponentInChildren<SkinnedMeshRenderer>();
    check.sharedMesh=probe;
    void CheckSit(AnimationClip clip,float time){
     clip.SampleAnimation(copy,Mathf.Min(clip.length,time));
     check.BakeMesh(baked);
     var points=baked.vertices;
     for(int i=original;i<points.Length;i++){
      float margin=tuft[i].w;
      if(check.transform.TransformPoint(points[i]).y<margin)contact[(i-original)/6]=true;
     }
    }
    if(sitDown)foreach(float t in new[]{0f,0.35f,0.70f,1.0f})CheckSit(sitDown,t);
    if(sit)CheckSit(sit,0f);
   }finally{Object.DestroyImmediate(copy);Object.DestroyImmediate(baked);Object.DestroyImmediate(probe);}
   var newPos=pos.GetRange(0,original);var newUv=uv.GetRange(0,original);
   var newNormals=normals.GetRange(0,original);var newTangents=tangents.GetRange(0,original);
   var newWeights=weights.GetRange(0,original);var newTuft=tuft.GetRange(0,original);
   var newRoots=new List<Root>(roots.Count);var newFaces=new List<int>(faces.Count);
   for(int r=0;r<contact.Length;r++){
    if(contact[r])continue;
    int oldBase=original+r*6;
    int newBase=newPos.Count;
    for(int k=0;k<6;k++){
     newPos.Add(pos[oldBase+k]);newUv.Add(uv[oldBase+k]);
     newNormals.Add(normals[oldBase+k]);newTangents.Add(tangents[oldBase+k]);
     newWeights.Add(weights[oldBase+k]);newTuft.Add(tuft[oldBase+k]);
     newRoots.Add(roots[r*6+k]);
    }
    for(int j=0;j<12;j++)newFaces.Add(faces[r*12+j]-oldBase+newBase);
   }
   if(newFaces.Count==0)return src;
   pos=newPos;uv=newUv;normals=newNormals;tangents=newTangents;
   weights=newWeights;tuft=newTuft;roots=newRoots;faces=newFaces;
  }
  var dst=new Mesh{name="UAM Fleece",indexFormat=UnityEngine.Rendering.IndexFormat.UInt32};
  dst.SetVertices(pos);dst.SetNormals(normals);dst.SetTangents(tangents);dst.SetUVs(0,uv);dst.SetUVs(1,tuft);
  dst.boneWeights=weights.ToArray();dst.bindposes=src.bindposes;dst.subMeshCount=src.subMeshCount+1;
  for(int i=0;i<src.subMeshCount;i++)dst.SetTriangles(src.GetTriangles(i),i);
  dst.SetTriangles(faces,src.subMeshCount);
  var dv=new Vector3[original];var dn=new Vector3[original];var dt=new Vector3[original];
  Vector3[] Extend(Vector3[] d){
   var all=new Vector3[pos.Count];d.CopyTo(all,0);
   for(int i=0;i<roots.Count;i++)all[original+i]=roots[i].At(d);
   return all;
  }
  for(int s=0;s<src.blendShapeCount;s++)for(int f=0;f<src.GetBlendShapeFrameCount(s);f++){
   src.GetBlendShapeFrameVertices(s,f,dv,dn,dt);
   dst.AddBlendShapeFrame(src.GetBlendShapeName(s),src.GetBlendShapeFrameWeight(s,f),Extend(dv),Extend(dn),Extend(dt));
  }
  dst.RecalculateBounds();
  // Sample installed animations on an isolated copy. Remove only ribbons
  // that cross the contact plane, retaining all original skin and shape indices.
  var stretch=humanoid?null:AssetDatabase.LoadAssetAtPath<AnimationClip>(dir+"/Rabbit Stretch.anim");
  var wash=humanoid?null:AssetDatabase.LoadAssetAtPath<AnimationClip>(dir+"/Rabbit Wash.anim");
  if(!humanoid && (stretch||wash)){
   var copy=Object.Instantiate(skin.transform.root.gameObject);
   var baked=new Mesh();
   try{
    var check=copy.GetComponentInChildren<SkinnedMeshRenderer>();
    check.sharedMesh=dst;
    var contact=new bool[roots.Count/6];
    void Check(AnimationClip clip,float time){
     clip.SampleAnimation(copy,Mathf.Min(clip.length,time));
     check.BakeMesh(baked);
     var points=baked.vertices;
     for(int i=original;i<points.Length;i++){
      float margin=tuft[i].w;
      if(points[i].y<margin)contact[(i-original)/6]=true;
     }
    }
    if(stretch)foreach(float t in new[]{2.1f,2.8f,3.2f,3.7f,4.4f})Check(stretch,t);
    // The folded haunch sits lower during washing than during extension.
    if(wash)foreach(float t in new[]{1.81f,2.2f,2.66f,3.35f})Check(wash,t);
    var kept=new List<int>(faces.Count);
    for(int i=0;i<contact.Length;i++)if(!contact[i])
     for(int j=0;j<12;j++)kept.Add(faces[i*12+j]);
    dst.SetTriangles(kept,src.subMeshCount);
   }finally{Object.DestroyImmediate(copy);Object.DestroyImmediate(baked);}
  }
  var shader=Shader.Find("USAGI.NETWORK/UAM Fleece");
  if(!shader||!shader.isSupported||ShaderUtil.ShaderHasError(shader))throw new System.Exception("UAM Fleece shader missing or unsupported");
  var mat=new Material(shader){name="UAM Fleece",mainTexture=materials[0].mainTexture};
  if(humanoid){
   mat.SetFloat("_Density",Mathf.Lerp(.40f,.58f,wool));
   mat.SetFloat("_RootFade",.32f);
   mat.SetFloat("_FaceFade",.75f);
   mat.SetFloat("_EdgePower",1.85f);
   mat.SetFloat("_ShadeMatch",1f);
  }else{
   mat.SetFloat("_Density",Mathf.Lerp(.44f,.63f,wool));
  }
  materials=materials.Concat(new[]{mat}).ToArray();
  dst=RigImporter.Save(dst,dir+"/UAM Fleece.asset");
  materials[materials.Length-1]=RigImporter.Save(mat,dir+"/UAM Fleece.mat");
  return dst;
 }
}
}
