#version 300 es
precision highp float;

// FSR 1.0 EASU (Edge-Adaptive Spatial Upsampling) untuk GLSL ES 3.00.
// Menggunakan texelFetch agar kompatibel 100% di Adreno 505 & Mali-G76 tanpa textureGather (ES 3.1).
uniform sampler2D uInputTex;
// uCon0: (inW/outW, inH/outH, -0.5, -0.5) — gl_FragCoord.xy sudah pixel-center (x+0.5, y+0.5).
uniform vec4 uCon0;
// uCon1: (1/inW, 1/inH, inW, inH)
uniform vec4 uCon1;

out vec4 oColor;

vec3 fetchClamped(ivec2 p, ivec2 maxC) {
    return texelFetch(uInputTex, clamp(p, ivec2(0), maxC), 0).rgb;
}

// Pendekatan cepat luma perseptual FSR (0.5*R + G + 0.5*B).
float fastLuma(vec3 c) {
    return 0.5 * c.r + c.g + 0.5 * c.b;
}

// Akumulasi arah tepi dan kekuatan tepi dari 4 tap silang di sekitar titik jangkar.
void easuSet(inout vec2 dir, inout float len, vec2 pp,
             bool biS, bool biT, bool biU, bool biV,
             float lA, float lB, float lC, float lD, float lE) {
    float w = 0.0;
    if (biS) w = (1.0 - pp.x) * (1.0 - pp.y);
    if (biT) w = pp.x * (1.0 - pp.y);
    if (biU) w = (1.0 - pp.x) * pp.y;
    if (biV) w = pp.x * pp.y;

    // Gradient horizontal (lD - lB) dan kontras tengah.
    float dc = lD - lC;
    float cb = lC - lB;
    float lenX = max(abs(dc), abs(cb));
    lenX = (lenX > 1e-6) ? (1.0 / lenX) : 0.0;
    float dirX = lD - lB;
    dir.x += dirX * w;
    lenX = clamp(abs(dirX) * lenX, 0.0, 1.0);
    lenX *= lenX;
    len += lenX * w;

    // Gradient vertikal (lE - lA).
    float ec = lE - lC;
    float ca = lC - lA;
    float lenY = max(abs(ec), abs(ca));
    lenY = (lenY > 1e-6) ? (1.0 / lenY) : 0.0;
    float dirY = lE - lA;
    dir.y += dirY * w;
    lenY = clamp(abs(dirY) * lenY, 0.0, 1.0);
    lenY *= lenY;
    len += lenY * w;
}

// Kernel tap tunggal Lanczos2-approx yang diarahkan sesuai sumbu tepi (tanpa sqrt).
void easuTap(inout vec3 aC, inout float aW, vec2 off, vec2 dir, vec2 len,
             float lob, float clp, vec3 c) {
    vec2 v;
    v.x = off.x * dir.x + off.y * dir.y;
    v.y = off.x * (-dir.y) + off.y * dir.x;
    v *= len;
    float d2 = min(dot(v, v), clp);
    // Aproksimasi polinomial Lanczos2 dari AMD FidelityFX FSR 1.0.
    float wB = 0.4 * d2 - 1.0;
    float wA = lob * d2 - 1.0;
    wB *= wB;
    wA *= wA;
    wB = (25.0 / 16.0) * wB - (25.0 / 16.0 - 1.0);
    float w = wB * wA;
    aC += c * w;
    aW += w;
}

void main() {
    ivec2 maxC = ivec2(uCon1.zw) - ivec2(1);
    vec2 pp = gl_FragCoord.xy * uCon0.xy + uCon0.zw;
    vec2 fp = floor(pp);
    ivec2 ip = ivec2(fp);
    pp -= fp;

    // Neighborhood 12-tap berbentuk salib lebar (b,c,e,f,g,h,i,j,k,l,n,o):
    //      b c
    //    e f g h
    //    i j k l
    //      n o
    vec3 b = fetchClamped(ip + ivec2( 0, -1), maxC);
    vec3 c = fetchClamped(ip + ivec2( 1, -1), maxC);
    vec3 e = fetchClamped(ip + ivec2(-1,  0), maxC);
    vec3 f = fetchClamped(ip + ivec2( 0,  0), maxC);
    vec3 g = fetchClamped(ip + ivec2( 1,  0), maxC);
    vec3 h = fetchClamped(ip + ivec2( 2,  0), maxC);
    vec3 i = fetchClamped(ip + ivec2(-1,  1), maxC);
    vec3 j = fetchClamped(ip + ivec2( 0,  1), maxC);
    vec3 k = fetchClamped(ip + ivec2( 1,  1), maxC);
    vec3 l = fetchClamped(ip + ivec2( 2,  1), maxC);
    vec3 n = fetchClamped(ip + ivec2( 0,  2), maxC);
    vec3 o = fetchClamped(ip + ivec2( 1,  2), maxC);

    float bL = fastLuma(b), cL = fastLuma(c);
    float eL = fastLuma(e), fL = fastLuma(f), gL = fastLuma(g), hL = fastLuma(h);
    float iL = fastLuma(i), jL = fastLuma(j), kL = fastLuma(k), lL = fastLuma(l);
    float nL = fastLuma(n), oL = fastLuma(o);

    vec2 dir = vec2(0.0);
    float len = 0.0;
    easuSet(dir, len, pp, true,  false, false, false, bL, eL, fL, gL, jL);
    easuSet(dir, len, pp, false, true,  false, false, cL, fL, gL, hL, kL);
    easuSet(dir, len, pp, false, false, true,  false, fL, iL, jL, kL, nL);
    easuSet(dir, len, pp, false, false, false, true,  gL, jL, kL, lL, oL);

    vec2 dir2 = dir * dir;
    float dirR = dir2.x + dir2.y;
    bool zro = dirR < (1.0 / 32768.0);
    dirR = zro ? 1.0 : inversesqrt(dirR);
    dir = zro ? vec2(1.0, 0.0) : (dir * dirR);

    len = len * 0.5;
    len *= len;

    float stretch = (dir.x * dir.x + dir.y * dir.y) / max(abs(dir.x), abs(dir.y));
    vec2 len2 = vec2(1.0 + (stretch - 1.0) * len, 1.0 - 0.5 * len);
    float lob = 0.5 + ((1.0 / 4.0 - 0.04) - 0.5) * len;
    float clp = 1.0 / lob;

    // Deringing clamp dari 4 piksel terdekat (f, g, j, k).
    vec3 min4 = min(min(f, g), min(j, k));
    vec3 max4 = max(max(f, g), max(j, k));

    vec3 aC = vec3(0.0);
    float aW = 0.0;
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

    vec3 outRgb = clamp(aC / max(aW, 1e-6), min4, max4);
    oColor = vec4(outRgb, 1.0);
}
