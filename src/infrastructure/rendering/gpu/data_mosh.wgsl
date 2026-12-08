struct Uniforms { viewport_time: vec4<f32>, parameters: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var image: texture_2d<f32>;
@group(0) @binding(2) var previous_image: texture_2d<f32>;
@group(0) @binding(3) var image_sampler: sampler;
@group(0) @binding(4) var previous_output: texture_2d<f32>;
fn luma(color: vec3<f32>) -> f32 { return dot(color, vec3<f32>(0.2126, 0.7152, 0.0722)); }
fn coordinate(point: vec2<f32>) -> vec2<i32> {
    return vec2<i32>(clamp(point, vec2<f32>(0.0), u.viewport_time.xy - 1.0));
}
@fragment
fn fragment(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let current = textureLoad(image, vec2<i32>(position.xy), 0);
    let mix_amount = u.parameters[0].x;
    if mix_amount <= 0.0 || u.parameters[1].w < 0.5 || u.parameters[1].z >= 0.5 {
        return current;
    }
    let block = max(4.0, round(u.parameters[0].z));
    let center = (floor(position.xy / block) + 0.5) * block;
    // Each block shares these samples through the texture cache. A bounded
    // brightness-gradient estimate avoids a per-pixel motion-search loop.
    let now = textureLoad(image, coordinate(center), 0).rgb;
    let before = textureLoad(previous_image, coordinate(center), 0).rgb;
    let radius = max(1.0, block * 0.5);
    let dx = luma(textureLoad(previous_image, coordinate(center + vec2<f32>(radius, 0.0)), 0).rgb)
        - luma(textureLoad(previous_image, coordinate(center - vec2<f32>(radius, 0.0)), 0).rgb);
    let dy = luma(textureLoad(previous_image, coordinate(center + vec2<f32>(0.0, radius)), 0).rgb)
        - luma(textureLoad(previous_image, coordinate(center - vec2<f32>(0.0, radius)), 0).rgb);
    let gradient = vec2<f32>(dx, dy) / (2.0 * radius);
    let threshold = u.parameters[1].x;
    let change = smoothstep(threshold, threshold + 0.05, length(now - before) * 0.57735);
    let estimate = -(luma(now) - luma(before)) * gradient / (dot(gradient, gradient) + 0.0001);
    let motion = clamp(estimate, vec2<f32>(-block), vec2<f32>(block)) * u.parameters[0].w * change;
    let uv = clamp((position.xy - motion) / u.viewport_time.xy,
        0.5 / u.viewport_time.xy, 1.0 - 0.5 / u.viewport_time.xy);
    let history = textureSampleLevel(previous_output, image_sampler, uv, 0.0);
    var feedback = pow(u.parameters[0].y, max(0.0001, u.parameters[2].x * 60.0));
    if u.parameters[1].y >= 0.5 { feedback = 1.0; }
    return mix(current, history, mix_amount * feedback);
}
