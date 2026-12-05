#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;

uniform sampler2D cell_map;
uniform sampler2D glyph_map;
uniform vec2 viewport;
out vec4 out_color;

void main() {
    vec2 uv = vec2(gl_FragCoord.x, viewport.y - gl_FragCoord.y) / viewport;
    vec2 grid = uv * vec2(textureSize(cell_map, 0));
    vec4 cell = texelFetch(cell_map, ivec2(grid), 0);
    int glyph = int(round(cell.a * 255.0));
    vec2 local = fract(grid);
    ivec2 pix = ivec2(local * vec2(5, 7));
    float ink = texelFetch(glyph_map, ivec2(glyph * 5 + pix.x, pix.y), 0).r;
    float luma = dot(cell.rgb, vec3(0.25, 0.57, 0.18));
    vec3 color = cell.rgb * mix(0.965, 1.085, ink) + vec3(0.032, 0.036, 0.041) * ink;
    float seam = smoothstep(0.81, 1.0, local.y) * 0.063 + smoothstep(0.88, 1.0, local.x) * 0.039;
    float scan = 0.014 * (1.0 + cos(gl_FragCoord.y * 2.0944));
    vec2 center = (uv - 0.5) * vec2(1.04, 0.94);
    float vignette = 1.0 - dot(center, center) * 0.43;
    color *= vignette * (1.0 - seam - scan);
    color += ink * (1.0 - luma) * vec3(0.016, 0.019, 0.023);
    out_color = vec4(color, 1.0);
}
