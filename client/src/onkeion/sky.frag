#version 100
precision highp float;
varying highp vec3 ray;
varying lowp vec3 base;
uniform vec3 sun;
uniform float seconds;
uniform vec3 zenith;
// Brightness of the stars and of Lyra.
uniform vec2 night;
// Cloud bodies low and high, thin edges, sunward rim.
uniform vec3 cloud[4];
uniform float cloudAmount;
float hash(vec2 p){
    vec3 a=fract(p.xyx*vec3(0.1031,0.1030,0.0973));
    a+=dot(a,a.yzx+33.33);
    return fract((a.x+a.y)*a.z);
}
float noise(vec2 p){
    vec2 i=floor(p),f=fract(p);
    f=f*f*(3.0-2.0*f);
    return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),
               mix(hash(i+vec2(0,1)),hash(i+1.0),f.x),f.y);
}
float billow(vec2 p){
    return noise(p)*0.58+noise(p*2.1)*0.28+noise(p*4.3)*0.115+noise(p*9.1)*0.025;
}
// Paint Lyra directly into the sky before cloud compositing.
float segment(vec2 p,vec2 a,vec2 b){
    vec2 v=b-a;
    return length(p-a-v*clamp(dot(p-a,v)/dot(v,v),0.0,1.0));
}
float spark(vec2 p){
    return 1.0-smoothstep(0.08,0.54,length(p))+0.42*exp(-2.0*length(p));
}
vec3 lyra(vec3 d){
    vec3 n=normalize(vec3(-0.34,0.63,-1.0));
    if(dot(d,n)<0.994)return vec3(0.);
    vec3 u=normalize(cross(n,vec3(0,1,0)));
    vec2 p=vec2(dot(d,u),dot(d,cross(u,n)))*170.0/dot(d,n);
    vec2 a=vec2(-11,7),b=vec2(-5,8),c=vec2(-4,3),e=vec2(4,4),f=vec2(10,-6),g=vec2(2,-7);
    float dist=min(segment(p,a,b),min(segment(p,b,c),segment(p,c,a)));
    dist=min(dist,min(min(segment(p,c,e),segment(p,e,f)),min(segment(p,f,g),segment(p,g,c))));
    float stars=spark((p-a)*0.55)+spark(p-b)+spark(p-c)+spark(p-e)+spark(p-f)+spark(p-g);
    return vec3(1.0,0.87,0.64)*(0.22*(1.0-smoothstep(0.0,0.22,dist))+stars);
}
void main(){
    if(length(ray)<180.0){gl_FragColor=vec4(base,1.);return;}
    vec3 d=normalize(ray);
    float r=distance(d,sun);
    float h=max(d.y,0.0);
    vec3 color=mix(base,zenith,smoothstep(0.38,0.98,h)*0.95);
    // Celestial dust in a tilted band overhead.
    vec2 stars=d.xz/(1.0+h)*152.0;
    float id=hash(floor(stars));
    float star=1.0-smoothstep(0.01,0.115,length(fract(stars)-0.5));
    float veil=1.0-smoothstep(0.0,0.45,abs(dot(d,vec3(0.77,0.33,-0.55))));
    color+=night.x*veil*vec3(0.22,0.09,0.20)*billow(d.xz*8.0);
    color+=night.x*star*step(0.954-0.07*veil,id)*smoothstep(0.22,0.56,h)*(0.62+0.23*sin(seconds*1.3+id*521.0));
    color+=night.y*lyra(d);
    // Two painted cloud decks share the wind, with gold on the sunward edges.
    for(int i=0;i<2;i++){
        float layer=float(i);
        vec2 p=d.xz/(h+0.13)*(2.05+layer*1.7)+vec2(9.4*layer-seconds*(0.012+0.009*layer),2.1);
        float n=billow(p);
        float light=billow(p+normalize(sun.xz)*0.085);
        float coverage=smoothstep(0.521,0.623,n)*smoothstep(0.08,0.25,h)*smoothstep(0.09,0.22,r);
        vec3 body=mix(cloud[0],cloud[1],smoothstep(0.22,0.83,h));
        body=mix(body,cloud[2],0.64*(1.0-smoothstep(0.555,0.685,n)));
        body=mix(body,cloud[3],0.82*smoothstep(0.015,0.135,n-light));
        color=mix(color,body,cloudAmount*coverage*(1.0-layer*0.08));
    }
    gl_FragColor=vec4(color,1.0);
}
