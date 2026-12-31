#version 310 es
precision mediump float;

// FSR 1.0 EASU versi GLSL ES 3.10 menggunakan textureGather (perbandingan hardware di Adreno 505).
uniform sampler2D uInputTex;
uniform highp vec4 uCon0; // (inW/outW, inH/outH, -0.5, -0.5)
uniform highp vec4 uCon1; // (1/inW, 1/inH, inW, inH)

out mediump vec4 oColor;

mediump float fastLuma(mediump vec3 c) {
    return 0.5 * c.r + c.g + 0.5 * c.b;
}

void easuSet(inout mediump vec2 dir, inout mediump float len, mediump float w,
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
    highp vec2 inv = uCon1.xy;

    // 4 titik gather membentuk cross 12-tap (b,c,e,f,g,h,i,j,k,l,n,o):
    // textureGather di pusat quad mengembalikan (w=(0,0), z=(1,0), y=(1,1), x=(0,1)).
    highp vec2 p0 = (fp + vec2( 0.0,  0.0)) * inv; // b,c,g,f
    highp vec2 p1 = (fp + vec2(-1.0,  1.0)) * inv; // e,f,j,i
    highp vec2 p2 = (fp + vec2( 1.0,  1.0)) * inv; // g,h,l,k
    highp vec2 p3 = (fp + vec2( 0.0,  2.0)) * inv; // j,k,o,n

    mediump vec4 bczzR = textureGather(uInputTex, p0, 0);
    mediump vec4 bczzG = textureGather(uInputTex, p0, 1);
    mediump vec4 bczzB = textureGather(uInputTex, p0, 2);
    mediump vec4 efjiR = textureGather(uInputTex, p1, 0);
    mediump vec4 efjiG = textureGather(uInputTex, p1, 1);
    mediump vec4 efjiB = textureGather(uInputTex, p1, 2);
    mediump vec4 ghlkR = textureGather(uInputTex, p2, 0);
    mediump vec4 ghlkG = textureGather(uInputTex, p2, 1);
    mediump vec4 ghlkB = textureGather(uInputTex, p2, 2);
    mediump vec4 jkonR = textureGather(uInputTex, p3, 0);
    mediump vec4 jkonG = textureGather(uInputTex, p3, 1);
    mediump vec4 jkonB = textureGather(uInputTex, p3, 2);

    mediump vec3 b = vec3(bczzR.w, bczzG.w, bczzB.w);
    mediump vec3 c = vec3(bczzR.z, bczzG.z, bczzB.z);
    mediump vec3 e = vec3(efjiR.w, efjiG.w, efjiB.w);
    mediump vec3 f = vec3(efjiR.z, efjiG.z, efjiB.z);
    mediump vec3 g = vec3(ghlkR.w, ghlkG.w, ghlkB.w);
    mediump vec3 h = vec3(ghlkR.z, ghlkG.z, ghlkB.z);
    mediump vec3 i = vec3(efjiR.x, efjiG.x, efjiB.x);
    mediump vec3 j = vec3(jkonR.w, jkonG.w, jkonB.w);
    mediump vec3 k = vec3(jkonR.z, jkonG.z, jkonB.z);
    mediump vec3 l = vec3(ghlkR.y, ghlkG.y, ghlkB.y);
    mediump vec3 n = vec3(jkonR.x, jkonG.x, jkonB.x);
    mediump vec3 o = vec3(jkonR.y, jkonG.y, jkonB.y);

    mediump vec4 bczzL = 0.5 * bczzR + bczzG + 0.5 * bczzB;
    mediump vec4 efjiL = 0.5 * efjiR + efjiG + 0.5 * efjiB;
    mediump vec4 ghlkL = 0.5 * ghlkR + ghlkG + 0.5 * ghlkB;
    mediump vec4 jkonL = 0.5 * jkonR + jkonG + 0.5 * jkonB;

    mediump vec2 dir = vec2(0.0);
    mediump float len = 0.0;
    easuSet(dir, len, (1.0 - pp.x) * (1.0 - pp.y), bczzL.w, efjiL.w, efjiL.z, ghlkL.w, jkonL.w);
    easuSet(dir, len, pp.x * (1.0 - pp.y),         bczzL.z, efjiL.z, ghlkL.w, ghlkL.z, jkonL.z);
    easuSet(dir, len, (1.0 - pp.x) * pp.y,         efjiL.z, efjiL.x, jkonL.w, jkonL.z, jkonL.x);
    easuSet(dir, len, pp.x * pp.y,                 ghlkL.w, jkonL.w, jkonL.z, ghlkL.y, jkonL.y);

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
