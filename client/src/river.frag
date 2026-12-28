#version 100
precision highp float;
varying highp vec3 point;
uniform float clock;
uniform vec4 channel;
float hash(vec2 p){
 vec3 a=fract(p.xyx*vec3(0.1031,0.1030,0.0973));
 a+=dot(a,a.yzx+33.33);
 return fract((a.x+a.y)*a.z);
}
float noise(vec2 p){
 vec2 i=floor(p), f=fract(p);
 f=f*f*(3.0-2.0*f);
 return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+1.0),f.x),f.y);
}
void main(){
 float edge=min(channel.x-point.x,point.x-channel.y);
 vec2 p=vec2(point.x,point.z-clock*channel.w);
 float wave=point.y-channel.z;
 p.x+=0.25*sin(p.y*0.85+p.x*1.3)+0.18*sin(p.y*2.1);
 float streak=noise(p*vec2(4.,0.9));
 float ripple=noise(p*vec2(13.,2.8)+clock*0.42);
 vec3 c=mix(vec3(0.13,0.81,0.76),vec3(0.055,0.29,0.55),smoothstep(0.,12.,edge));
 c+=vec3(0.11,0.24,0.23)*(wave*2.2+streak-0.36);
 float foam=smoothstep(0.79,0.89,streak*0.66+ripple*0.34+wave*0.97);
 foam=max(foam,1.-smoothstep(0.01,0.27,edge-streak*0.44));
 c=mix(c,vec3(0.87,1.,0.96),foam);
 c+=vec3(0.88,0.66,0.33)*smoothstep(0.82,0.98,ripple+wave*0.51);
 gl_FragColor=vec4(c,1.);
}
