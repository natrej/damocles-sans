"""Latin-1 Supplement accented letters and ligatures (U+00C0..U+00FF)."""

from __future__ import annotations

from typing import Dict, Tuple

from .geometry import (
    GlyphContours,
    arc_stroke,
    ellipse,
    glyph_bbox,
    normalize_glyph,
    rect,
    ring,
    scale_contours,
    shift_contours,
    stroke_diag_hcut,
    stroke_line,
)
from .metrics import ASCENDER, CAP_HEIGHT, DESCENDER, OVERSHOOT, X_HEIGHT, WeightSpec

GlyphDef = Tuple[GlyphContours, int]


def build_diacritics(
    spec: WeightSpec,
    upper: Dict[str, GlyphDef],
    lower: Dict[str, GlyphDef],
) -> Dict[int, GlyphDef]:
    H = float(CAP_HEIGHT)
    X = float(X_HEIGHT)
    OV = float(OVERSHOOT)
    st = spec.stem
    hb = spec.hbar
    dg = spec.diag
    sb = spec.sb_scale

    out: Dict[int, GlyphDef] = {}

    def _mark(kind: str, cx: float, base_top: float, is_upper: bool) -> GlyphContours:
        y0 = base_top + (56.0 if is_upper else 62.0)
        mh = 128.0 if is_upper else 120.0
        mw = hb * 0.86 if is_upper else spec.l_hbar * 0.88
        if kind == "acute":
            return [stroke_line((cx - 32.0, y0), (cx + 74.0, y0 + mh), mw)]
        if kind == "grave":
            return [stroke_line((cx + 32.0, y0), (cx - 74.0, y0 + mh), mw)]
        if kind == "circumflex":
            return [
                stroke_line((cx - 102.0, y0), (cx, y0 + mh), mw * 0.90),
                stroke_line((cx, y0 + mh), (cx + 102.0, y0), mw * 0.90),
            ]
        if kind == "tilde":
            return [
                stroke_line((cx - 105.0, y0 + 18.0), (cx - 34.0, y0 + 82.0), mw * 0.80),
                stroke_line((cx - 34.0, y0 + 82.0), (cx + 34.0, y0 + 18.0), mw * 0.80),
                stroke_line((cx + 34.0, y0 + 18.0), (cx + 105.0, y0 + 82.0), mw * 0.80),
            ]
        if kind == "diaeresis":
            r = (st if is_upper else spec.l_stem) * 0.48
            dx = 84.0 if is_upper else 74.0
            return [
                ellipse(cx - dx, y0 + r, r, r, hole=False),
                ellipse(cx + dx, y0 + r, r, r, hole=False),
            ]
        if kind == "ring":
            r = 68.0 if is_upper else 62.0
            return ring(cx, y0 + r - 8.0, r, r, mw * 0.62, mw * 0.62)
        if kind == "cedilla":
            return [
                stroke_line((cx, 0.0), (cx - 24.0, -76.0), mw * 0.68),
                arc_stroke(cx - 12.0, -108.0, 56.0, 52.0, mw * 0.60, mw * 0.60, -135.0, 68.0, cap_mode="radial"),
            ]
        return []

    def compose(cp: int, base_ch: str, kind: str, is_upper: bool) -> None:
        base_cs, adv = (upper if is_upper else lower)[base_ch]
        if base_ch == "i" and not is_upper:
            # Remove dot (the top contour) from 'i'
            base_cs = [c for c in base_cs if glyph_bbox([c])[1] < X * 0.5]
        bb = glyph_bbox(base_cs)
        cx = (bb[0] + bb[2]) * 0.5 if bb else adv * 0.5
        if kind == "cedilla":
            mc = _mark("cedilla", cx, 0.0, is_upper)
        else:
            top = H if is_upper else X
            mc = _mark(kind, cx, top, is_upper)
        out[cp] = (base_cs + mc, adv)

    # Uppercase accented
    compose(0x00C0, "A", "grave", True)
    compose(0x00C1, "A", "acute", True)
    compose(0x00C2, "A", "circumflex", True)
    compose(0x00C3, "A", "tilde", True)
    compose(0x00C4, "A", "diaeresis", True)
    compose(0x00C5, "A", "ring", True)
    compose(0x00C7, "C", "cedilla", True)
    compose(0x00C8, "E", "grave", True)
    compose(0x00C9, "E", "acute", True)
    compose(0x00CA, "E", "circumflex", True)
    compose(0x00CB, "E", "diaeresis", True)
    compose(0x00CC, "I", "grave", True)
    compose(0x00CD, "I", "acute", True)
    compose(0x00CE, "I", "circumflex", True)
    compose(0x00CF, "I", "diaeresis", True)
    compose(0x00D1, "N", "tilde", True)
    compose(0x00D2, "O", "grave", True)
    compose(0x00D3, "O", "acute", True)
    compose(0x00D4, "O", "circumflex", True)
    compose(0x00D5, "O", "tilde", True)
    compose(0x00D6, "O", "diaeresis", True)
    compose(0x00D9, "U", "grave", True)
    compose(0x00DA, "U", "acute", True)
    compose(0x00DB, "U", "circumflex", True)
    compose(0x00DC, "U", "diaeresis", True)
    compose(0x00DD, "Y", "acute", True)

    # Æ
    a_cs, _ = upper["A"]
    e_cs, _ = upper["E"]
    out[0x00C6] = normalize_glyph(shift_contours(scale_contours(a_cs, 0.80, 1.0, 0.0, 0.0), 0.0, 0.0) + shift_contours(e_cs, 385.0, 0.0), 22 * sb, 44 * sb)

    # Ð
    d_cs, d_adv = upper["D"]
    out[0x00D0] = (d_cs + [rect(-20.0, H * 0.48, 285.0, H * 0.48 + hb * 0.85)], d_adv)

    # Ø
    o_cs, o_adv = upper["O"]
    obb = glyph_bbox(o_cs)
    slash = stroke_diag_hcut((obb[2] - 25.0, H + 55.0), (obb[0] + 25.0, -55.0), dg * 0.72)
    out[0x00D8] = (o_cs + [slash], o_adv)

    # Þ
    p_cs, _ = upper["P"]
    p_cs_s = shift_contours(scale_contours(p_cs, 0.94, 0.92, 0.0, 0.0), 0.0, 12.0)
    pbb = glyph_bbox(p_cs_s)
    out[0x00DE] = normalize_glyph(p_cs_s + [rect(pbb[0], 0.0, pbb[0] + st, H)], 74 * sb, 44 * sb)

    # ß
    def _build_sharp_s() -> GlyphDef:
        s_w = spec.l_stem
        h_w = spec.l_hbar
        stem = rect(0.0, 0.0, s_w, H - 145.0)
        top_a = arc_stroke(152.0, H - 150.0, 152.0, 150.0 + OV, s_w, h_w, -18.0, 180.0, cap_mode="radial")
        mid_neck = rect(145.0, H * 0.44 - h_w * 0.4, 295.0, H * 0.56)
        bot_a = arc_stroke(176.0, 188.0, 180.0, 188.0 + OV * 0.4, s_w, h_w, -96.0, 96.0, cap_mode="radial")
        foot = rect(120.0, 0.0, 188.0, h_w * 0.92)
        return normalize_glyph([stem, top_a, mid_neck, bot_a, foot], 60 * sb, 40 * sb)
    out[0x00DF] = _build_sharp_s()

    # Lowercase accented
    compose(0x00E0, "a", "grave", False)
    compose(0x00E1, "a", "acute", False)
    compose(0x00E2, "a", "circumflex", False)
    compose(0x00E3, "a", "tilde", False)
    compose(0x00E4, "a", "diaeresis", False)
    compose(0x00E5, "a", "ring", False)
    compose(0x00E7, "c", "cedilla", False)
    compose(0x00E8, "e", "grave", False)
    compose(0x00E9, "e", "acute", False)
    compose(0x00EA, "e", "circumflex", False)
    compose(0x00EB, "e", "diaeresis", False)
    compose(0x00EC, "i", "grave", False)
    compose(0x00ED, "i", "acute", False)
    compose(0x00EE, "i", "circumflex", False)
    compose(0x00EF, "i", "diaeresis", False)
    compose(0x00F1, "n", "tilde", False)
    compose(0x00F2, "o", "grave", False)
    compose(0x00F3, "o", "acute", False)
    compose(0x00F4, "o", "circumflex", False)
    compose(0x00F5, "o", "tilde", False)
    compose(0x00F6, "o", "diaeresis", False)
    compose(0x00F9, "u", "grave", False)
    compose(0x00FA, "u", "acute", False)
    compose(0x00FB, "u", "circumflex", False)
    compose(0x00FC, "u", "diaeresis", False)
    compose(0x00FD, "y", "acute", False)
    compose(0x00FF, "y", "diaeresis", False)

    # æ
    al_cs, _ = lower["a"]
    el_cs, _ = lower["e"]
    out[0x00E6] = normalize_glyph(al_cs + shift_contours(el_cs, 385.0, 0.0), 48 * sb, 44 * sb)

    # ð
    ol_cs, _ = lower["o"]
    olbb_d = glyph_bbox(ol_cs)
    out[0x00F0] = normalize_glyph(
        ol_cs + [
            arc_stroke(olbb_d[2] - 220.0, X * 0.56, 220.0, 340.0, spec.l_stem * 0.94, spec.l_hbar * 0.94, -4.0, 96.0, cap_mode="radial"),
            stroke_line((olbb_d[2] - 210.0, ASCENDER - 130.0), (olbb_d[2] - 20.0, ASCENDER - 20.0), spec.l_hbar * 0.80),
        ],
        48 * sb, 48 * sb,
    )

    # ø
    ol_cs, ol_adv = lower["o"]
    olbb = glyph_bbox(ol_cs)
    oslash = stroke_diag_hcut((olbb[2] - 12.0, X + 52.0), (olbb[0] + 12.0, -52.0), spec.l_diag * 0.72)
    out[0x00F8] = (ol_cs + [oslash], ol_adv)

    # þ
    pl_cs, pl_adv = lower["p"]
    pbb = glyph_bbox(pl_cs)
    out[0x00FE] = (pl_cs + [rect(pbb[0], X, pbb[0] + spec.l_stem, ASCENDER)], pl_adv)

    return out
