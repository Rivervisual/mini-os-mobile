#version 300 es
precision mediump float;

// 1-Pass Mobile CAS (Hardware Bilinear Upscale + Contrast-Adaptive Sharpening, FP16).
// Keunggulan: 0 MB extra FBO/RAM, hanya 5 tap texture(), dirancang untuk 60+ FPS di GPU tua (Adreno 505).
uniform sampler2D uInputTex;
// uCon0: (sharpness 0..1, invOutW, invOutH, invInW/invInH blend)
uniform highp vec4 uCon0;
// uCon1: (invInW, invInH, 0, 0)
uniform highp vec4 uCon1;

out mediump vec4 oColor;

void main() {
    highp vec2 uv = gl_FragCoord.xy * uCon0.yz;
    // Offset 0.75 texel input menyeimbangkan ketajaman tepi tanpa aliasing kasar.
    highp vec2 off = uCon1.xy * 0.75;

    mediump vec3 e = texture(uInputTex, uv).rgb;
    mediump vec3 b = texture(uInputTex, uv + vec2(0.0, -off.y)).rgb;
    mediump vec3 d = texture(uInputTex, uv + vec2(-off.x, 0.0)).rgb;
    mediump vec3 f = texture(uInputTex, uv + vec2(off.x, 0.0)).rgb;
    mediump vec3 h = texture(uInputTex, uv + vec2(0.0, off.y)).rgb;

    // Cross min/max (anti-ringing tanpa 4 corner taps tambahan).
    mediump vec3 mn = min(min(b, d), min(f, min(h, e)));
    mediump vec3 mx = max(max(b, d), max(f, max(h, e)));

    // Bobot adaptif CAS pada channel hijau (paling sensitif bagi mata manusia).
    mediump float amp = clamp(min(mn.g, 1.0 - mx.g) / max(mx.g, 0.001), 0.0, 1.0);
    amp = sqrt(amp);

    // Peak negatif mengontrol intensitas sharpening (-0.10 lembut .. -0.22 tajam).
    mediump float sh = uCon0.x;
    mediump float peak = -mix(0.10, 0.22, sh);
    mediump float w = amp * peak;

    mediump vec3 outRgb = (e + w * (b + d + f + h)) / (1.0 + 4.0 * w);
    oColor = vec4(clamp(outRgb, mn, mx), 1.0);
}
