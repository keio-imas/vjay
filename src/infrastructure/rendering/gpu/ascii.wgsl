// Luminance selects one of ten original 5x7 ASCII glyphs: " .:-=+*#%@".
// The glyph table lives in shader constants. No font rasterization or readback.
struct Uniforms { viewport_time: vec4<f32>, parameters: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(3) var image_sampler: sampler;
const GLYPHS = array<vec2<u32>, 10>(
    vec2<u32>(0u, 0u),
    vec2<u32>(134217728u, 1u),
    vec2<u32>(138416256u, 0u),
    vec2<u32>(1015808u, 0u),
    vec2<u32>(32537600u, 0u),
    vec2<u32>(139432064u, 0u),
    vec2<u32>(720353952u, 0u),
    vec2<u32>(2515893578u, 2u),
    vec2<u32>(416354675u, 0u),
    vec2<u32>(2212165166u, 7u)
);

@fragment
fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let amount = u.parameters[1].w;
    if amount <= 0.0 { return textureLoad(image, vec2<i32>(position.xy), 0); }
    let cell = vec2<f32>(max(4.0, round(u.parameters[0].x)),
        max(4.0, round(u.parameters[0].x * u.parameters[0].y)));
    let center = (floor(position.xy / cell) + 0.5) * cell;
    // Neighbouring fragments reuse the same cell sample through the texture cache.
    let source = textureSampleLevel(image, image_sampler,
        min(center, u.viewport_time.xy - 0.5) / u.viewport_time.xy, 0.0);
    var light = clamp((dot(source.rgb, vec3<f32>(0.2126, 0.7152, 0.0722)) - 0.5)
        * u.parameters[0].z + 0.5 + u.parameters[0].w, 0.0, 1.0);
    if u.parameters[1].y >= 0.5 { light = 1.0 - light; }
    let glyph = GLYPHS[u32(round(light * 9.0))];
    let pixel = vec2<u32>(floor(fract(position.xy / cell) * vec2<f32>(6.0, 8.0)));
    var ink = 0.0;
    if pixel.x < 5u && pixel.y < 7u {
        let bit = pixel.y * 5u + pixel.x;
        let word = select(glyph.x, glyph.y, bit >= 32u);
        ink = f32((word >> (bit % 32u)) & 1u);
    }
    var color = source.rgb;
    let mode = u32(round(u.parameters[1].x));
    if mode == 1u { color = vec3<f32>(1.0); }
    if mode == 2u { color = vec3<f32>(0.2, 1.0, 0.35); }
    if mode == 3u { color = vec3<f32>(1.0, 0.65, 0.15); }
    let result = vec4<f32>(color * ink,
        source.a * mix(u.parameters[1].z, 1.0, ink));
    if amount >= 1.0 { return result; }
    return mix(textureLoad(image, vec2<i32>(position.xy), 0), result, amount);
}
