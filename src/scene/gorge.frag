#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;

uniform sampler2D winter_map;
uniform sampler2D summer_map;
uniform vec4 weather; // animation seconds, season, time of day, scene span
uniform float seed;
out vec4 out_cell;

// Values follow Material in scene/mod.rs.
const int SKY = 0;
const int SNOW = 2;
const int FOLIAGE = 3;
const int FALLS = 4;
const int RIVER = 5;
const int WOOD = 6;
const int EVERGREEN = 7;

float hash(vec2 p) {
    vec3 q = fract(vec3(p.xyx) * 0.1031 + fract(seed * 0.013));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1,0)), f.x),
               mix(hash(i + vec2(0,1)), hash(i + vec2(1,1)), f.x), f.y);
}

float phase(float value, float center) {
    float distance = abs(mod(value - center + 2.0, 4.0) - 2.0);
    return 1.0 - smoothstep(0.0, 1.0, distance);
}

float flakes(vec2 p, float t, float speed, float density, vec2 scale, float size) {
    p.x -= 0.016 * sin(p.y * 12.0 + t * 1.2) + t * speed * 0.29;
    p.y -= t * speed;
    vec2 q = p * scale;
    vec2 cell = floor(q);
    float h = hash(cell);
    vec2 pos = vec2(0.18 + h * 0.64, 0.18 + hash(cell + 51.3) * 0.64);
    vec2 distance = (fract(q) - pos) / scale;
    distance.x *= 1.74;
    return (1.0 - smoothstep(size * 0.30, size, length(distance)))
           * step(1.0 - density, hash(cell + 19.1)) * (0.53 + 0.47 * h);
}

void main() {
    ivec2 texel = ivec2(gl_FragCoord.xy);
    vec2 uv = gl_FragCoord.xy / vec2(textureSize(winter_map, 0));
    vec2 p = vec2(0.5 + (uv.x - 0.5) * weather.w, uv.y);
    vec4 winter = texelFetch(winter_map, texel, 0);
    vec4 summer = texelFetch(summer_map, texel, 0);
    int material = int(round(winter.a * 255.0));
    float glyph = round(summer.a * 255.0);
    float t = weather.x;

    float cold = phase(weather.y, 0.0);
    float spring = phase(weather.y, 1.0);
    float autumn = phase(weather.y, 3.0);
    vec3 color = mix(summer.rgb, winter.rgb, cold);
    if (material == FOLIAGE) {
        float warmth = smoothstep(0.27, 0.77, summer.g);
        color = mix(color, mix(vec3(0.43, 0.29, 0.36), vec3(0.94, 0.66, 0.36), warmth), autumn * 0.80);
        color = mix(color, vec3(0.87, 0.65, 0.68), spring * 0.55 * smoothstep(0.52, 0.71, summer.g));
    }
    if (material == SNOW) {
        color = mix(color, color * vec3(1.18, 0.89, 0.79), autumn * 0.54);
        color = mix(color, vec3(0.80, 0.77, 0.69), spring * 0.13);
    }
    if (material == SKY) {
        float drift = noise(vec2(p.x * 13.0 - t * 0.027, p.y * 100.0));
        color = mix(color, vec3(0.88, 0.83, 0.83), smoothstep(0.68, 0.92, drift) * 0.095);
    }

    if (material == FALLS) {
        float strands = noise(vec2(p.x * 272.0 + 0.38 * sin(p.y * 21.0 + t * 1.3), p.y * 8.0 - t * 5.2));
        float sheets = noise(vec2(p.x * 66.0 + 0.20 * sin(t * 0.42), p.y * 4.0 - t * 2.1));
        float drops = smoothstep(0.72, 0.94, noise(vec2(p.x * 530.0, p.y * 54.0 - t * 22.0)));
        color += vec3(-0.060) + vec3(0.108, 0.132, 0.151) * (strands + sheets * 0.56 + drops * 0.60);
        glyph = strands > 0.52 ? 7.0 : (drops > 0.17 ? 11.0 : 1.0);
    }
    if (material == RIVER) {
        float depth = smoothstep(0.73, 1.0, p.y);
        float ripples = noise(vec2(p.x * mix(106.0, 28.0, depth) - t * 0.46, p.y * 223.0 - t * (3.2 + 5.0 * depth)));
        float shine = smoothstep(0.46, 0.83, ripples);
        float foam = smoothstep(0.58, 0.90, noise(vec2(p.x * 35.0 - t * 0.18, p.y * 110.0 - t * 2.1)));
        color += vec3(0.22, 0.27, 0.30) * shine * (0.35 + depth * 0.41) - 0.040;
        color = mix(color, vec3(0.77, 0.88, 0.89), foam * 0.18);
        float glints = smoothstep(0.69, 0.92, ripples);
        float reflection = 1.0 - smoothstep(0.016, 0.13, abs(p.x - 0.55 + 0.053 * (ripples - 0.5)));
        color = mix(color, vec3(0.88, 0.75, 0.70), reflection * glints * 0.29);
        glyph = shine > 0.60 ? 14.0 : 10.0;
    }
    if (material == FOLIAGE || material == EVERGREEN) {
        float gust = sin(p.y * 24.0 + p.x * 12.0 - t * 1.4);
        float needles = noise(p * vec2(148.0, 112.0) + vec2(gust * 0.2, 0.0));
        color *= 0.94 + needles * 0.12;
        if (needles > 0.81) glyph = gust > 0.0 ? 8.0 : 9.0;
    }

    // The impact cloud rises through the falling water and spills sideways along the basin.
    vec2 air = vec2(p.x * 17.0 - t * 0.34, p.y * 29.0 + t * 0.66);
    float billows = noise(air);
    float wisps = noise(air * 2.4 + vec2(billows * 1.6, -billows * 1.9));
    float texture = billows * 0.68 + wisps * 0.32;

    vec2 rising = (p - vec2(0.548, 0.708)) * vec2(6.7, 8.8);
    rising.x += rising.y * 0.23 + (billows - 0.5) * 0.44;
    float cloud = 1.0 - smoothstep(0.15, 1.10, length(rising) + (0.48 - texture) * 1.04);
    vec2 core = rising * vec2(1.33, 1.12);
    float spray_core = exp(-dot(core, core) * 1.55);
    float lift = 1.0 - smoothstep(0.759, 0.821, p.y);

    vec2 side = (p - vec2(0.663 + (billows - 0.5) * 0.032, 0.733)) * vec2(8.0, 13.0);
    float spill = (1.0 - smoothstep(0.16, 1.10, length(side) + (0.43 - texture) * 0.94))
        * (0.48 + 0.37 * billows);

    float drift = noise(vec2(p.x * 14.0 + t * 0.19, p.y * 47.0 + t * 0.21));
    vec2 bank = (p - vec2(0.464, 0.745 + (drift - 0.5) * 0.039)) * vec2(3.55, 17.0);
    float low_mist = (1.0 - smoothstep(0.28, 1.13, length(bank) + (0.52 - texture) * 0.70))
        * (0.32 + drift * 0.44);

    float fog = (1.0 - (1.0 - max(cloud * (0.64 + texture * 0.30), spray_core * 0.95))
        * (1.0 - spill * 0.81) * (1.0 - low_mist * 0.59)) * lift;
    if (material == FOLIAGE || material == WOOD) fog *= 0.10;
    if (material == EVERGREEN) fog *= 1.0 - 0.83 * smoothstep(0.68, 0.82, p.y);
    vec3 shaded_mist = mix(vec3(0.64, 0.76, 0.86), vec3(0.63, 0.77, 0.81), 1.0 - cold);
    vec3 lit_mist = mix(vec3(0.91, 0.96, 0.99), vec3(0.88, 0.95, 0.91), 1.0 - cold);
    vec3 vapor = mix(shaded_mist, lit_mist, clamp(spray_core * 0.47 + texture * 0.73 + spill * 0.14, 0.0, 1.0));
    color = mix(color, vapor, fog);
    if (fog > 0.63) glyph = texture > 0.52 ? 0.0 : 1.0;

    float spray = flakes(p * vec2(1.0, -1.0), t, 0.14, 0.56, vec2(69, 58), 0.0085)
        * cloud * smoothstep(0.55, 0.69, p.y) * lift;
    color = mix(color, vec3(0.93, 0.97, 0.99), spray * 0.60);

    float day = phase(weather.z, 1.0);
    float dusk = phase(weather.z, 2.0);
    float night = phase(weather.z, 3.0);
    color = mix(color, color * vec3(0.99, 1.05, 1.075) + vec3(0.017, 0.021, 0.020), day);
    color = mix(color, color * vec3(1.03, 0.79, 0.88) + vec3(0.030, 0.014, 0.038), dusk);
    color = mix(color, color * vec3(0.39, 0.53, 0.72) + vec3(0.049, 0.060, 0.101), night);
    if (material == SKY) {
        vec2 sun = vec2(0.556, 0.175) * (1.0 - day - dusk)
                 + vec2(0.468, 0.057) * day + vec2(0.631, 0.217) * dusk;
        float radius = length((p - sun) * vec2(1.74, 1.0));
        float halo = 1.0 - smoothstep(0.017, 0.174, radius);
        float solar = 1.0 - smoothstep(0.0215, 0.0245, radius);
        vec3 sunlight = mix(vec3(1.0, 0.87, 0.72), vec3(1.0, 0.66, 0.50), dusk);
        color = mix(color, sunlight, (1.0 - night) * (halo * 0.22 + solar * 0.74));

        vec2 moon = (p - vec2(0.576, 0.135)) * vec2(1.74, 1.0);
        float crescent = (1.0 - smoothstep(0.022, 0.025, length(moon)))
                         * smoothstep(0.020, 0.023, length(moon + vec2(-0.010, 0.006)));
        color = mix(color, vec3(0.83, 0.87, 0.99), night * crescent * 0.86);
        float stars = step(0.992, hash(vec2(texel) + 71.8)) * (1.0 - smoothstep(0.10, 0.28, p.y));
        color += vec3(0.52, 0.58, 0.73) * stars * night;
        if (stars * night > 0.2) glyph = 0.0;
    }

    float snow = flakes(p, t, 0.046, 0.38, vec2(52, 48), 0.0040) * 0.39
               + flakes(p + 71.8, t, 0.080, 0.20, vec2(33, 30), 0.0062) * 0.59
               + flakes(p + 21.3, t, 0.110, 0.19, vec2(18, 19), 0.0090) * 0.76;
    if (snow * cold > 0.045) {
        glyph = snow > 0.49 ? 5.0 : 0.0;
        color = mix(color, mix(vec3(0.94, 0.95, 0.98), vec3(0.68, 0.78, 0.94), night), snow * cold);
    }
    float leaves = flakes(p + 31.7, t, 0.035, 0.23, vec2(26, 26), 0.008)
        * (1.0 - smoothstep(0.13, 0.36, abs(p.x - 0.263))) * smoothstep(0.39, 0.76, p.y);
    color = mix(color, vec3(0.91, 0.59, 0.38) * (1.0 - night * 0.38), leaves * autumn);
    if (leaves * autumn > 0.23) glyph = 12.0;

    out_cell = vec4(color, glyph / 255.0);
}
