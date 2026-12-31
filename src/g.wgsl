// One uniform for every shader.
struct G {
    vp:mat4x4f,         // world to clip
    inv:mat4x4f,        // clip to world
    sun:mat4x4f,        // world to shadow map
    eye:vec4f,          // camera position, w = seconds on the scene's clock
    light:vec4f,        // direction to the key light, w = metres per shadow texel
    res:vec4f,          // width, height, frame, tan(vertical fov / 2)
    lens:vec4f,         // focus, aperture, exposure, bloom
    p:array<vec4f,8>,   // Scene::params. p[7] = sample, samples, fov, blur
}
@group(0) @binding(0) var<uniform> g:G;
