#version 300 es
precision mediump float;

// FSR 1.0 EASU versi mobile (FP16 / mediump ALU + highp UV).
// Mengurangi register spilling & memanfaatkan dual-rate FP16 di Adreno 5xx & Mali-G76.
uniform sampler2D uInputTex;
// uCon0: (inW/outW, inH/outH, -0.5, -0.5)
uniform highp vec4 uCon0;
// uCon1: (1/inW, 1/inH, inW, inH)
uniform highp vec4 uCon1;

out mediump vec4 oColor;

mediump vec3 fetchP(highp vec2 baseUv, highp vec2 off, highp vec2 invIn) {
    return texture(uInputTex, baseUv + off * invIn).rgb;
}

mediump float fastLuma(mediump vec3 c) {
    return 0.5 * c.r + c.g + 0.5 * c.b;
}

void easuSet(inout mediump vec2 dir, inout mediump float len, mediump vec2 pp,
             mediump float w,
             mediump float lA, mediump float lB, mediump float lC,
             mediump float lD, mediump float lE) {
    mediump float lenX = max(abs(lD - lC), abs(lC - lB));
    mediump float dirX = lD - lB;
    dir.x += dirX * w;
    lenX = clamp(abs(dirX) / max(lenX, 0.001), 0.0, 1.0);
    len += (lenX * lenX) * w;

    mediump float lenY = max(abs(lE - lC), abs(lC - lA));
    mediump float dirY = lE - lA;
    dir.y += dirY * w;
    lenY = clamp(abs(dirY) / max(lenY, 0.001), 0.0, 1.0);
    len += (lenY * lenY) * w;
}

void easuTap(inout mediump vec3 aC, inout mediump float aW,
             mediump vec2 off, mediump vec2 dir, mediump vec2 len,
             mediump float lob, mediump float clp, mediump vec3 c) {
    mediump vec2 v = vec2(off.x * dir.x + off.y * dir.y,
                          off.x * (-dir.y) + off.y * dir.x) * len;
    mediump float d2 = min(dot(v, v), clp);
    mediump float wB = 0.4 * d2 - 1.0;
    mediump float wA = lob * d2 - 1.0;
    wB *= wB;
    wA *= wA;
    wB = 1.5625 * wB - 0.5625;
    mediump float wt = wB * wA;
    aC += c * wt;
    aW += wt;
}

void main() {
    highp vec2 ppH = gl_FragCoord.xy * uCon0.xy + uCon0.zw;
    highp vec2 fp = floor(ppH);
    mediump vec2 pp = vec2(ppH - fp);
    highp vec2 invIn = uCon1.xy;
    highp vec2 baseUv = (fp + 0.5) * invIn;

    // 12-tap cross menggunakan texture() (bilinear cache-friendly, CLAMP_TO_EDGE).
    mediump vec3 b = fetchP(baseUv, vec2( 0.0, -1.0), invIn);
    mediump vec3 c = fetchP(baseUv, vec2( 1.0, -1.0), invIn);
    mediump vec3 e = fetchP(baseUv, vec2(-1.0,  0.0), invIn);
    mediump vec3 f = fetchP(baseUv, vec2( 0.0,  0.0), invIn);
    mediump vec3 g = fetchP(baseUv, vec2( 1.0,  0.0), invIn);
    mediump vec3 h = fetchP(baseUv, vec2( 2.0,  0.0), invIn);
    mediump vec3 i = fetchP(baseUv, vec2(-1.0,  1.0), invIn);
    mediump vec3 j = fetchP(baseUv, vec2( 0.0,  1.0), invIn);
    mediump vec3 k = fetchP(baseUv, vec2( 1.0,  1.0), invIn);
    mediump vec3 l = fetchP(baseUv, vec2( 2.0,  1.0), invIn);
    mediump vec3 n = fetchP(baseUv, vec2( 0.0,  2.0), invIn);
    mediump vec3 o = fetchP(baseUv, vec2( 1.0,  2.0), invIn);

    mediump float bL = fastLuma(b), cL = fastLuma(c);
    mediump float eL = fastLuma(e), fL = fastLuma(f), gL = fastLuma(g), hL = fastLuma(h);
    mediump float iL = fastLuma(i), jL = fastLuma(j), kL = fastLuma(k), lL = fastLuma(l);
    mediump float nL = fastLuma(n), oL = fastLuma(o);

    mediump vec2 dir = vec2(0.0);
    mediump float len = 0.0;
    easuSet(dir, len, pp, (1.0 - pp.x) * (1.0 - pp.y), bL, eL, fL, gL, jL);
    easuSet(dir, len, pp, pp.x * (1.0 - pp.y),         cL, fL, gL, hL, kL);
    easuSet(dir, len, pp, (1.0 - pp.x) * pp.y,         fL, iL, jL, kL, nL);
    easuSet(dir, len, pp, pp.x * pp.y,                 gL, jL, kL, lL, oL);

    mediump float dirR = dot(dir, dir);
    mediump float invR = (dirR < 0.0001) ? 1.0 : inversesqrt(dirR);
    dir = (dirR < 0.0001) ? vec2(1.0, 0.0) : (dir * invR);

    len = len * 0.5;
    len *= len;

    mediump float stretch = 1.0 / max(max(abs(dir.x), abs(dir.y)), 0.001);
    mediump vec2 len2 = vec2(1.0 + (stretch - 1.0) * len, 1.0 - 0.5 * len);
    mediump float lob = 0.5 - 0.29 * len;
    mediump float clp = 1.0 / lob;

    mediump vec3 min4 = min(min(f, g), min(j, k));
    mediump vec3 max4 = max(max(f, g), max(j, k));

    mediump vec3 aC = vec3(0.0);
    mediump float aW = 0.0;
    easuTap(aC, aW, vec2( 0.0, -1.0) - pp, dir, len2, lob, clp, b);
    easuTap(aC, aW, vec2( 1.0, -1.0) - pp, dir, len2, lob, clp, c);
    easuTap(aC, aW, vec2(-1.0,  1.0) - pp, dir, len2, lob, clp, i);
    easuTap(aC, aW, vec2( 0.0,  1.0) - pp, dir, len2, lob, clp, j);
    easuTap(aC, aW, vec2( 0.0,  0.0) - pp, dir, len2, lob, clp, f);
    easuTap(aC, aW, vec2(-1.0,  0.0) - pp, dir, len2, lob, clp, e);
    easuTap(aC, aW, vec2( 1.0,  1.0) - pp, dir, len2, lob, clp, k);
    easuTap(aC, aW, vec2( 2.0,  1.0) - pp, dir, len2, lob, clp, l);
    easuTap(aC, aW, vec2( 2.0,  0.0) - pp, dir, len2, lob, clp, h);
    easuTap(aC, aW, vec2( 1.0,  0.0) - pp, dir, len2, lob, clp, g);
    easuTap(aC, aW, vec2( 1.0,  2.0) - pp, dir, len2, lob, clp, o);
    easuTap(aC, aW, vec2( 0.0,  2.0) - pp, dir, len2, lob, clp, n);

    oColor = vec4(clamp(aC / max(aW, 0.001), min4, max4), 1.0);
}
