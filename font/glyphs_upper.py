"""Uppercase geometric sans glyph builders (A–Z) for Damocles Sans."""

from __future__ import annotations

import math
from typing import Dict, List, Tuple

from .geometry import (
    Contour,
    GlyphContours,
    Point,
    arc_cubics,
    arc_stroke,
    ellipse,
    ensure_winding,
    line_intersect,
    normalize_glyph,
    poly,
    rect,
    ring,
    rounded_bowl_right,
    stroke_diag_hcut,
    stroke_line,
)
from .metrics import CAP_HEIGHT, OVERSHOOT, WeightSpec

GlyphDef = Tuple[GlyphContours, int]


def _sample_cubic_chain(
    start: Point, segs: List[Tuple[Point, Point, Point]], steps: int = 24
) -> List[Tuple[Point, Point]]:
    """Return list of (position, unit_tangent) along a chain of cubic Béziers."""
    out: List[Tuple[Point, Point]] = []
    cur = start
    for idx, (c1, c2, p3) in enumerate(segs):
        i0 = 0 if idx == 0 else 1
        for i in range(i0, steps + 1):
            t = i / steps
            mt = 1.0 - t
            x = mt**3 * cur[0] + 3 * mt**2 * t * c1[0] + 3 * mt * t**2 * c2[0] + t**3 * p3[0]
            y = mt**3 * cur[1] + 3 * mt**2 * t * c1[1] + 3 * mt * t**2 * c2[1] + t**3 * p3[1]
            dx = 3 * mt**2 * (c1[0] - cur[0]) + 6 * mt * t * (c2[0] - c1[0]) + 3 * t**2 * (p3[0] - c2[0])
            dy = 3 * mt**2 * (c1[1] - cur[1]) + 6 * mt * t * (c2[1] - c1[1]) + 3 * t**2 * (p3[1] - c2[1])
            ln = math.hypot(dx, dy) or 1.0
            out.append(((x, y), (dx / ln, dy / ln)))
        cur = p3
    return out


def stroke_variable_cubic(
    start: Point,
    segs: List[Tuple[Point, Point, Point]],
    stem: float,
    hbar: float,
    steps: int = 20,
    end_cap_vertical: bool = False,
) -> Contour:
    """Smoothly stroke a cubic spine with optical thickness:
    horizontal tangent -> hbar, vertical tangent -> stem.
    """
    samples = _sample_cubic_chain(start, segs, steps=steps)
    left: List[Point] = []
    right: List[Point] = []
    for (x, y), (tx, ty) in samples:
        nx, ny = -ty, tx
        # Thickness depends on normal direction:
        # horizontal tangent (tx=1, ty=0) -> normal vertical (nx=0, ny=1) -> hbar
        # vertical tangent   (tx=0, ty=1) -> normal horiz    (nx=1, ny=0) -> stem
        hw = 0.5 * math.hypot(stem * nx, hbar * ny)
        left.append((x + nx * hw, y + ny * hw))
        right.append((x - nx * hw, y - ny * hw))
    pts = left + list(reversed(right))
    return poly(pts, hole=False)


def build_s_contour(
    cx: float, y0: float, y1: float,
    half_w_top: float, half_w_bot: float,
    stem: float, hbar: float,
) -> Contour:
    """Clean, optically balanced geometric S / s spine."""
    h = y1 - y0
    ym = y0 + h * 0.525
    # Centerline keeps outer extremes near y0+hbar/2 .. y1-hbar/2
    yt = y1 - hbar * 0.5
    yb = y0 + hbar * 0.5
    rx_t = max(20.0, half_w_top - stem * 0.5)
    rx_b = max(20.0, half_w_bot - stem * 0.5)

    # Start upper-right tip -> arch over top -> left upper shoulder -> diagonal spine -> right lower belly -> bottom -> lower-left tip
    p0 = (cx + rx_t * 0.90, yt - h * 0.135)
    p1 = (cx, yt)
    p2 = (cx - rx_t * 0.90, yt - h * 0.195)
    p3 = (cx, ym)
    p4 = (cx + rx_b * 0.96, yb + h * 0.215)
    p5 = (cx, yb)
    p6 = (cx - rx_b * 0.95, yb + h * 0.165)

    segs = [
        # Upper right tip up to top apex
        ((cx + rx_t * 0.72, yt - h * 0.015), (cx + rx_t * 0.36, yt), p1),
        # Top apex around to upper left side
        ((cx - rx_t * 0.50, yt), (cx - rx_t * 0.90, yt - h * 0.070), p2),
        # Upper left shoulder swooping smoothly across center spine
        ((cx - rx_t * 0.90, yt - h * 0.305), (cx - rx_t * 0.45, ym + h * 0.105), p3),
        # Center spine swooping into right lower belly
        ((cx + rx_b * 0.52, ym - h * 0.115), (cx + rx_b * 0.96, yb + h * 0.330), p4),
        # Right lower belly around to bottom nadir
        ((cx + rx_b * 0.96, yb + h * 0.075), (cx + rx_b * 0.52, yb), p5),
        # Bottom nadir sweeping up to lower-left tip
        ((cx - rx_b * 0.42, yb), (cx - rx_b * 0.80, yb + h * 0.025), p6),
    ]
    return stroke_variable_cubic(p0, segs, stem=stem, hbar=hbar, steps=18)


def build_upper(spec: WeightSpec) -> Dict[str, GlyphDef]:
    H = float(CAP_HEIGHT)
    OV = float(OVERSHOOT)
    st = spec.stem
    hb = spec.hbar
    dg = spec.diag
    sb = spec.sb_scale

    g: Dict[str, GlyphDef] = {}

    # A — Sharp apex with overshoot, low balanced crossbar
    {
        (w := 640.0 + st * 0.5)
    }
    def _build_A() -> GlyphDef:
        w = 640.0 + st * 0.45
        cx = w * 0.5
        apex_y = H + OV
        left_bot = dg * 0.52
        right_bot = w - dg * 0.52
        # Outer diagonal slopes
        l_out_0, l_out_1 = (0.0, 0.0), (cx, apex_y)
        r_out_0, r_out_1 = (w, 0.0), (cx, apex_y)
        slope_dx = cx
        slope_dy = apex_y
        hw = dg * math.hypot(slope_dx, slope_dy) / slope_dy * 0.5
        # Inner triangle vertices
        inner_top_y = line_intersect(
            (hw * 2.0, 0.0), (cx + hw * 2.0, apex_y),
            (w - hw * 2.0, 0.0), (cx - hw * 2.0, apex_y),
        )[1]
        bar_y0 = 198.0 - hb * 0.25
        bar_y1 = bar_y0 + hb * 0.96
        # Interpolate outer x at bar y
        def lx_out(y): return y * (cx / apex_y)
        def rx_out(y): return w - y * (cx / apex_y)
        def lx_in(y): return hw * 2.0 + y * (cx / apex_y)
        def rx_in(y): return w - hw * 2.0 - y * (cx / apex_y)
        outer = poly([
            (0.0, 0.0), (cx, apex_y), (w, 0.0),
            (w - hw * 2.0, 0.0), (rx_in(bar_y0), bar_y0),
            (lx_in(bar_y0), bar_y0), (hw * 2.0, 0.0),
        ], hole=False)
        inner = poly([
            (lx_in(bar_y1), bar_y1), (cx, inner_top_y), (rx_in(bar_y1), bar_y1),
        ], hole=True)
        return normalize_glyph([outer, inner], 22 * sb, 22 * sb)
    g["A"] = _build_A()

    # B — Balanced geometric two-bowl B (lower bowl slightly wider)
    def _build_B() -> GlyphDef:
        split_y = H * 0.515 + hb * 0.10
        w_top = 468.0 + st * 0.4
        w_bot = 516.0 + st * 0.4
        top_r = (H - (split_y - hb * 0.90)) * 0.5
        bot_r = split_y * 0.5
        # Flat back + rounded bowls built as one crisp outer + two clean holes
        x_t_str = max(st + 60.0, w_top - top_r)
        x_b_str = max(st + 60.0, w_bot - bot_r)
        upper = rounded_bowl_right(0.0, split_y - hb * 0.92, H, x_t_str, top_r, st, hb)
        lower = rounded_bowl_right(0.0, 0.0, split_y, x_b_str, bot_r, st, hb)
        return normalize_glyph([upper[0], lower[0], upper[1], lower[1]], 74 * sb, 52 * sb)
    g["B"] = _build_B()

    # C — Pure circular arc with crisp radial cuts (matches logo!)
    def _build_C() -> GlyphDef:
        rx = H * 0.5 + OV
        ry = H * 0.5 + OV
        c = arc_stroke(rx, H * 0.5, rx, ry, st, hb, 46.0, 314.0, cap_mode="radial")
        return normalize_glyph([c], 50 * sb, 36 * sb)
    g["C"] = _build_C()

    # D — Strong left stem + true semicircular right bowl (matches logo!)
    def _build_D() -> GlyphDef:
        ry = H * 0.5
        rx = ry * 0.96
        x_str = 212.0 + st * 0.55
        contours = rounded_bowl_right(0.0, 0.0, H, x_str, rx, st, hb)
        return normalize_glyph(contours, 74 * sb, 50 * sb)
    g["D"] = _build_D()

    # E — Crisp vertical stem + three optically balanced horizontal bars
    def _build_E() -> GlyphDef:
        w = 435.0 + st * 0.35
        mid_y = H * 0.525 - hb * 0.5
        outer = poly([
            (0.0, 0.0), (0.0, H), (w, H), (w, H - hb),
            (st, H - hb), (st, mid_y + hb), (w * 0.87, mid_y + hb),
            (w * 0.87, mid_y), (st, mid_y), (st, hb),
            (w, hb), (w, 0.0),
        ])
        return normalize_glyph([outer], 74 * sb, 48 * sb)
    g["E"] = _build_E()

    # F — Same proportions as E minus bottom bar
    def _build_F() -> GlyphDef:
        w = 420.0 + st * 0.35
        mid_y = H * 0.525 - hb * 0.5
        outer = poly([
            (0.0, 0.0), (0.0, H), (w, H), (w, H - hb),
            (st, H - hb), (st, mid_y + hb), (w * 0.85, mid_y + hb),
            (w * 0.85, mid_y), (st, mid_y), (st, 0.0),
        ])
        return normalize_glyph([outer], 74 * sb, 36 * sb)
    g["F"] = _build_F()

    # G — Circular arc + crisp horizontal spur entering center-right
    def _build_G() -> GlyphDef:
        rx = H * 0.5 + OV
        ry = H * 0.5 + OV
        cx, cy = rx, H * 0.5
        arc = arc_stroke(cx, cy, rx, ry, st, hb, 46.0, 358.0, cap_mode="radial")
        bar_y1 = cy + hb * 0.15
        bar_y0 = bar_y1 - hb
        bar_x0 = cx + rx * 0.04
        bar_x1 = cx + rx * 0.992
        spur = rect(bar_x0, bar_y0, bar_x1, bar_y1)
        # Short vertical lip closing right edge up to bar_y1
        lip = rect(bar_x1 - st * 0.98, cy - ry * 0.18, bar_x1, bar_y1)
        return normalize_glyph([arc, spur, lip], 50 * sb, 50 * sb)
    g["G"] = _build_G()

    # H — Clean geometric H
    def _build_H() -> GlyphDef:
        w = 490.0 + st * 1.1
        mid_y = H * 0.52 - hb * 0.5
        outer = poly([
            (0.0, 0.0), (0.0, H), (st, H), (st, mid_y + hb),
            (w - st, mid_y + hb), (w - st, H), (w, H),
            (w, 0.0), (w - st, 0.0), (w - st, mid_y),
            (st, mid_y), (st, 0.0),
        ])
        return normalize_glyph([outer], 74 * sb, 74 * sb)
    g["H"] = _build_H()

    # I — Minimal vertical bar
    g["I"] = normalize_glyph([rect(0.0, 0.0, st, H)], 76 * sb, 76 * sb)

    # J — Clean stem sweeping into compact circular bottom hook
    def _build_J() -> GlyphDef:
        r = 165.0 + st * 0.35
        cx = r
        y_join = r + 10.0
        stem_x0 = cx + r - st
        stem_x1 = cx + r
        stem_c = rect(stem_x0, y_join - 6.0, stem_x1, H)
        hook_c = arc_stroke(cx, y_join, r, r + OV, st, hb, 195.0, 360.0, cap_mode="radial")
        return normalize_glyph([stem_c, hook_c], 44 * sb, 72 * sb)
    g["J"] = _build_J()

    # K — Vertical stem + razor-clean diagonal arms joining at stem
    def _build_K() -> GlyphDef:
        w = 458.0 + st * 0.55
        stem_c = rect(0.0, 0.0, st, H)
        meet_y = H * 0.395
        arm_up = stroke_diag_hcut((st * 0.85, meet_y), (w - dg * 0.56, H), dg)
        # Lower leg branches off the upper arm cleanly for geometric poise
        leg_start_x = st * 0.85 + (w - dg * 0.56 - st * 0.85) * 0.32
        leg_start_y = meet_y + (H - meet_y) * 0.32
        leg_dn = stroke_diag_hcut((leg_start_x, leg_start_y), (w - dg * 0.56 + 18.0, 0.0), dg)
        return normalize_glyph([stem_c, arm_up, leg_dn], 74 * sb, 30 * sb)
    g["K"] = _build_K()

    # L — Logo-matched crisp L
    def _build_L() -> GlyphDef:
        w = 398.0 + st * 0.35
        outer = poly([(0.0, 0.0), (0.0, H), (st, H), (st, hb), (w, hb), (w, 0.0)])
        return normalize_glyph([outer], 74 * sb, 32 * sb)
    g["L"] = _build_L()

    # M — Straight vertical outer legs + sharp center V vertex (logo match!)
    def _build_M() -> GlyphDef:
        w = 650.0 + st * 1.15
        cx = w * 0.5
        left_leg = rect(0.0, 0.0, st, H)
        right_leg = rect(w - st, 0.0, w, H)
        v_bot_y = 26.0 - spec.us_weight_class * 0.04
        left_d = stroke_diag_hcut((st * 0.55, H), (cx, v_bot_y), dg * 0.96)
        right_d = stroke_diag_hcut((w - st * 0.55, H), (cx, v_bot_y), dg * 0.96)
        # Tiny vertical nose cap so the outer V apex sits crisp & flat-free
        return normalize_glyph([left_leg, right_leg, left_d, right_d], 72 * sb, 72 * sb)
    g["M"] = _build_M()

    # N — Straight vertical legs + sharp diagonal extending to corner overshoots
    def _build_N() -> GlyphDef:
        w = 505.0 + st * 1.05
        left_leg = rect(0.0, 0.0, st, H)
        right_leg = rect(w - st, 0.0, w, H)
        diag = stroke_diag_hcut((st * 0.52, H), (w - st * 0.52, 0.0), dg * 0.98)
        return normalize_glyph([left_leg, right_leg, diag], 74 * sb, 74 * sb)
    g["N"] = _build_N()

    # O — Near-perfect geometric circle with optical overshoot (logo match!)
    def _build_O() -> GlyphDef:
        rx = H * 0.5 + OV
        ry = H * 0.5 + OV
        return normalize_glyph(ring(rx, H * 0.5, rx, ry, st, hb), 50 * sb, 50 * sb)
    g["O"] = _build_O()

    # P — Clean upper geometric bowl
    def _build_P() -> GlyphDef:
        bowl_y0 = H * 0.435
        ry = (H - bowl_y0) * 0.5
        rx = ry * 0.98
        x_str = 195.0 + st * 0.5
        stem_c = rect(0.0, 0.0, st, H)
        bowl = rounded_bowl_right(0.0, bowl_y0, H, x_str, rx, st, hb)
        return normalize_glyph([stem_c, bowl[0], bowl[1]], 74 * sb, 44 * sb)
    g["P"] = _build_P()

    # Q — Circular O + crisp geometric diagonal tail slicing lower right
    def _build_Q() -> GlyphDef:
        rx = H * 0.5 + OV
        ry = H * 0.5 + OV
        o_cs = ring(rx, H * 0.5, rx, ry, st, hb)
        tail = stroke_line((rx + rx * 0.22, H * 0.29), (rx + rx * 0.92, -36.0), dg * 0.88)
        return normalize_glyph([o_cs[0], o_cs[1], tail], 50 * sb, 44 * sb)
    g["Q"] = _build_Q()

    # R — Clean P bowl + taut straight diagonal leg
    def _build_R() -> GlyphDef:
        bowl_y0 = H * 0.435
        ry = (H - bowl_y0) * 0.5
        rx = ry * 0.96
        x_str = 198.0 + st * 0.5
        stem_c = rect(0.0, 0.0, st, H)
        bowl = rounded_bowl_right(0.0, bowl_y0, H, x_str, rx, st, hb)
        leg_x0 = x_str + rx * 0.14 - dg * 0.35
        leg_x1 = x_str + rx * 0.96
        leg = stroke_diag_hcut((leg_x0, bowl_y0 + hb * 0.45), (leg_x1, 0.0), dg * 0.98)
        return normalize_glyph([stem_c, bowl[0], bowl[1], leg], 74 * sb, 34 * sb)
    g["R"] = _build_R()

    # S — Sweeping optically balanced geometric S
    def _build_S() -> GlyphDef:
        half_t = 228.0 + st * 0.25
        half_b = 248.0 + st * 0.25
        s_c = build_s_contour(half_b, -OV, H + OV, half_t, half_b, st * 0.98, hb * 0.98)
        return normalize_glyph([s_c], 44 * sb, 44 * sb)
    g["S"] = _build_S()

    # T — Crisp horizontal bar + centered vertical stem
    def _build_T() -> GlyphDef:
        w = 510.0 + st * 0.45
        cx = w * 0.5
        outer = poly([
            (0.0, H), (w, H), (w, H - hb),
            (cx + st * 0.5, H - hb), (cx + st * 0.5, 0.0),
            (cx - st * 0.5, 0.0), (cx - st * 0.5, H - hb),
            (0.0, H - hb),
        ])
        return normalize_glyph([outer], 20 * sb, 20 * sb)
    g["T"] = _build_T()

    # U — Straight vertical walls merging cleanly into semicircular bottom
    def _build_U() -> GlyphDef:
        w = 480.0 + st * 0.95
        r_out = w * 0.5
        y_join = r_out
        cx = w * 0.5
        left_w = rect(0.0, y_join - 4.0, st, H)
        right_w = rect(w - st, y_join - 4.0, w, H)
        bot = arc_stroke(cx, y_join, r_out, r_out + OV, st, hb, 180.0, 360.0, cap_mode="radial")
        return normalize_glyph([left_w, right_w, bot], 70 * sb, 70 * sb)
    g["U"] = _build_U()

    # V — Sharp pointed bottom vertex with overshoot
    def _build_V() -> GlyphDef:
        w = 580.0 + st * 0.45
        cx = w * 0.5
        bot_y = -OV
        left_d = stroke_diag_hcut((dg * 0.54, H), (cx, bot_y), dg)
        right_d = stroke_diag_hcut((w - dg * 0.54, H), (cx, bot_y), dg)
        return normalize_glyph([left_d, right_d], 20 * sb, 20 * sb)
    g["V"] = _build_V()

    # W — Balanced 4-diagonal geometric W with sharp apexes
    def _build_W() -> GlyphDef:
        w = 810.0 + st * 0.70
        x0 = dg * 0.52
        x4 = w - dg * 0.52
        x2 = w * 0.5
        x1 = x0 + (x2 - x0) * 0.52
        x3 = x4 - (x4 - x2) * 0.52
        mid_top_y = H + OV * 0.55
        bot_y = -OV
        d1 = stroke_diag_hcut((x0, H), (x1, bot_y), dg * 0.92)
        d2 = stroke_diag_hcut((x1, bot_y), (x2, mid_top_y), dg * 0.90)
        d3 = stroke_diag_hcut((x2, mid_top_y), (x3, bot_y), dg * 0.90)
        d4 = stroke_diag_hcut((x3, bot_y), (x4, H), dg * 0.92)
        return normalize_glyph([d1, d2, d3, d4], 18 * sb, 18 * sb)
    g["W"] = _build_W()

    # X — Crisp symmetric crossing diagonals
    def _build_X() -> GlyphDef:
        w = 528.0 + st * 0.55
        d1 = stroke_diag_hcut((dg * 0.56, H), (w - dg * 0.56, 0.0), dg)
        d2 = stroke_diag_hcut((w - dg * 0.56, H), (dg * 0.56, 0.0), dg)
        return normalize_glyph([d1, d2], 24 * sb, 24 * sb)
    g["X"] = _build_X()

    # Y — Crisp upper V meeting centered vertical stem
    def _build_Y() -> GlyphDef:
        w = 528.0 + st * 0.45
        cx = w * 0.5
        meet_y = H * 0.435
        d1 = stroke_diag_hcut((dg * 0.54, H), (cx, meet_y - 12.0), dg)
        d2 = stroke_diag_hcut((w - dg * 0.54, H), (cx, meet_y - 12.0), dg)
        stem_c = rect(cx - st * 0.5, 0.0, cx + st * 0.5, meet_y + 10.0)
        return normalize_glyph([d1, d2, stem_c], 20 * sb, 20 * sb)
    g["Y"] = _build_Y()

    # Z — Crisp top/bottom bars + clean diagonal
    def _build_Z() -> GlyphDef:
        w = 486.0 + st * 0.40
        top_b = rect(0.0, H - hb, w, H)
        bot_b = rect(0.0, 0.0, w, hb)
        diag = stroke_diag_hcut((w - dg * 0.62, H - hb * 0.15), (dg * 0.62, hb * 0.15), dg * 0.96)
        return normalize_glyph([top_b, bot_b, diag], 42 * sb, 42 * sb)
    g["Z"] = _build_Z()

    return g
