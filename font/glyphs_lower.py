"""Lowercase geometric sans glyph builders (a–z) for Damocles Sans."""

from __future__ import annotations

import math
from typing import Dict, Tuple

from .geometry import (
    GlyphContours,
    arc_stroke,
    ellipse,
    normalize_glyph,
    poly,
    rect,
    ring,
    stroke_diag_hcut,
)
from .glyphs_upper import build_s_contour
from .metrics import ASCENDER, DESCENDER, SMALL_OVERSHOOT, X_HEIGHT, WeightSpec

GlyphDef = Tuple[GlyphContours, int]


def build_lower(spec: WeightSpec) -> Dict[str, GlyphDef]:
    X = float(X_HEIGHT)
    A = float(ASCENDER)
    D = float(DESCENDER)
    OV = float(SMALL_OVERSHOOT)
    st = spec.l_stem
    hb = spec.l_hbar
    dg = spec.l_diag
    sb = spec.sb_scale

    g: Dict[str, GlyphDef] = {}
    rx_o = X * 0.505 + OV * 0.7
    ry_o = X * 0.5 + OV
    cy_o = X * 0.5

    def _arch_right(x0: float, y_bot: float, width: float, arch_top: float, right_y_bot: float) -> GlyphContours:
        """Single geometric arch used for n, m, h."""
        r_out = max(40.0, width * 0.50)
        cx = x0 + width - r_out
        y_join = arch_top - r_out * 0.90
        arch = arc_stroke(cx, y_join, r_out, r_out * 0.92 + OV, st, hb, 0.0, 180.0, cap_mode="radial")
        right_leg = rect(x0 + width - st, right_y_bot, x0 + width, y_join + 4.0)
        return [arch, right_leg]

    # a — Single-story geometric Futura/Jost 'a'
    {
        r_a := rx_o
    } if False else None
    def _build_a() -> GlyphDef:
        bowl = ring(rx_o, cy_o, rx_o, ry_o, st, hb)
        stem = rect(rx_o * 2.0 - st, 0.0, rx_o * 2.0, X)
        return normalize_glyph([bowl[0], bowl[1], stem], 52 * sb, 64 * sb)
    g["a"] = _build_a()

    # b — Ascender stem + circular bowl
    def _build_b() -> GlyphDef:
        bowl = ring(rx_o, cy_o, rx_o, ry_o, st, hb)
        stem = rect(0.0, 0.0, st, A)
        return normalize_glyph([bowl[0], bowl[1], stem], 64 * sb, 52 * sb)
    g["b"] = _build_b()

    # c — Open circular c
    def _build_c() -> GlyphDef:
        c = arc_stroke(rx_o, cy_o, rx_o, ry_o, st, hb, 46.0, 314.0, cap_mode="radial")
        return normalize_glyph([c], 48 * sb, 34 * sb)
    g["c"] = _build_c()

    # d — Circular bowl + ascender stem
    def _build_d() -> GlyphDef:
        bowl = ring(rx_o, cy_o, rx_o, ry_o, st, hb)
        stem = rect(rx_o * 2.0 - st, 0.0, rx_o * 2.0, A)
        return normalize_glyph([bowl[0], bowl[1], stem], 52 * sb, 64 * sb)
    g["d"] = _build_d()

    # e — Circular bowl with crisp horizontal crossbar
    def _build_e() -> GlyphDef:
        c = arc_stroke(rx_o, cy_o, rx_o, ry_o, st, hb, 0.0, 326.0, cap_mode="radial")
        bar_y0 = cy_o - hb * 0.16
        bar_y1 = bar_y0 + hb * 0.90
        bar = rect(st * 0.65, bar_y0, rx_o * 2.0 - 2.0, bar_y1)
        return normalize_glyph([c, bar], 48 * sb, 44 * sb)
    g["e"] = _build_e()

    # f — Crisp geometric vertical stem + tight top arch + crossbar
    def _build_f() -> GlyphDef:
        r = 108.0 + st * 0.25
        y_join = A - r - 6.0
        stem_c = rect(0.0, 0.0, st, y_join + 4.0)
        hook = arc_stroke(r, y_join, r, r + OV * 0.6, st, hb, 76.0, 180.0, cap_mode="radial")
        bar = rect(-54.0, X - hb, r + 44.0, X)
        return normalize_glyph([stem_c, hook, bar], 28 * sb, 22 * sb)
    g["f"] = _build_f()

    # g — Single-story geometric 'g' with descending hook
    def _build_g() -> GlyphDef:
        bowl = ring(rx_o, cy_o, rx_o, ry_o, st, hb)
        right_x = rx_o * 2.0
        stem_c = rect(right_x - st, 0.0, right_x, X)
        r_h = rx_o * 0.94
        y_join = D + r_h + 18.0
        hook = arc_stroke(right_x - r_h, y_join, r_h, r_h + OV, st, hb, 204.0, 360.0, cap_mode="radial")
        desc = rect(right_x - st, y_join - 4.0, right_x, 12.0)
        return normalize_glyph([bowl[0], bowl[1], stem_c, desc, hook], 52 * sb, 62 * sb)
    g["g"] = _build_g()

    # h — Ascender stem + geometric arch
    def _build_h() -> GlyphDef:
        w = 342.0 + st * 1.1
        stem_c = rect(0.0, 0.0, st, A)
        arch_cs = _arch_right(0.0, 0.0, w, X, 0.0)
        return normalize_glyph([stem_c] + arch_cs, 64 * sb, 60 * sb)
    g["h"] = _build_h()

    # i — Stem + circular dot
    def _build_i() -> GlyphDef:
        stem_c = rect(0.0, 0.0, st, X)
        dot_r = st * 0.60
        dot = ellipse(st * 0.5, X + 118.0 + dot_r * 0.35, dot_r, dot_r, hole=False)
        return normalize_glyph([stem_c, dot], 66 * sb, 66 * sb)
    g["i"] = _build_i()

    # j — Stem descending into compact hook + circular dot
    def _build_j() -> GlyphDef:
        r = 108.0 + st * 0.30
        stem_c = rect(r - st, -76.0, r, X)
        hook = arc_stroke(0.0, -76.0, r, -D + 76.0 + OV * 0.4 - 140.0, st, hb, 260.0, 360.0, cap_mode="radial")
        # Cleaner hook centered around y = D + r
        y_join = D + r + 8.0
        stem_c = rect(r - st, y_join - 4.0, r, X)
        hook = arc_stroke(0.0, y_join, r, r + OV * 0.5, st, hb, 250.0, 360.0, cap_mode="radial")
        dot_r = st * 0.60
        dot = ellipse(r - st * 0.5, X + 118.0 + dot_r * 0.35, dot_r, dot_r, hole=False)
        return normalize_glyph([stem_c, hook, dot], 22 * sb, 66 * sb)
    g["j"] = _build_j()

    # k — Ascender stem + crisp diagonal legs
    def _build_k() -> GlyphDef:
        w = 342.0 + st * 0.65
        stem_c = rect(0.0, 0.0, st, A)
        meet_y = X * 0.44
        arm = stroke_diag_hcut((st * 0.85, meet_y), (w - dg * 0.56, X), dg)
        lx0 = st * 0.85 + (w - dg * 0.56 - st * 0.85) * 0.28
        ly0 = meet_y + (X - meet_y) * 0.28
        leg = stroke_diag_hcut((lx0, ly0), (w - dg * 0.50 + 16.0, 0.0), dg)
        return normalize_glyph([stem_c, arm, leg], 64 * sb, 28 * sb)
    g["k"] = _build_k()

    # l — Pure tall geometric vertical stem
    g["l"] = normalize_glyph([rect(0.0, 0.0, st, A)], 66 * sb, 66 * sb)

    # m — Stem + double geometric arch
    def _build_m() -> GlyphDef:
        bay = 290.0 + st * 0.85
        stem_c = rect(0.0, 0.0, st, X)
        a1 = _arch_right(0.0, 0.0, bay, X, 0.0)
        a2 = _arch_right(bay - st, 0.0, bay, X, 0.0)
        return normalize_glyph([stem_c] + a1 + a2, 64 * sb, 60 * sb)
    g["m"] = _build_m()

    # n — Stem + single geometric arch
    def _build_n() -> GlyphDef:
        w = 342.0 + st * 1.1
        stem_c = rect(0.0, 0.0, st, X)
        arch_cs = _arch_right(0.0, 0.0, w, X, 0.0)
        return normalize_glyph([stem_c] + arch_cs, 64 * sb, 60 * sb)
    g["n"] = _build_n()

    # o — Pure geometric circle
    g["o"] = normalize_glyph(ring(rx_o, cy_o, rx_o, ry_o, st, hb), 48 * sb, 48 * sb)

    # p — Descender stem + circular bowl
    def _build_p() -> GlyphDef:
        bowl = ring(rx_o, cy_o, rx_o, ry_o, st, hb)
        stem = rect(0.0, D, st, X)
        return normalize_glyph([bowl[0], bowl[1], stem], 64 * sb, 52 * sb)
    g["p"] = _build_p()

    # q — Circular bowl + descender stem
    def _build_q() -> GlyphDef:
        bowl = ring(rx_o, cy_o, rx_o, ry_o, st, hb)
        stem = rect(rx_o * 2.0 - st, D, rx_o * 2.0, X)
        return normalize_glyph([bowl[0], bowl[1], stem], 52 * sb, 64 * sb)
    g["q"] = _build_q()

    # r — Clean stem + short open geometric shoulder
    def _build_r() -> GlyphDef:
        stem_c = rect(0.0, 0.0, st, X)
        r = 165.0 + st * 0.35
        y_join = X - r * 0.96
        shoulder = arc_stroke(r, y_join, r, r * 0.96 + OV, st, hb, 62.0, 180.0, cap_mode="radial")
        return normalize_glyph([stem_c, shoulder], 64 * sb, 22 * sb)
    g["r"] = _build_r()

    # s — Optical sweeping geometric s
    def _build_s() -> GlyphDef:
        half_t = 168.0 + st * 0.25
        half_b = 186.0 + st * 0.25
        s_c = build_s_contour(half_b, -OV, X + OV, half_t, half_b, st * 0.97, hb * 0.97)
        return normalize_glyph([s_c], 40 * sb, 40 * sb)
    g["s"] = _build_s()

    # t — Clean Futura/Jost vertical cross t
    def _build_t() -> GlyphDef:
        stem_c = rect(64.0, 0.0, 64.0 + st, A - 86.0)
        bar = rect(0.0, X - hb, 64.0 + st + 76.0, X)
        return normalize_glyph([stem_c, bar], 18 * sb, 22 * sb)
    g["t"] = _build_t()

    # u — Inverted n arch + right stem
    def _build_u() -> GlyphDef:
        w = 342.0 + st * 1.1
        r_out = w * 0.50
        cx = r_out
        y_join = r_out * 0.90
        left_w = rect(0.0, y_join - 4.0, st, X)
        right_w = rect(w - st, 0.0, w, X)
        bot = arc_stroke(cx, y_join, r_out, r_out * 0.92 + OV, st, hb, 180.0, 360.0, cap_mode="radial")
        return normalize_glyph([left_w, right_w, bot], 60 * sb, 64 * sb)
    g["u"] = _build_u()

    # v — Sharp bottom vertex with overshoot
    def _build_v() -> GlyphDef:
        w = 408.0 + st * 0.45
        cx = w * 0.5
        d1 = stroke_diag_hcut((dg * 0.54, X), (cx, -OV), dg)
        d2 = stroke_diag_hcut((w - dg * 0.54, X), (cx, -OV), dg)
        return normalize_glyph([d1, d2], 18 * sb, 18 * sb)
    g["v"] = _build_v()

    # w — Crisp 4-stroke geometric w
    def _build_w() -> GlyphDef:
        w = 590.0 + st * 0.65
        x0, x4 = dg * 0.52, w - dg * 0.52
        x2 = w * 0.5
        x1 = x0 + (x2 - x0) * 0.52
        x3 = x4 - (x4 - x2) * 0.52
        mid_y = X + OV * 0.45
        d1 = stroke_diag_hcut((x0, X), (x1, -OV), dg * 0.92)
        d2 = stroke_diag_hcut((x1, -OV), (x2, mid_y), dg * 0.90)
        d3 = stroke_diag_hcut((x2, mid_y), (x3, -OV), dg * 0.90)
        d4 = stroke_diag_hcut((x3, -OV), (x4, X), dg * 0.92)
        return normalize_glyph([d1, d2, d3, d4], 16 * sb, 16 * sb)
    g["w"] = _build_w()

    # x — Symmetric crossing diagonals
    def _build_x() -> GlyphDef:
        w = 388.0 + st * 0.55
        d1 = stroke_diag_hcut((dg * 0.54, X), (w - dg * 0.54, 0.0), dg)
        d2 = stroke_diag_hcut((w - dg * 0.54, X), (dg * 0.54, 0.0), dg)
        return normalize_glyph([d1, d2], 22 * sb, 22 * sb)
    g["x"] = _build_x()

    # y — Geometric diagonal y descending to baseline-D
    def _build_y() -> GlyphDef:
        w = 408.0 + st * 0.45
        cx = w * 0.5
        d1 = stroke_diag_hcut((dg * 0.54, X), (cx, 12.0), dg)
        d2 = stroke_diag_hcut((w - dg * 0.54, X), (cx - dg * 0.14, 12.0), dg)
        # Continue right stroke down cleanly to descender
        tail = stroke_diag_hcut((cx, 26.0), (cx - (cx * 0.44), D), dg * 0.98)
        return normalize_glyph([d1, d2, tail], 18 * sb, 18 * sb)
    g["y"] = _build_y()

    # z — Top/bottom bars + crisp diagonal
    def _build_z() -> GlyphDef:
        w = 368.0 + st * 0.40
        top_b = rect(0.0, X - hb, w, X)
        bot_b = rect(0.0, 0.0, w, hb)
        diag = stroke_diag_hcut((w - dg * 0.62, X - hb * 0.12), (dg * 0.62, hb * 0.12), dg * 0.96)
        return normalize_glyph([top_b, bot_b, diag], 36 * sb, 36 * sb)
    g["z"] = _build_z()

    return g
