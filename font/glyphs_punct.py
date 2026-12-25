"""ASCII punctuation, Latin-1 symbols, and U+2010..U+2027 general punctuation."""

from __future__ import annotations

import math
from typing import Dict, Tuple

from .geometry import (
    GlyphContours,
    arc_stroke,
    ellipse,
    glyph_bbox,
    normalize_glyph,
    poly,
    rect,
    ring,
    scale_contours,
    shift_contours,
    stroke_diag_hcut,
    stroke_line,
)
from .metrics import ASCENDER, CAP_HEIGHT, DESCENDER, OVERSHOOT, X_HEIGHT, WeightSpec

GlyphDef = Tuple[GlyphContours, int]


def build_punct(
    spec: WeightSpec,
    upper: Dict[str, GlyphDef],
    lower: Dict[str, GlyphDef],
    digits: Dict[str, GlyphDef],
) -> Dict[int, GlyphDef]:
    """Return dict mapping Unicode codepoint -> (contours, advance_width)."""
    H = float(CAP_HEIGHT)
    X = float(X_HEIGHT)
    A = float(ASCENDER)
    D = float(DESCENDER)
    OV = float(OVERSHOOT)
    st = spec.stem
    hb = spec.hbar
    dg = spec.diag
    sb = spec.sb_scale
    dot_r = st * 0.62

    out: Dict[int, GlyphDef] = {}

    def put(cp: int, gd: GlyphDef) -> None:
        out[cp] = gd

    def _dot(cx: float, cy: float, r: float = dot_r):
        return ellipse(cx, cy, r, r, hole=False)

    def _comma_shape(cx: float, cy: float, r: float = dot_r * 0.90) -> GlyphContours:
        d = ellipse(cx, cy, r, r, hole=False)
        tail = poly([
            (cx - r * 0.15, cy - r * 0.1),
            (cx + r * 0.96, cy - r * 0.1),
            (cx + r * 0.30, cy - r * 2.55),
            (cx - r * 0.45, cy - r * 2.55),
        ])
        return [d, tail]

    def _quote_mark(cx: float, y_top: float, scale: float = 0.85, flip: bool = False) -> GlyphContours:
        r = dot_r * 0.72 * scale
        if flip:
            d = ellipse(cx, y_top - 115.0 * scale, r, r, hole=False)
            tail = poly([
                (cx - r * 0.96, y_top - 115.0 * scale),
                (cx + r * 0.15, y_top - 115.0 * scale),
                (cx + r * 0.45, y_top - 5.0 * scale),
                (cx - r * 0.30, y_top - 5.0 * scale),
            ])
            return [d, tail]
        d = ellipse(cx, y_top - r, r, r, hole=False)
        tail = poly([
            (cx - r * 0.15, y_top - r),
            (cx + r * 0.96, y_top - r),
            (cx + r * 0.25, y_top - 135.0 * scale),
            (cx - r * 0.48, y_top - 135.0 * scale),
        ])
        return [d, tail]

    # Space & NBSP
    put(0x0020, ([], int(round(270 * sb))))
    put(0x00A0, ([], int(round(270 * sb))))

    # !
    def _excl():
        bar = rect(0.0, dot_r * 2.0 + 78.0, st * 0.95, H)
        d = _dot(st * 0.475, dot_r)
        return normalize_glyph([bar, d], 62 * sb, 62 * sb)
    put(ord("!"), _excl())

    # "
    def _dblquote():
        t1 = rect(0.0, H - 205.0, st * 0.72, H)
        t2 = rect(st * 0.72 + 56.0, H - 205.0, st * 1.44 + 56.0, H)
        return normalize_glyph([t1, t2], 54 * sb, 54 * sb)
    put(ord('"'), _dblquote())

    # #
    def _hash():
        tw = hb * 0.80
        v1 = stroke_diag_hcut((135.0, 0.0), (225.0, H), tw)
        v2 = stroke_diag_hcut((325.0, 0.0), (415.0, H), tw)
        h1 = rect(20.0, H * 0.34, 480.0, H * 0.34 + tw)
        h2 = rect(60.0, H * 0.66 - tw, 520.0, H * 0.66)
        return normalize_glyph([v1, v2, h1, h2], 32 * sb, 32 * sb)
    put(ord("#"), _hash())

    # $
    def _dollar():
        sc, _ = upper["S"]
        # Scale slightly shorter vertically and add center bar
        s_s = scale_contours(sc, 0.94, 0.88, 250.0, H * 0.5)
        bar = rect(236.0 - st * 0.36, -64.0, 236.0 + st * 0.36, H + 64.0)
        return normalize_glyph(s_s + [bar], 46 * sb, 46 * sb)
    put(ord("$"), _dollar())

    # %
    def _percent():
        ro = 122.0 + st * 0.12
        top_o = ring(ro, H - ro + 10.0, ro, ro, st * 0.72, hb * 0.72)
        bot_o = ring(530.0 - ro, ro - 10.0, ro, ro, st * 0.72, hb * 0.72)
        slash = stroke_diag_hcut((455.0, H), (75.0, 0.0), dg * 0.72)
        return normalize_glyph(top_o + bot_o + [slash], 44 * sb, 44 * sb)
    put(ord("%"), _percent())

    # &
    def _amp():
        rt = 136.0 + st * 0.18
        rb = 198.0 + st * 0.22
        cx = rb
        top = ring(cx, H - rt + 4.0, rt, rt, st * 0.86, hb * 0.86)
        bot = arc_stroke(cx, rb - OV, rb, rb, st * 0.92, hb * 0.92, 95.0, 326.0, cap_mode="radial")
        leg = stroke_diag_hcut((cx - rt * 0.35, H * 0.56), (cx + rb * 1.15, 0.0), dg * 0.92)
        return normalize_glyph(top + [bot, leg], 40 * sb, 30 * sb)
    put(ord("&"), _amp())

    # '
    put(ord("'"), normalize_glyph([rect(0.0, H - 205.0, st * 0.72, H)], 58 * sb, 58 * sb))

    # ( and )
    put(ord("("), normalize_glyph(
        [arc_stroke(180.0, (H + D) * 0.5 + 40.0, 180.0, 510.0, st * 0.84, hb * 0.84, 130.0, 230.0, cap_mode="radial")],
        52 * sb, 28 * sb,
    ))
    put(ord(")"), normalize_glyph(
        [arc_stroke(0.0, (H + D) * 0.5 + 40.0, 180.0, 510.0, st * 0.84, hb * 0.84, -50.0, 50.0, cap_mode="radial")],
        28 * sb, 52 * sb,
    ))

    # *
    def _asterisk():
        cy = H - 155.0
        r = 128.0
        w = hb * 0.68
        cs = []
        for deg in (90.0, 162.0, 234.0, 306.0, 18.0):
            rad = math.radians(deg)
            cs.append(stroke_line((0.0, cy), (r * math.cos(rad), cy + r * math.sin(rad)), w))
        return normalize_glyph(cs, 38 * sb, 38 * sb)
    put(ord("*"), _asterisk())

    # +
    def _plus():
        cy = H * 0.44
        w = 340.0
        th = hb * 0.88
        h_b = rect(0.0, cy - th * 0.5, w, cy + th * 0.5)
        v_b = rect(w * 0.5 - th * 0.5, cy - w * 0.5, w * 0.5 + th * 0.5, cy + w * 0.5)
        return normalize_glyph([h_b, v_b], 56 * sb, 56 * sb)
    put(ord("+"), _plus())

    # , - . /
    put(ord(","), normalize_glyph(_comma_shape(dot_r, dot_r), 54 * sb, 54 * sb))
    put(ord("-"), normalize_glyph([rect(0.0, H * 0.40 - hb * 0.44, 240.0, H * 0.40 + hb * 0.44)], 48 * sb, 48 * sb))
    put(ord("."), normalize_glyph([_dot(dot_r, dot_r)], 58 * sb, 58 * sb))
    put(ord("/"), normalize_glyph([stroke_diag_hcut((310.0, H + 40.0), (0.0, -90.0), dg * 0.78)], 24 * sb, 24 * sb))

    # : ;
    put(ord(":"), normalize_glyph([_dot(dot_r, dot_r), _dot(dot_r, X - dot_r)], 62 * sb, 62 * sb))
    put(ord(";"), normalize_glyph(_comma_shape(dot_r, dot_r) + [_dot(dot_r, X - dot_r)], 58 * sb, 58 * sb))

    # < = >
    def _lt():
        cy = H * 0.44
        th = hb * 0.82
        p1 = stroke_line((290.0, cy + 165.0), (0.0, cy), th)
        p2 = stroke_line((0.0, cy), (290.0, cy - 165.0), th)
        return normalize_glyph([p1, p2], 56 * sb, 56 * sb)
    put(ord("<"), _lt())
    put(ord("="), normalize_glyph([
        rect(0.0, H * 0.44 + 54.0, 340.0, H * 0.44 + 54.0 + hb * 0.86),
        rect(0.0, H * 0.44 - 54.0 - hb * 0.86, 340.0, H * 0.44 - 54.0),
    ], 56 * sb, 56 * sb))
    put(ord(">"), normalize_glyph([
        stroke_line((0.0, H * 0.44 + 165.0), (290.0, H * 0.44), hb * 0.82),
        stroke_line((290.0, H * 0.44), (0.0, H * 0.44 - 165.0), hb * 0.82),
    ], 56 * sb, 56 * sb))

    # ?
    def _question():
        r = 160.0 + st * 0.25
        cx = r
        top_cy = H + OV - r
        arc = arc_stroke(cx, top_cy, r, r, st * 0.92, hb * 0.92, -62.0, 175.0, cap_mode="radial")
        stem = rect(cx - st * 0.46, dot_r * 2.0 + 72.0, cx + st * 0.46, top_cy - r * 0.65)
        d = _dot(cx, dot_r)
        return normalize_glyph([arc, stem, d], 40 * sb, 44 * sb)
    put(ord("?"), _question())

    # @
    def _at():
        ro = 325.0
        cy = (H + D) * 0.5 + 80.0
        outer = arc_stroke(ro, cy, ro, ro, st * 0.66, hb * 0.66, -24.0, 355.0, cap_mode="radial")
        ac, _ = lower["a"]
        a_s = scale_contours(ac, 0.56, 0.56, 0.0, 0.0)
        abb = glyph_bbox(a_s)
        acx = (abb[0] + abb[2]) * 0.5
        acy = (abb[1] + abb[3]) * 0.5
        a_s = shift_contours(a_s, ro - acx, cy - acy)
        return normalize_glyph([outer] + a_s, 46 * sb, 46 * sb)
    put(ord("@"), _at())

    # [ \ ]
    put(ord("["), normalize_glyph([
        rect(0.0, -90.0, st * 0.84, H + 40.0),
        rect(0.0, H + 40.0 - hb * 0.84, 185.0, H + 40.0),
        rect(0.0, -90.0, 185.0, -90.0 + hb * 0.84),
    ], 60 * sb, 28 * sb))
    put(ord("\\"), normalize_glyph([stroke_diag_hcut((0.0, H + 40.0), (310.0, -90.0), dg * 0.78)], 24 * sb, 24 * sb))
    put(ord("]"), normalize_glyph([
        rect(185.0 - st * 0.84, -90.0, 185.0, H + 40.0),
        rect(0.0, H + 40.0 - hb * 0.84, 185.0, H + 40.0),
        rect(0.0, -90.0, 185.0, -90.0 + hb * 0.84),
    ], 28 * sb, 60 * sb))

    # ^ _ `
    put(ord("^"), normalize_glyph([
        stroke_line((0.0, H - 180.0), (145.0, H + 20.0), hb * 0.80),
        stroke_line((145.0, H + 20.0), (290.0, H - 180.0), hb * 0.80),
    ], 42 * sb, 42 * sb))
    put(ord("_"), normalize_glyph([rect(0.0, -110.0, 440.0, -110.0 + hb * 0.78)], 12 * sb, 12 * sb))
    put(ord("`"), normalize_glyph([stroke_line((0.0, H + 52.0), (125.0, H - 56.0), hb * 0.86)], 68 * sb, 68 * sb))

    # { | } ~
    put(ord("{"), normalize_glyph([
        rect(75.0, (H - 90.0) * 0.5 + 48.0, 75.0 + st * 0.78, H + 40.0),
        rect(75.0, -90.0, 75.0 + st * 0.78, (H - 90.0) * 0.5 - 48.0),
        rect(75.0, H + 40.0 - hb * 0.78, 210.0, H + 40.0),
        rect(75.0, -90.0, 210.0, -90.0 + hb * 0.78),
        stroke_line((0.0, (H - 90.0) * 0.5), (75.0 + st * 0.65, (H - 90.0) * 0.5 + 52.0), hb * 0.74),
        stroke_line((0.0, (H - 90.0) * 0.5), (75.0 + st * 0.65, (H - 90.0) * 0.5 - 52.0), hb * 0.74),
    ], 46 * sb, 28 * sb))
    put(ord("|"), normalize_glyph([rect(0.0, -140.0, st * 0.78, H + 90.0)], 92 * sb, 92 * sb))
    put(ord("}"), normalize_glyph([
        rect(135.0 - st * 0.78, (H - 90.0) * 0.5 + 48.0, 135.0, H + 40.0),
        rect(135.0 - st * 0.78, -90.0, 135.0, (H - 90.0) * 0.5 - 48.0),
        rect(0.0, H + 40.0 - hb * 0.78, 135.0, H + 40.0),
        rect(0.0, -90.0, 135.0, -90.0 + hb * 0.78),
        stroke_line((210.0, (H - 90.0) * 0.5), (135.0 - st * 0.65, (H - 90.0) * 0.5 + 52.0), hb * 0.74),
        stroke_line((210.0, (H - 90.0) * 0.5), (135.0 - st * 0.65, (H - 90.0) * 0.5 - 52.0), hb * 0.74),
    ], 28 * sb, 46 * sb))
    put(ord("~"), normalize_glyph([
        stroke_line((0.0, H * 0.44 - 24.0), (110.0, H * 0.44 + 48.0), hb * 0.74),
        stroke_line((110.0, H * 0.44 + 48.0), (240.0, H * 0.44 - 48.0), hb * 0.74),
        stroke_line((240.0, H * 0.44 - 48.0), (350.0, H * 0.44 + 24.0), hb * 0.74),
    ], 48 * sb, 48 * sb))

    # --- Latin-1 symbols (0x00A1..0x00BF) ---
    put(0x00A1, normalize_glyph([rect(0.0, 0.0, st * 0.95, X - dot_r * 2.0 - 40.0), _dot(st * 0.475, X - dot_r)], 62 * sb, 62 * sb))  # ¡
    # ¢
    cc, _ = lower["c"]
    put(0x00A2, normalize_glyph(cc + [rect(195.0 - st * 0.35, -80.0, 195.0 + st * 0.35, X + 90.0)], 46 * sb, 46 * sb))
    # £
    put(0x00A3, normalize_glyph([
        arc_stroke(245.0, H - 150.0, 150.0, 155.0, st * 0.86, hb * 0.86, 18.0, 180.0, cap_mode="radial"),
        rect(95.0, 0.0, 95.0 + st * 0.86, H - 145.0),
        rect(0.0, 0.0, 390.0, hb * 0.88),
        rect(20.0, H * 0.46, 300.0, H * 0.46 + hb * 0.80),
    ], 44 * sb, 44 * sb))
    # ¤
    put(0x00A4, normalize_glyph(ring(180.0, H * 0.44, 130.0, 130.0, st * 0.68, hb * 0.68) + [
        stroke_line((35.0, H * 0.44 + 145.0), (105.0, H * 0.44 + 75.0), hb * 0.65),
        stroke_line((325.0, H * 0.44 + 145.0), (255.0, H * 0.44 + 75.0), hb * 0.65),
        stroke_line((35.0, H * 0.44 - 145.0), (105.0, H * 0.44 - 75.0), hb * 0.65),
        stroke_line((325.0, H * 0.44 - 145.0), (255.0, H * 0.44 - 75.0), hb * 0.65),
    ], 50 * sb, 50 * sb))
    # ¥
    yc, _ = upper["Y"]
    put(0x00A5, normalize_glyph(yc + [
        rect(60.0, H * 0.34, 480.0, H * 0.34 + hb * 0.72),
        rect(60.0, H * 0.20, 480.0, H * 0.20 + hb * 0.72),
    ], 24 * sb, 24 * sb))
    # ¦
    put(0x00A6, normalize_glyph([
        rect(0.0, -140.0, st * 0.78, (H - 50.0) * 0.5 - 48.0),
        rect(0.0, (H - 50.0) * 0.5 + 48.0, st * 0.78, H + 90.0),
    ], 92 * sb, 92 * sb))
    # §
    put(0x00A7, normalize_glyph([
        arc_stroke(165.0, H * 0.72, 130.0, 130.0, st * 0.76, hb * 0.76, 20.0, 210.0, cap_mode="radial"),
        arc_stroke(165.0, H * 0.28, 130.0, 130.0, st * 0.76, hb * 0.76, 200.0, 390.0, cap_mode="radial"),
        arc_stroke(165.0, H * 0.50, 145.0, 135.0, st * 0.76, hb * 0.76, -85.0, 95.0, cap_mode="radial"),
        arc_stroke(165.0, H * 0.50, 145.0, 135.0, st * 0.76, hb * 0.76, 95.0, 275.0, cap_mode="radial"),
    ], 56 * sb, 56 * sb))
    # ¨
    put(0x00A8, normalize_glyph([_dot(0.0, H + 95.0, st * 0.50), _dot(170.0, H + 95.0, st * 0.50)], 72 * sb, 72 * sb))
    # ©
    def _circled(src_cs: GlyphContours, scale: float = 0.50) -> GlyphDef:
        inner = scale_contours(src_cs, scale, scale, 0.0, 0.0)
        bb = glyph_bbox(inner)
        cx_i = (bb[0] + bb[2]) * 0.5
        cy_i = (bb[1] + bb[3]) * 0.5
        outer = ring(320.0, H * 0.5, 320.0, 320.0, st * 0.65, hb * 0.65)
        return normalize_glyph(outer + shift_contours(inner, 320.0 - cx_i, H * 0.5 - cy_i), 46 * sb, 46 * sb)
    put(0x00A9, _circled(upper["C"][0], 0.50))
    # ª
    ac_l, _ = lower["a"]
    put(0x00AA, normalize_glyph(
        shift_contours(scale_contours(ac_l, 0.52, 0.52, 0.0, 0.0), 0.0, H - 270.0)
        + [rect(0.0, H - 325.0, 235.0, H - 325.0 + hb * 0.52)],
        40 * sb, 40 * sb,
    ))
    # «
    def _guillemet(right: bool = False) -> GlyphContours:
        cs = []
        for off in (0.0, 148.0):
            if right:
                cs.append(stroke_line((off, X * 0.5 + 140.0), (off + 125.0, X * 0.5), hb * 0.72))
                cs.append(stroke_line((off + 125.0, X * 0.5), (off, X * 0.5 - 140.0), hb * 0.72))
            else:
                cs.append(stroke_line((off + 125.0, X * 0.5 + 140.0), (off, X * 0.5), hb * 0.72))
                cs.append(stroke_line((off, X * 0.5), (off + 125.0, X * 0.5 - 140.0), hb * 0.72))
        return cs
    put(0x00AB, normalize_glyph(_guillemet(False), 48 * sb, 48 * sb))
    # ¬
    put(0x00AC, normalize_glyph([
        rect(0.0, H * 0.44, 340.0, H * 0.44 + hb * 0.80),
        rect(340.0 - st * 0.80, H * 0.24, 340.0, H * 0.44 + hb * 0.80),
    ], 52 * sb, 52 * sb))
    # soft hyphen
    put(0x00AD, normalize_glyph([rect(0.0, H * 0.40 - hb * 0.44, 240.0, H * 0.40 + hb * 0.44)], 48 * sb, 48 * sb))
    # ®
    put(0x00AE, _circled(upper["R"][0], 0.48))
    # ¯
    put(0x00AF, normalize_glyph([rect(0.0, H + 75.0, 290.0, H + 75.0 + hb * 0.78)], 54 * sb, 54 * sb))
    # °
    put(0x00B0, normalize_glyph(ring(106.0, H - 106.0, 106.0, 106.0, st * 0.62, hb * 0.62), 38 * sb, 38 * sb))
    # ±
    put(0x00B1, normalize_glyph([
        rect(0.0, H * 0.48, 340.0, H * 0.48 + hb * 0.82),
        rect(170.0 - hb * 0.41, H * 0.48 - 140.0, 170.0 + hb * 0.41, H * 0.48 + 140.0 + hb * 0.82),
        rect(0.0, 0.0, 340.0, hb * 0.82),
    ], 56 * sb, 56 * sb))
    # ² ³ ¹
    put(0x00B2, normalize_glyph(shift_contours(scale_contours(digits["2"][0], 0.56, 0.56, 0.0, 0.0), 0.0, H - 365.0), 34 * sb, 34 * sb))
    put(0x00B3, normalize_glyph(shift_contours(scale_contours(digits["3"][0], 0.56, 0.56, 0.0, 0.0), 0.0, H - 365.0), 34 * sb, 34 * sb))
    put(0x00B4, normalize_glyph([stroke_line((125.0, H + 52.0), (0.0, H - 56.0), hb * 0.86)], 68 * sb, 68 * sb))  # ´
    # µ
    uc_l, _ = lower["u"]
    put(0x00B5, normalize_glyph(uc_l + [rect(60.0, D, 60.0 + spec.l_stem, 60.0)], 56 * sb, 56 * sb))
    # ¶
    put(0x00B6, normalize_glyph([
        rect(190.0, 0.0, 190.0 + st * 0.78, H),
        rect(300.0, 0.0, 300.0 + st * 0.78, H),
        rect(160.0, H - hb * 0.8, 378.0, H),
        arc_stroke(170.0, H - 155.0, 155.0, 155.0, st * 0.8, hb * 0.8, 90.0, 270.0, cap_mode="radial"),
    ], 48 * sb, 48 * sb))
    # ·
    put(0x00B7, normalize_glyph([_dot(dot_r * 0.9, H * 0.44, dot_r * 0.9)], 66 * sb, 66 * sb))
    # ¸
    put(0x00B8, normalize_glyph([
        stroke_line((85.0, 0.0), (45.0, -90.0), hb * 0.62),
        arc_stroke(52.0, -108.0, 58.0, 54.0, st * 0.52, hb * 0.52, -135.0, 65.0, cap_mode="radial"),
    ], 70 * sb, 70 * sb))
    put(0x00B9, normalize_glyph(shift_contours(scale_contours(digits["1"][0], 0.56, 0.56, 0.0, 0.0), 0.0, H - 365.0), 34 * sb, 34 * sb))
    oc_l, _ = lower["o"]
    put(0x00BA, normalize_glyph(
        shift_contours(scale_contours(oc_l, 0.52, 0.52, 0.0, 0.0), 0.0, H - 270.0)
        + [rect(0.0, H - 325.0, 225.0, H - 325.0 + hb * 0.52)],
        40 * sb, 40 * sb,
    ))
    put(0x00BB, normalize_glyph(_guillemet(True), 48 * sb, 48 * sb))  # »
    # ¼ ½ ¾
    def _frac(num: str, den: str) -> GlyphDef:
        nc = scale_contours(digits[num][0], 0.50, 0.50, 0.0, 0.0)
        nc = shift_contours(nc, 0.0, H - 350.0)
        sl = stroke_diag_hcut((420.0, H), (140.0, 0.0), dg * 0.62)
        dc = scale_contours(digits[den][0], 0.50, 0.50, 0.0, 0.0)
        dc = shift_contours(dc, 360.0, 0.0)
        return normalize_glyph(nc + [sl] + dc, 38 * sb, 38 * sb)
    put(0x00BC, _frac("1", "4"))
    put(0x00BD, _frac("1", "2"))
    put(0x00BE, _frac("3", "4"))
    # ¿
    def _iquest():
        r = 160.0 + st * 0.25
        cx = r
        bot_cy = r - OV - 120.0
        arc = arc_stroke(cx, bot_cy, r, r, st * 0.92, hb * 0.92, 118.0, 355.0, cap_mode="radial")
        stem = rect(cx - st * 0.46, bot_cy + r * 0.65, cx + st * 0.46, X - dot_r * 2.0 - 40.0)
        d = _dot(cx, X - dot_r)
        return normalize_glyph([arc, stem, d], 40 * sb, 44 * sb)
    put(0x00BF, _iquest())

    # × and ÷ (Latin-1 slots 0x00D7 and 0x00F7)
    put(0x00D7, normalize_glyph([
        stroke_line((0.0, H * 0.44 - 135.0), (270.0, H * 0.44 + 135.0), hb * 0.82),
        stroke_line((0.0, H * 0.44 + 135.0), (270.0, H * 0.44 - 135.0), hb * 0.82),
    ], 58 * sb, 58 * sb))
    put(0x00F7, normalize_glyph([
        rect(0.0, H * 0.44 - hb * 0.42, 340.0, H * 0.44 + hb * 0.42),
        _dot(170.0, H * 0.44 + 135.0, dot_r * 0.86),
        _dot(170.0, H * 0.44 - 135.0, dot_r * 0.86),
    ], 56 * sb, 56 * sb))

    # --- General punctuation U+2010..U+2027 ---
    hy_y0, hy_y1 = H * 0.40 - hb * 0.44, H * 0.40 + hb * 0.44
    put(0x2010, normalize_glyph([rect(0.0, hy_y0, 240.0, hy_y1)], 48 * sb, 48 * sb))  # hyphen
    put(0x2011, normalize_glyph([rect(0.0, hy_y0, 240.0, hy_y1)], 48 * sb, 48 * sb))  # nb-hyphen
    put(0x2012, normalize_glyph([rect(0.0, hy_y0, 380.0, hy_y1)], 42 * sb, 42 * sb))  # figure dash
    put(0x2013, normalize_glyph([rect(0.0, hy_y0, 440.0, hy_y1)], 36 * sb, 36 * sb))  # en dash
    put(0x2014, normalize_glyph([rect(0.0, hy_y0, 820.0, hy_y1)], 24 * sb, 24 * sb))  # em dash
    put(0x2015, normalize_glyph([rect(0.0, hy_y0, 880.0, hy_y1)], 18 * sb, 18 * sb))  # horiz bar
    put(0x2016, normalize_glyph([
        rect(0.0, -140.0, st * 0.72, H + 90.0),
        rect(st * 0.72 + 78.0, -140.0, st * 1.44 + 78.0, H + 90.0),
    ], 70 * sb, 70 * sb))  # ‖
    put(0x2017, normalize_glyph([
        rect(0.0, -90.0, 440.0, -90.0 + hb * 0.65),
        rect(0.0, -175.0, 440.0, -175.0 + hb * 0.65),
    ], 12 * sb, 12 * sb))  # ‗
    put(0x2018, normalize_glyph(_quote_mark(dot_r, H, flip=True), 52 * sb, 52 * sb))  # ‘
    put(0x2019, normalize_glyph(_quote_mark(dot_r, H, flip=False), 52 * sb, 52 * sb))  # ’
    put(0x201A, normalize_glyph(_comma_shape(dot_r, dot_r), 54 * sb, 54 * sb))  # ‚
    put(0x201B, normalize_glyph(_quote_mark(dot_r, H, flip=True), 52 * sb, 52 * sb))  # ‛
    put(0x201C, normalize_glyph(_quote_mark(dot_r, H, flip=True) + _quote_mark(dot_r + 125.0, H, flip=True), 50 * sb, 50 * sb))  # “
    put(0x201D, normalize_glyph(_quote_mark(dot_r, H, flip=False) + _quote_mark(dot_r + 125.0, H, flip=False), 50 * sb, 50 * sb))  # ”
    put(0x201E, normalize_glyph(_comma_shape(dot_r, dot_r) + _comma_shape(dot_r + 125.0, dot_r), 50 * sb, 50 * sb))  # „
    put(0x201F, normalize_glyph(_quote_mark(dot_r, H, flip=True) + _quote_mark(dot_r + 125.0, H, flip=True), 50 * sb, 50 * sb))  # ‟
    # † ‡
    put(0x2020, normalize_glyph([
        rect(115.0 - st * 0.42, -90.0, 115.0 + st * 0.42, H),
        rect(0.0, H - 220.0, 230.0, H - 220.0 + hb * 0.78),
    ], 58 * sb, 58 * sb))
    put(0x2021, normalize_glyph([
        rect(115.0 - st * 0.42, -90.0, 115.0 + st * 0.42, H),
        rect(0.0, H - 205.0, 230.0, H - 205.0 + hb * 0.74),
        rect(0.0, 105.0, 230.0, 105.0 + hb * 0.74),
    ], 58 * sb, 58 * sb))
    # • ‣ ․ ‥ … ‧
    put(0x2022, normalize_glyph([_dot(118.0, H * 0.44, 118.0)], 78 * sb, 78 * sb))
    put(0x2023, normalize_glyph([poly([(0.0, H * 0.44 + 120.0), (220.0, H * 0.44), (0.0, H * 0.44 - 120.0)])], 72 * sb, 72 * sb))
    put(0x2024, normalize_glyph([_dot(dot_r, dot_r)], 58 * sb, 58 * sb))
    put(0x2025, normalize_glyph([_dot(dot_r, dot_r), _dot(dot_r + 185.0, dot_r)], 58 * sb, 58 * sb))
    put(0x2026, normalize_glyph([_dot(dot_r, dot_r), _dot(dot_r + 185.0, dot_r), _dot(dot_r + 370.0, dot_r)], 58 * sb, 58 * sb))
    put(0x2027, normalize_glyph([_dot(dot_r * 0.85, H * 0.44, dot_r * 0.85)], 68 * sb, 68 * sb))

    # € (Euro sign U+20AC)
    rx_e = H * 0.5 + OV
    ry_e = H * 0.5 + OV
    e_arc = arc_stroke(rx_e, H * 0.5, rx_e, ry_e, st, hb, 46.0, 314.0, cap_mode="radial")
    bar_th = hb * 0.72
    e_b1 = rect(-52.0, H * 0.555, rx_e * 1.48, H * 0.555 + bar_th)
    e_b2 = rect(-52.0, H * 0.445 - bar_th, rx_e * 1.38, H * 0.445)
    put(0x20AC, normalize_glyph([e_arc, e_b1, e_b2], 32 * sb, 36 * sb))

    return out
