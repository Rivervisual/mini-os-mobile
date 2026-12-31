#version 300 es
precision mediump float;

// FastCAS Ultra (FP16 1-pass, 0 MB extra RAM, tanpa sqrt, math minimal).
// Dirancang untuk menekan GPU time seminimal mungkin di GPU tua seperti Adreno 505.
uniform sampler2D uInputTex;
uniform highp vec4 uCon0; // (sharp 0..1, invOutW, invOutH, 0)
uniform highp vec4 uCon1; // (invInW, invInH, 0, 0)

out mediump vec4 oColor;

void main() {
    highp vec2 uv = gl_FragCoord.xy * uCon0.yz;
    highp vec2 ox = vec2(uCon1.x * 0.75, 0.0);
    highp vec2 oy = vec2(0.0, uCon1.y * 0.75);

    mediump vec3 e = texture(uInputTex, uv).rgb;
    mediump vec3 b = texture(uInputTex, uv - oy).rgb;
    mediump vec3 d = texture(uInputTex, uv - ox).rgb;
    mediump vec3 f = texture(uInputTex, uv + ox).rgb;
    mediump vec3 h = texture(uInputTex, uv + oy).rgb;

    // Aproksimasi unsharp adaptive cepat tanpa sqrt & tanpa divisi berat:
    // Kontras lokal pada hijau memodulasi kekuatan sharpen agar area rata tetap halus.
    mediump vec3 avg = (b + d + f + h) * 0.25;
    mediump vec3 mn = min(min(b, d), min(f, min(h, e)));
    mediump vec3 mx = max(max(b, d), max(f, max(h, e)));
    mediump float k = (0.35 + 0.85 * uCon0.x) * (1.0 - min((mx.g - mn.g) * 1.1, 0.65));
    oColor = vec4(clamp(e + (e - avg) * k, mn, mx), 1.0);
}
