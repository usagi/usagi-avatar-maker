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
// Built-in pipeline. A translucent guard coat over the lilToon undercoat.
// It takes the light of the world the way lilToon lights the undercoat, so the two match under any light.
// Rest-space coordinates follow the skinned ribbons, including corrective frames.
Shader "USAGI.NETWORK/UAM Fleece" {
 Properties { _MainTex ("Coat", 2D) = "white" {}
  _Density ("Density", Range(0,1)) = .67
  _RootFade ("Root Fade", Range(0,0.5)) = 0
  _FaceFade ("Face Fade", Range(0,1)) = 0
  _EdgePower ("Edge Softness", Range(1,3)) = 1.3
  _ShadeMatch ("Shade Match", Range(0,1)) = 0 }
 SubShader {
  Tags { "Queue"="Transparent+20" "RenderType"="Transparent" "DisableBatching"="True" }
  CGINCLUDE
   // Share of the light a strand shows, from facing away from the key to facing it, set to the skin's own shade.
   float strandShade(float ndl){
    float hl=saturate(ndl*.5+.5), mask=smoothstep(.30,.92,hl);
    return .147*lerp(.72,1,mask)+.76*saturate(ndl*.70+.30)*lerp(.55,1,mask);
   }
  ENDCG
  Pass {
   Tags { "LightMode"="ForwardBase" }
   ZWrite Off Cull Off Blend SrcAlpha OneMinusSrcAlpha, One OneMinusSrcAlpha
   CGPROGRAM
   #pragma vertex vert
   #pragma fragment frag
   #pragma target 3.5
   #include "UnityCG.cginc"
   #include "Lighting.cginc"
   #include "UAMLightVolumes.cginc"
   sampler2D _MainTex;
   float _Density;
   float _RootFade;
   float _FaceFade;
   float _EdgePower;
   float _ShadeMatch;
   struct Input {float4 vertex:POSITION;float3 normal:NORMAL;float4 tangent:TANGENT;float2 uv:TEXCOORD0;float4 tuft:TEXCOORD1;};
   struct Output {float4 pos:SV_POSITION;float2 uv:TEXCOORD0;float4 tuft:TEXCOORD1;float3 light:TEXCOORD2;float3 glint:TEXCOORD3;float viewFade:TEXCOORD4;};
   // The light of the world as lilToon reads it for the skin: one way and one colour for the whole body.
   // A VRChat world may light avatars by VRC Light Volumes; its light probes can then hold another colour.
   void worldLight(float3 p,float3 eye,out float3 key,out float3 ambient){
    bool volumes=_UdonLightVolumeEnabled>0;
    float3 base=float3(unity_SHAr.w,unity_SHAg.w,unity_SHAb.w), r=unity_SHAr.xyz, g=unity_SHAg.xyz, b=unity_SHAb.xyz;
    if(volumes) LightVolumeSH(p,base,r,g,b);
    float3 way=(r+g+b)/3;
    #if defined(UNITY_COLORSPACE_GAMMA)
     float sun=dot(_LightColor0.rgb,float3(.22,.707,.071));
    #else
     float sun=dot(_LightColor0.rgb,float3(.0396819152,.458021790,.00609653955));
    #endif
    key=normalize(float3(way.x,abs(way.y),way.z)+_WorldSpaceLightPos0.xyz*sun+float3(.001,.002,.001));
    float3 at=volumes ? eye : key;
    ambient=base+float3(dot(r,at),dot(g,at),dot(b,at));
    if(!volumes){
     float4 q=at.xyzz*at.yzzx;
     ambient+=float3(dot(unity_SHBr,q),dot(unity_SHBg,q),dot(unity_SHBb,q))+unity_SHC.rgb*(at.x*at.x-at.y*at.y);
    }
    #if defined(UNITY_COLORSPACE_GAMMA)
     ambient=LinearToGammaSpace(ambient);
    #endif
   }
   Output vert(Input v){
    Output o;
    float3 p=mul(unity_ObjectToWorld,v.vertex).xyz;
    float3 n=normalize(UnityObjectToWorldNormal(v.normal));
    float3 t=UnityObjectToWorldDir(v.tangent.xyz);
    float3 eye=normalize(lerp(UnityWorldSpaceViewDir(p),UNITY_MATRIX_V[2].xyz,unity_OrthoParams.w));
    float3 across=cross(t,eye);
    float scale=length(mul((float3x3)unity_ObjectToWorld,v.tangent.xyz));
    p+=across*rsqrt(max(.055,dot(across,across)))*v.tuft.x*v.tuft.w*scale;
    o.pos=UnityWorldToClipPos(p);
    o.uv=v.uv;o.tuft=v.tuft;
    float ndv=abs(dot(n,eye));
    o.viewFade=1-_FaceFade*smoothstep(.28,.86,ndv);
    float3 key, ambient;
    if(_ShadeMatch>1e-4) worldLight(p,eye,key,ambient);
    else { key=normalize(UnityWorldSpaceLightDir(p)+1e-6); ambient=max(0,ShadeSH9(float4(n,1))); }
    float ndl=dot(n,key);
    float lit=saturate(ndl);
    // The baked coat includes occlusion. Scatter some key light through
    // the fleece even when probe data is absent in a batch render.
    float wrap=saturate(.55+.45*ndl);
    float3 legacyLight=.36*ambient+(.28+.55*wrap)*_LightColor0.rgb;
    // Negative phases identify the diffuse sleeve down in the same draw.
    float down=v.tuft.z<0 ? 1 : 0;
    legacyLight+=down*.25*(1-wrap)*_LightColor0.rgb;
    // Blend toward lilToon half-Lambert shading so backlit ribbons match the undercoat.
    float hl=saturate(ndl*.5+.5);
    float3 matchLight=clamp(_LightColor0.rgb+ambient,.05,1)*(strandShade(ndl)+.12*(1-ndv)*(.35+.65*hl));
    o.light=lerp(legacyLight,matchLight,_ShadeMatch);
    float h=dot(t,normalize(eye+key+1e-6));
    o.glint=.065*lit*pow(saturate(1-h*h),12)*_LightColor0.rgb;
    return o;
   }
   float4 frag(Output i):SV_Target {
    float edge=saturate(abs(i.tuft.x)), layer=i.tuft.y;
    float phase=i.tuft.x*13+i.tuft.z+sin(i.tuft.z+layer*3);
    float detail=sin(phase)*(1-smoothstep(1.3,3.5,fwidth(phase)));
    float rootFade=_RootFade>1e-4 ? smoothstep(0,_RootFade,layer) : 1;
    float coverage=pow(max(0,1-edge),_EdgePower)*rootFade*(1-smoothstep(.51,1,layer))*i.viewFade;
    float3 color=tex2Dlod(_MainTex,float4(i.uv,0,0)).rgb;
    float dark=1-smoothstep(.008,.08,max(color.r,max(color.g,color.b)));
    float3 rgb=color*i.light*(.96+.075*detail)+dark*i.glint;
    return float4(rgb,saturate(_Density*coverage*(.92+.08*detail)));
   }
   ENDCG
  }
  Pass {
   Tags { "LightMode"="ForwardAdd" }
   ZWrite Off Cull Off Blend One One, Zero One BlendOp Max, Add
   CGPROGRAM
   #pragma vertex vertAdd
   #pragma fragment fragAdd
   #pragma multi_compile_fwdadd
   #pragma target 3.0
   #include "UnityCG.cginc"
   #include "Lighting.cginc"
   #include "AutoLight.cginc"
   sampler2D _MainTex;
   float _Density;
   float _RootFade;
   float _FaceFade;
   float _EdgePower;
   float _ShadeMatch;
   struct Input {float4 vertex:POSITION;float3 normal:NORMAL;float4 tangent:TANGENT;float2 uv:TEXCOORD0;float4 tuft:TEXCOORD1;};
   struct AddOutput {
    float4 pos:SV_POSITION;
    float2 uv:TEXCOORD0;
    float4 tuft:TEXCOORD1;
    float3 wpos:TEXCOORD2;
    float3 wn:TEXCOORD3;
    float viewFade:TEXCOORD4;
    UNITY_LIGHTING_COORDS(5,6)
   };
   AddOutput vertAdd(Input v){
    AddOutput o;
    float3 p=mul(unity_ObjectToWorld,v.vertex).xyz;
    float3 n=normalize(UnityObjectToWorldNormal(v.normal));
    float3 t=UnityObjectToWorldDir(v.tangent.xyz);
    float3 eye=normalize(lerp(UnityWorldSpaceViewDir(p),UNITY_MATRIX_V[2].xyz,unity_OrthoParams.w));
    float3 across=cross(t,eye);
    float scale=length(mul((float3x3)unity_ObjectToWorld,v.tangent.xyz));
    p+=across*rsqrt(max(.055,dot(across,across)))*v.tuft.x*v.tuft.w*scale;
    o.pos=UnityWorldToClipPos(p);
    o.uv=v.uv;o.tuft=v.tuft;o.wpos=p;o.wn=n;
    o.viewFade=1-_FaceFade*smoothstep(.28,.86,abs(dot(n,eye)));
    UNITY_TRANSFER_LIGHTING(o,v.uv);
    return o;
   }
   float4 fragAdd(AddOutput i):SV_Target {
    if(_ShadeMatch<=1e-4)return 0;
    float edge=saturate(abs(i.tuft.x)), layer=i.tuft.y;
    float phase=i.tuft.x*13+i.tuft.z+sin(i.tuft.z+layer*3);
    float detail=sin(phase)*(1-smoothstep(1.3,3.5,fwidth(phase)));
    float rootFade=_RootFade>1e-4 ? smoothstep(0,_RootFade,layer) : 1;
    float coverage=pow(max(0,1-edge),_EdgePower)*rootFade*(1-smoothstep(.51,1,layer))*i.viewFade;
    float3 ldir=normalize(UnityWorldSpaceLightDir(i.wpos)+1e-6);
    float ndl=dot(normalize(i.wn),ldir);
    UNITY_LIGHT_ATTENUATION(atten,i,i.wpos);
    // Keep the brighter light, as lilToon does on the skin: a faint lamp then leaves both alone. The strands
    // cover the lamplight already on the skin, so all but their thin edges give it back in full.
    float3 addLight=min(_LightColor0.rgb*atten,1)*strandShade(ndl);
    float3 color=tex2Dlod(_MainTex,float4(i.uv,0,0)).rgb;
    float alpha=saturate(_Density*coverage*(.92+.08*detail))*_ShadeMatch;
    return float4(color*addLight*(.96+.075*detail)*saturate(alpha*10),0);
   }
   ENDCG
  }
 }
}
