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
// Rest-space coordinates follow the skinned ribbons, including corrective frames.
Shader "USAGI.NETWORK/UAM Fleece" {
 Properties { _MainTex ("Coat", 2D) = "white" {}
  _Density ("Density", Range(0,1)) = .67 }
 SubShader {
  Tags { "Queue"="Transparent+20" "RenderType"="Transparent" "DisableBatching"="True" }
  Pass {
   Tags { "LightMode"="ForwardBase" }
   ZWrite Off Cull Off Blend SrcAlpha OneMinusSrcAlpha, One OneMinusSrcAlpha
   CGPROGRAM
   #pragma vertex vert
   #pragma fragment frag
   #pragma target 3.0
   #include "UnityCG.cginc"
   #include "Lighting.cginc"
   sampler2D _MainTex;
   float _Density;
   struct Input {float4 vertex:POSITION;float3 normal:NORMAL;float4 tangent:TANGENT;float2 uv:TEXCOORD0;float4 tuft:TEXCOORD1;};
   struct Output {float4 pos:SV_POSITION;float2 uv:TEXCOORD0;float4 tuft:TEXCOORD1;float3 light:TEXCOORD2;float3 glint:TEXCOORD3;};
   Output vert(Input v){
    Output o;
    float3 p=mul(unity_ObjectToWorld,v.vertex).xyz;
    float3 n=UnityObjectToWorldNormal(v.normal);
    float3 t=UnityObjectToWorldDir(v.tangent.xyz);
    float3 eye=normalize(lerp(UnityWorldSpaceViewDir(p),UNITY_MATRIX_V[2].xyz,unity_OrthoParams.w));
    float3 across=cross(t,eye);
    float scale=length(mul((float3x3)unity_ObjectToWorld,v.tangent.xyz));
    p+=across*rsqrt(max(.055,dot(across,across)))*v.tuft.x*v.tuft.w*scale;
    o.pos=UnityWorldToClipPos(p);
    o.uv=v.uv;o.tuft=v.tuft;
    float3 key=normalize(UnityWorldSpaceLightDir(p)+1e-6);
    float lit=saturate(dot(n,key));
    float3 ambient=max(0,ShadeSH9(float4(n,1)));
    // The baked coat includes occlusion. Scatter some key light through
    // the fleece even when probe data is absent in a batch render.
    float wrap=saturate(.55+.45*dot(n,key));
    o.light=.36*ambient+(.28+.55*wrap)*_LightColor0.rgb;
    // Negative phases identify the diffuse sleeve down in the same draw.
    float down=v.tuft.z<0 ? 1 : 0;
    o.light+=down*.25*(1-wrap)*_LightColor0.rgb;
    float h=dot(t,normalize(eye+key+1e-6));
    o.glint=.065*lit*pow(saturate(1-h*h),12)*_LightColor0.rgb;
    return o;
   }
   float4 frag(Output i):SV_Target {
    float edge=saturate(abs(i.tuft.x)), layer=i.tuft.y;
    float phase=i.tuft.x*13+i.tuft.z+sin(i.tuft.z+layer*3);
    float detail=sin(phase)*(1-smoothstep(1.3,3.5,fwidth(phase)));
    float coverage=pow(1-edge,1.3)*(1-smoothstep(.51,1,layer));
    float3 color=tex2Dlod(_MainTex,float4(i.uv,0,0)).rgb;
    float dark=1-smoothstep(.008,.08,max(color.r,max(color.g,color.b)));
    float3 rgb=color*i.light*(.96+.075*detail)+dark*i.glint;
    return float4(rgb,saturate(_Density*coverage*(.92+.08*detail)));
   }
   ENDCG
  }
 }
}
