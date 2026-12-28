#version 100
precision highp float;
varying highp vec2 uv;
uniform sampler2D Texture;
uniform vec2 pixel;

// The paper stays still as the camera moves.
float grain(vec2 p){
    vec3 q=fract(vec3(p.xyx)*vec3(0.1031,0.1030,0.0973));
    q+=dot(q,q.yzx+33.33);
    return fract((q.x+q.y)*q.z)-0.5;
}
float noise(vec2 p){
    vec2 a=floor(p), f=fract(p);
    f=f*f*(3.0-2.0*f);
    return mix(mix(grain(a),grain(a+vec2(1,0)),f.x),
               mix(grain(a+vec2(0,1)),grain(a+1.0),f.x),f.y);
}
float lum(vec3 c){return dot(c,vec3(0.27,0.62,0.11));}
void main(){
    vec2 p=gl_FragCoord.xy;
    float tooth=grain(p);
    float pool=noise(p*0.043)+0.52*noise(p*0.13);
    // Sample exact pixel centers. Confine paper variation to color.
    vec3 c=texture2D(Texture,uv).rgb;
    vec2 x=vec2(pixel.x,0.0), y=vec2(0.0,pixel.y);
    vec3 east=texture2D(Texture,uv+x).rgb, west=texture2D(Texture,uv-x).rgb;
    vec3 north=texture2D(Texture,uv+y).rgb, south=texture2D(Texture,uv-y).rgb;
    vec3 neighbors=0.25*(east+west+north+south);
    // Ink the dark side of coherent contours. Opposite samples reject fine speckles.
    float contrast=length(vec2(lum(east-west),lum(north-south)));
    float ink=smoothstep(0.12,0.39,contrast)*smoothstep(0.005,0.073,lum(neighbors-c));
    // Limit local contrast enhancement to avoid ringing on thin silhouettes.
    float detail=lum(c-neighbors);
    float strength=0.36*(1.0-smoothstep(0.055,0.23,abs(detail)));
    c+=clamp(detail*strength,-0.026,0.026);
    c=mix(vec3(lum(c)),c,1.18);
    c+=vec3(0.056,0.047,0.098)*(1.0-lum(c));
    c+=(pool*0.023+tooth*0.014+noise(p*0.52)*0.009)*(1.0-0.46*c);
    c=mix(c,vec3(0.095,0.069,0.18),ink*0.66);
    gl_FragColor=vec4(c,1.0);
}
