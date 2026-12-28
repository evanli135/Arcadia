#version 100
precision highp float;
varying lowp vec3 pigment;
varying highp vec3 surface;
varying highp vec3 receiver;
uniform sampler2D SunMap;
uniform vec4 sunProjection;
// Sunlight, half-tone and shade: a scale and a lift for each. They share the
// pigment's precision so drivers that honor it round as they always have.
uniform lowp vec3 tone[6];
uniform lowp vec3 shadeFill;
// Position and inner radius, color, then outer radius and falloff power.
#define LAMPS 24
uniform vec4 lampAt[LAMPS];
uniform vec3 lampColor[LAMPS];
uniform vec2 lampFade[LAMPS];
uniform float lampCount;
// Regions define AIR for fog and for lamps that light a surface's own color.
// Onkeion leaves it out, so its shader is the one it has always had.
#ifdef AIR
uniform float lampPaint;
// Where the walker's eye is. Start, end, most and mist; color and mist height.
uniform vec3 eye;
uniform vec4 fog;
uniform vec4 fogColor;
#endif

float coverage(vec2 cell,float y){
    vec2 bytes=texture2D(SunMap,(cell+0.5)/sunProjection.w).rg;
    float h=dot(bytes,vec2(65.28,0.255))-8.0;
    return smoothstep(0.025,0.085,h-y);
}
float sunlightBlocked(){
    vec2 q=(receiver.xz-receiver.y*sunProjection.xy)/sunProjection.z+0.5;
    if(any(lessThan(q,vec2(0.001)))||any(greaterThan(q,vec2(0.999))))return 0.0;
    vec2 pixel=q*sunProjection.w-0.5;
    vec2 cell=floor(pixel+0.5), f=pixel-cell;
    // Smooth only visibility. A quadratic kernel keeps the image itself sharp.
    float sum=0.0;
    for(int i=-1;i<=1;i++){
        for(int j=-1;j<=1;j++){
            vec2 offset=vec2(float(i),float(j));
            vec2 d=abs(offset-f);
            vec2 w=mix(0.75-d*d,0.5*(1.5-d)*(1.5-d),step(vec2(0.5),d));
            sum+=w.x*w.y*coverage(cell+offset,receiver.y);
        }
    }
    return sum;
}

float hash(vec2 p){
    vec3 q=fract(vec3(p.xyx)*vec3(0.1031,0.1030,0.0973));
    q+=dot(q,q.yzx+33.33);
    return fract((q.x+q.y)*q.z);
}
float dab(vec2 p){
    vec2 i=floor(p), f=fract(p);
    f=f*f*(3.0-2.0*f);
    return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),
               mix(hash(i+vec2(0,1)),hash(i+1.0),f.x),f.y);
}
// Interpolate through a volume so side walls cannot stretch a 2D projection.
float paintVolume(vec3 p){
    float layer=floor(p.z);
    vec2 offset=vec2(11.0,37.0);
    return mix(dab(p.xy+layer*offset),dab(p.xy+(layer+1.0)*offset),
               smoothstep(0.0,1.0,fract(p.z)));
}
void main(){
    // Project brush marks from the rest pose so wind carries the paint with it.

    float distanceFade=1.0-smoothstep(12.0,39.0,1.0/gl_FragCoord.w);
    float under=paintVolume(surface*vec3(1.6,3.5,1.8));
    float stroke=paintVolume(surface*vec3(4.0,9.0,5.0)+under*1.7);
    // Brush marks are kept faint so that shapes, not texture, carry the picture.
    float paint=(under-0.5)*0.06+(smoothstep(0.37,0.62,stroke)-0.5)*0.018;
    float band=sunlightBlocked();
    // Keep visibility independent of paint.
    float value=dot(pigment,vec3(0.27,0.62,0.11));
    vec3 sun=pigment*tone[0]+tone[1];
    vec3 dusk=pigment*tone[2]+tone[3];
    vec3 shade=pigment*tone[4]+tone[5];
    shade+=shadeFill*(1.0-value);
    vec3 c=mix(sun,dusk,smoothstep(0.08,0.48,band));
    c=mix(c,shade,smoothstep(0.48,0.94,band));
    // Lamps add their color on top of sun or shade.
    for(int i=0;i<LAMPS;i++){
        if(float(i)>=lampCount)break;
        float near=1.0-smoothstep(lampAt[i].w,lampFade[i].x,length(surface-lampAt[i].xyz));
        vec3 lamp=lampColor[i]*mix(near,near*near,lampFade[i].y);
#ifdef AIR
        lamp*=mix(vec3(1.0),pigment*1.5+0.12,lampPaint);
#endif
        c+=lamp;
    }
    c+=distanceFade*paint*(0.45+0.55*c);
    // Grade for depth. Near things get deeper darks. Far things
    // lose a third of their color, so they sit back and the
    // foreground reads against them.
    float far=smoothstep(8.0,40.0,1.0/gl_FragCoord.w);
    // A power curve deepens darks and midtones and leaves the lights alone,
    // so pale places do not bleach.
    c=pow(clamp(c,0.0,1.0),vec3(mix(1.45,1.0,far)))*mix(1.07,1.0,far);
    float grey=dot(c,vec3(0.27,0.62,0.11));
    c=mix(vec3(grey),c,mix(1.08,0.68,far));
#ifdef AIR
    // Distance fog, and mist that pools on low ground a little way off.
    float away=length(receiver-eye);
    float veil=fog.z*smoothstep(fog.x,fog.y,away);
    float low=clamp(1.0-receiver.y/fogColor.w,0.0,1.0);
    veil=max(veil,fog.w*low*smoothstep(3.0,24.0,away));
    c=mix(c,fogColor.rgb,veil);
#endif
    gl_FragColor=vec4(c,1.0);
}
