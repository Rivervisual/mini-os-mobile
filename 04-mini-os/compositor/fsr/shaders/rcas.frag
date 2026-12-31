#version 300 es
precision highp float;

// FSR 1.0 RCAS (Robust Contrast-Adaptive Sharpening) untuk GLSL ES 3.00.
uniform sampler2D uInputTex;
// uCon0: (sharp = exp2(-stops), limit = 0.25 - 1/16, outW, outH)
uniform vec4 uCon0;

out vec4 oColor;

float fastLuma(vec3 c) {
    return 0.5 * c.r + c.g + 0.5 * c.b;
}

void main() {
    ivec2 maxC = ivec2(uCon0.zw) - ivec2(1);
    ivec2 sp = ivec2(gl_FragCoord.xy);

    // Cross 5-tap:
    //     b
    //   d e f
    //     h
    vec3 b = texelFetch(uInputTex, clamp(sp + ivec2( 0, -1), ivec2(0), maxC), 0).rgb;
    vec3 d = texelFetch(uInputTex, clamp(sp + ivec2(-1,  0), ivec2(0), maxC), 0).rgb;
    vec3 e = texelFetch(uInputTex, clamp(sp,                 ivec2(0), maxC), 0).rgb;
    vec3 f = texelFetch(uInputTex, clamp(sp + ivec2( 1,  0), ivec2(0), maxC), 0).rgb;
    vec3 h = texelFetch(uInputTex, clamp(sp + ivec2( 0,  1), ivec2(0), maxC), 0).rgb;

    float bL = fastLuma(b);
    float dL = fastLuma(d);
    float eL = fastLuma(e);
    float fL = fastLuma(f);
    float hL = fastLuma(h);

    // Estimasi noise ringan agar RCAS tidak memperkuat bintik di area rata.
    float nz = 0.25 * (bL + dL + fL + hL) - eL;
    float maxL = max(max(max(bL, dL), max(eL, fL)), hL);
    float minL = min(min(min(bL, dL), min(eL, fL)), hL);
    float rangeL = max(maxL - minL, 1e-6);
    nz = clamp(abs(nz) / rangeL, 0.0, 1.0);
    nz = -0.5 * nz + 1.0;

    vec3 mn4 = min(min(b, d), min(f, h));
    vec3 mx4 = max(max(b, d), max(f, h));

    // Batas lobus aman agar hasil tetap di rentang [0, 1] tanpa overshoot/halo ekstrem.
    vec3 hitMin = min(mn4, e) / max(4.0 * mx4, vec3(1e-6));
    vec3 hitMax = (vec3(1.0) - max(mx4, e)) / min(4.0 * mn4 - vec3(4.0), vec3(-1e-6));
    vec3 lobeRGB = max(-hitMin, hitMax);
    float maxLobe = max(max(lobeRGB.r, lobeRGB.g), lobeRGB.b);
    float lobe = max(-uCon0.y, min(maxLobe, 0.0)) * uCon0.x * nz;

    float rcpL = 1.0 / (4.0 * lobe + 1.0);
    vec3 outRgb = (lobe * (b + d + f + h) + e) * rcpL;
    oColor = vec4(clamp(outRgb, 0.0, 1.0), 1.0);
}
