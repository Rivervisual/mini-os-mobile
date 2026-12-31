#version 300 es
precision mediump float;

// FastCAS Lite (hanya 3 tap: e + 2 diagonal berlawanan, 0 MB extra RAM, tanpa sqrt).
// Eksperimen batas bawah latency shader sharpening di Adreno 505.
uniform sampler2D uInputTex;
uniform highp vec4 uCon0; // (sharp 0..1, invOutW, invOutH, 0)
uniform highp vec4 uCon1; // (invInW, invInH, 0, 0)

out mediump vec4 oColor;

void main() {
    highp vec2 uv = gl_FragCoord.xy * uCon0.yz;
    highp vec2 od = uCon1.xy * 0.70;

    mediump vec3 e = texture(uInputTex, uv).rgb;
    mediump vec3 a = texture(uInputTex, uv - od).rgb;
    mediump vec3 c = texture(uInputTex, uv + od).rgb;

    mediump vec3 mn = min(min(a, c), e);
    mediump vec3 mx = max(max(a, c), e);
    mediump float k = 0.45 + 0.85 * uCon0.x;
    oColor = vec4(clamp(e + (e - (a + c) * 0.5) * k, mn, mx), 1.0);
}
