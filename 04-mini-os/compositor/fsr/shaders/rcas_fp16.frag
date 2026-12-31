#version 300 es
precision mediump float;

// FSR 1.0 RCAS versi mobile (FP16 / mediump + texture() bilinear).
uniform sampler2D uInputTex;
// uCon0: (sharp = exp2(-stops), limit = 0.25 - 1/16, 1/outW, 1/outH)
uniform highp vec4 uCon0;

out mediump vec4 oColor;

mediump float fastLuma(mediump vec3 c) {
    return 0.5 * c.r + c.g + 0.5 * c.b;
}

void main() {
    highp vec2 inv = uCon0.zw;
    highp vec2 uv = gl_FragCoord.xy * inv;

    mediump vec3 e = texture(uInputTex, uv).rgb;
    mediump vec3 b = texture(uInputTex, uv + vec2(0.0, -inv.y)).rgb;
    mediump vec3 d = texture(uInputTex, uv + vec2(-inv.x, 0.0)).rgb;
    mediump vec3 f = texture(uInputTex, uv + vec2(inv.x, 0.0)).rgb;
    mediump vec3 h = texture(uInputTex, uv + vec2(0.0, inv.y)).rgb;

    mediump float bL = fastLuma(b), dL = fastLuma(d), eL = fastLuma(e);
    mediump float fL = fastLuma(f), hL = fastLuma(h);

    mediump float maxL = max(max(max(bL, dL), max(eL, fL)), hL);
    mediump float minL = min(min(min(bL, dL), min(eL, fL)), hL);
    mediump float nz = abs(0.25 * (bL + dL + fL + hL) - eL) / max(maxL - minL, 0.001);
    nz = -0.5 * clamp(nz, 0.0, 1.0) + 1.0;

    mediump vec3 mn4 = min(min(b, d), min(f, h));
    mediump vec3 mx4 = max(max(b, d), max(f, h));

    mediump vec3 hitMin = min(mn4, e) / max(4.0 * mx4, vec3(0.001));
    mediump vec3 hitMax = (vec3(1.0) - max(mx4, e)) / min(4.0 * mn4 - vec3(4.0), vec3(-0.001));
    mediump vec3 lobeRGB = max(-hitMin, hitMax);
    mediump float maxLobe = max(max(lobeRGB.r, lobeRGB.g), lobeRGB.b);
    mediump float lim = uCon0.y;
    mediump float sh = uCon0.x;
    mediump float lobe = max(-lim, min(maxLobe, 0.0)) * sh * nz;

    mediump vec3 outRgb = (lobe * (b + d + f + h) + e) / (4.0 * lobe + 1.0);
    oColor = vec4(clamp(outRgb, 0.0, 1.0), 1.0);
}
