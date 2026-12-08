// Paste into a VJAY GLSL fragment node. No additional uniforms are required.
// Axis-aligned rectangles; movement is limited to right, up, left or down.
const int MAX_RECTS = 24;
const float DENSITY = 0.8;
const float SPEED = 1.0;
const bool RANDOM_COLOR = false;
const vec2 MIN_SIZE = vec2(0.025, 0.015);
const vec2 MAX_SIZE = vec2(0.32, 0.24);

vec4 random4(vec2 seed) {
    vec4 p = fract(vec4(seed.xy, seed.yx) * vec4(0.1031, 0.1030, 0.0973, 0.1099));
    p += dot(p, p.wzxy + 33.33);
    return fract((p.xxyz + p.yzzw) * p.zywx);
}

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 resolution = max(iResolution.xy, vec2(1.0));
    vec2 viewport = vec2(resolution.x / resolution.y, 1.0);
    vec2 point = (fragCoord - 0.5 * resolution) / resolution.y;
    float time = max(iTime, 0.0) * SPEED;
    float aa = 1.5 / resolution.y;
    vec3 accumulated = vec3(0.0);
    float opacity = 0.0;

    for (int i = 0; i < MAX_RECTS; ++i) {
        float index = float(i) + 1.0;
        vec4 schedule = random4(vec2(index + 31.0, 17.0));
        float period = mix(1.2, 4.0, schedule.x);
        float phase = time / period + schedule.y;
        float generation = mod(floor(phase), 4096.0);
        vec4 a = random4(vec2(index, generation + 1.0));
        if (a.x > DENSITY) continue;

        float lifetime = mix(0.35, 0.9, a.y);
        float age = fract(phase) / lifetime;
        if (age >= 1.0) continue;

        vec4 b = random4(vec2(index + 73.0, generation + 19.0));
        vec4 c = random4(vec2(index + 157.0, generation + 53.0));
        vec2 dimensions = min(mix(MIN_SIZE, MAX_SIZE, b.xy), viewport * 0.65);
        vec2 center = (a.zw - 0.5) * max(viewport - dimensions - 0.3, vec2(0.0));
        int heading = int(floor(b.z * 4.0));
        vec2 direction = heading == 0 ? vec2(1.0, 0.0)
                       : heading == 1 ? vec2(0.0, 1.0)
                       : heading == 2 ? vec2(-1.0, 0.0)
                                      : vec2(0.0, -1.0);
        center += direction * (age - 0.5) * 0.25;

        float appear = smoothstep(0.0, 0.12, age);
        float disappear = 1.0 - smoothstep(0.72, 1.0, age);
        vec2 scale = vec2(1.0);
        int animation = int(floor(c.x * 3.0));

        if (animation == 0) {
            // Grow and shrink.
            scale = vec2(max(0.025, appear * disappear));
        } else if (animation == 1) {
            // Slide into position.
            center += direction * (1.0 - appear) * 0.3;
        } else {
            // Stretch horizontally while compressing vertically.
            scale = vec2(0.15 + 0.85 * appear, 1.75 - 0.75 * appear);
        }

        vec2 local = point - center;
        vec2 edge = abs(local) - dimensions * scale * 0.5;
        float coverage = 1.0 - smoothstep(-aa, aa, max(edge.x, edge.y));
        float alpha = coverage * appear * disappear;
        if (alpha <= 0.0) continue;

        vec3 color = RANDOM_COLOR ? 0.2 + 0.8 * c.yzw : vec3(1.0);
        accumulated = color * alpha + accumulated * (1.0 - alpha);
        opacity = alpha + opacity * (1.0 - alpha);
    }

    // Output straight alpha for Composite / Over.
    fragColor = vec4(accumulated / max(opacity, 0.000001), opacity);
}
