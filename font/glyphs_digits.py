"""Geometric lining digits (0–9) for Damocles Sans."""

from __future__ import annotations

import math
from typing import Dict, Tuple

from .geometry import (
    GlyphContours,
    arc_stroke,
    normalize_glyph,
    poly,
    rect,
    ring,
    stroke_diag_hcut,
)
from .glyphs_upper import stroke_variable_cubic
from .metrics import CAP_HEIGHT, OVERSHOOT, WeightSpec

GlyphDef = Tuple[GlyphContours, int]


def build_digits(spec: WeightSpec) -> Dict[str, GlyphDef]:
    H = float(CAP_HEIGHT)
    OV = float(OVERSHOOT)
    st = spec.stem
    hb = spec.hbar
    dg = spec.diag
    sb = spec.sb_scale

    g: Dict[str, GlyphDef] = {}

    # 0 — Sleek oval geometric zero
    rx0 = 250.0 + st * 0.25
    ry0 = H * 0.5 + OV
    g["0"] = normalize_glyph(ring(rx0, H * 0.5, rx0, ry0, st, hb), 54 * sb, 54 * sb)

    # 1 — Minimal geometric 1 with short angled top flag
    def _build_1() -> GlyphDef:
        w = 180.0 + st
        stem_c = rect(w - st, 0.0, w, H)
        flag = poly([
            (w - st, H), (0.0, H - 102.0), (0.0, H - 102.0 - hb * 0.85),
            (w - st, H - hb * 0.85),
        ])
        # Better: crisp horizontal-ish bevel nose
        flag = stroke_diag_hcut((w - st * 0.5, H), (28.0, H - 115.0), hb * 0.90)
        flag = poly([
            (w - st, H), (w, H), (w, H - hb * 1.1),
            (32.0, H - hb * 1.1), (0.0, H - hb * 0.15),
        ])
        # Actually cleanest Futura 1: flat top bevel + clean vertical stem
        stem_c = rect(116.0, 0.0, 116.0 + st, H)
        nose = poly([(0.0, H - hb), (0.0, H), (116.0 + st, H), (116.0 + st, H - hb)])
        return normalize_glyph([stem_c, nose], 50 * sb, 98 * sb)
    g["1"] = _build_1()

    # 2 — Clean circular top arch + straight diagonal down to flat foot
    def _build_2() -> GlyphDef:
        r = 185.0 + st * 0.35
        cx = r + 14.0
        cy = H + OV - r
        arch = arc_stroke(cx, cy, r, r, st, hb, -28.0, 174.0, cap_mode="radial")
        a_r = math.radians(-28.0)
        px = cx + (r - st * 0.50) * math.cos(a_r)
        py = cy + (r - hb * 0.50) * math.sin(a_r)
        diag = stroke_diag_hcut((px, py), (dg * 0.58, hb * 0.25), dg * 0.96)
        foot = rect(0.0, 0.0, cx + r, hb)
        return normalize_glyph([arch, diag, foot], 42 * sb, 44 * sb)
    g["2"] = _build_2()

    # 3 — Two stacked open circular arcs overlapping cleanly at center waist
    def _build_3() -> GlyphDef:
        rt = 168.0 + st * 0.30
        rb = 192.0 + st * 0.30
        cx = max(rt, rb)
        top_cy = H + OV - rt
        bot_cy = rb - OV
        top_a = arc_stroke(cx, top_cy, rt, rt, st, hb, -98.0, 152.0, cap_mode="radial")
        bot_a = arc_stroke(cx, bot_cy, rb, rb, st, hb, -158.0, 98.0, cap_mode="radial")
        return normalize_glyph([top_a, bot_a], 42 * sb, 46 * sb)
    g["3"] = _build_3()

    # 4 — Sharp apex diagonal 4 (matching A/V geometry)
    def _build_4() -> GlyphDef:
        w = 456.0 + st * 0.55
        bar_y = 185.0
        stem_x = w - st - 78.0
        stem_c = rect(stem_x, 0.0, stem_x + st, H + OV)
        diag = stroke_diag_hcut((stem_x + st * 0.55, H + OV), (dg * 0.56, bar_y + hb * 0.25), dg * 0.96)
        bar = rect(0.0, bar_y, w, bar_y + hb)
        return normalize_glyph([stem_c, diag, bar], 34 * sb, 34 * sb)
    g["4"] = _build_4()

    # 5 — Crisp flat top + short vertical stem + generous open circular belly
    def _build_5() -> GlyphDef:
        rb = 205.0 + st * 0.32
        cx = rb
        bot_cy = rb - OV
        belly = arc_stroke(cx, bot_cy, rb, rb, st, hb, -158.0, 128.0, cap_mode="radial")
        top_b = rect(58.0, H - hb, cx + rb - 28.0, H)
        left_s = rect(58.0, bot_cy + rb * 0.42, 58.0 + st, H)
        return normalize_glyph([top_b, left_s, belly], 42 * sb, 46 * sb)
    g["5"] = _build_5()

    # 6 — Clean circular lower bowl + angled geometric top spine
    def _build_6() -> GlyphDef:
        rb = 212.0 + st * 0.32
        cx = rb
        cy = rb - OV
        bowl = ring(cx, cy, rb, rb, st, hb)
        # Straight diagonal spine rising from upper-left tangent to top-center
        spine = stroke_diag_hcut((cx - rb + dg * 0.52, cy + rb * 0.20), (cx + rb * 0.34, H), dg * 0.95)
        return normalize_glyph([bowl[0], bowl[1], spine], 48 * sb, 48 * sb)
    g["6"] = _build_6()

    # 7 — Crisp flat top bar + sweeping sharp diagonal
    def _build_7() -> GlyphDef:
        w = 418.0 + st * 0.40
        top_b = rect(0.0, H - hb, w, H)
        diag = stroke_diag_hcut((w - dg * 0.55, H - hb * 0.2), (dg * 1.15, 0.0), dg * 0.98)
        return normalize_glyph([top_b, diag], 36 * sb, 36 * sb)
    g["7"] = _build_7()

    # 8 — Stacked pure geometric rings (lower slightly wider)
    def _build_8() -> GlyphDef:
        rt = 166.0 + st * 0.28
        rb = 198.0 + st * 0.28
        cx = rb
        top_cy = H + OV - rt
        bot_cy = rb - OV
        top_r = ring(cx, top_cy, rt, rt, st * 0.94, hb * 0.94)
        bot_r = ring(cx, bot_cy, rb, rb, st * 0.98, hb * 0.98)
        return normalize_glyph([top_r[0], bot_r[0], top_r[1], bot_r[1]], 46 * sb, 46 * sb)
    g["8"] = _build_8()

    # 9 — Inverted 6: crisp circular upper bowl + angled descender spine
    def _build_9() -> GlyphDef:
        rt = 212.0 + st * 0.32
        cx = rt
        cy = H + OV - rt
        bowl = ring(cx, cy, rt, rt, st, hb)
        spine = stroke_diag_hcut((cx + rt - dg * 0.52, cy - rt * 0.20), (cx - rt * 0.34, 0.0), dg * 0.95)
        return normalize_glyph([bowl[0], bowl[1], spine], 48 * sb, 48 * sb)
    g["9"] = _build_9()

    return g
