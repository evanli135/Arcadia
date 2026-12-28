#version 100
precision highp float;
varying lowp vec3 pigment;
varying highp vec3 surface;
varying highp vec3 receiver;
uniform sampler2D SunMap;
uniform vec4 sunProjection;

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
    float paint=(under-0.5)*0.10+(smoothstep(0.37,0.62,stroke)-0.5)*0.034;
    float band=sunlightBlocked();
    // Honey sunlight, rose half-tone and indigo shade. Keep visibility independent of paint.
    float value=dot(pigment,vec3(0.27,0.62,0.11));
    vec3 sun=pigment*vec3(1.065,1.025,0.94)+vec3(0.028,0.012,0.002);
    vec3 dusk=pigment*vec3(0.88,0.83,0.92)+vec3(0.038,0.028,0.042);
    vec3 shade=pigment*vec3(0.68,0.70,0.87)+vec3(0.036,0.036,0.070);
    shade+=vec3(0.012,0.023,0.033)*(1.0-value);
    vec3 c=mix(sun,dusk,smoothstep(0.08,0.48,band));
    c=mix(c,shade,smoothstep(0.48,0.94,band));
    // Reflected amber light around the sacred sheaf and the gilded pediment.
    vec3 altar=surface-vec3(-3.0,2.6,-13.25);
    float amber=1.0-smoothstep(0.3,3.35,length(altar));
    float gold=1.0-smoothstep(0.25,1.6,length(surface-vec3(-3.0,5.2,-12.75)));
    c+=vec3(0.47,0.239,0.041)*(amber*amber+gold*0.72);
    c+=distanceFade*paint*(0.45+0.55*c);
    gl_FragColor=vec4(c,1.0);
}
