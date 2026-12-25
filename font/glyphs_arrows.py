"""Geometric arrows covering all 112 codepoints in U+2190..U+21FF."""

from __future__ import annotations

import math
from typing import Dict, List, Tuple

from .geometry import (
    GlyphContours,
    Point,
    arc_stroke,
    normalize_glyph,
    poly,
    rect,
    rotate_contours,
    shift_contours,
    stroke_line,
)
from .metrics import CAP_HEIGHT, WeightSpec

GlyphDef = Tuple[GlyphContours, int]


def build_arrows(spec: WeightSpec) -> Dict[int, GlyphDef]:
    """Generate crisp, geometrically aligned arrow glyphs for U+2190..U+21FF."""
    cy = float(CAP_HEIGHT) * 0.48
    cx = 300.0
    sw = max(36.0, spec.hbar * 0.78)
    head = 175.0
    hl = 235.0
    sb = spec.sb_scale

    def _chevron(tip: Point, ang_deg: float, size: float = head, w: float = sw, half_harpoon: int = 0) -> GlyphContours:
        """Open chevron arrowhead pointing along ang_deg.
        half_harpoon: 0 = full, +1 = left/top wing only, -1 = right/bottom wing only.
        """
        a = math.radians(ang_deg)
        back_x, back_y = -math.cos(a), -math.sin(a)
        perp_x, perp_y = -math.sin(a), math.cos(a)
        p_top = (tip[0] + back_x * size + perp_x * size * 0.80, tip[1] + back_y * size + perp_y * size * 0.80)
        p_bot = (tip[0] + back_x * size - perp_x * size * 0.80, tip[1] + back_y * size - perp_y * size * 0.80)
        cs: GlyphContours = []
        if half_harpoon >= 0:
            cs.append(stroke_line(p_top, tip, w))
        if half_harpoon <= 0:
            cs.append(stroke_line(p_bot, tip, w))
        return cs

    def _filled_head(tip: Point, ang_deg: float, size: float = head) -> GlyphContours:
        a = math.radians(ang_deg)
        bx, by = -math.cos(a), -math.sin(a)
        px, py = -math.sin(a), math.cos(a)
        p1 = (tip[0] + bx * size + px * size * 0.62, tip[1] + by * size + py * size * 0.62)
        p2 = (tip[0] + bx * size - px * size * 0.62, tip[1] + by * size - py * size * 0.62)
        return [poly([tip, p1, p2])]

    def _base_arrow(
        deg: float = 0.0,
        both: bool = False,
        double_shaft: bool = False,
        bar_tail: bool = False,
        bar_head: bool = False,
        filled: bool = False,
        dashed: bool = False,
        hook: bool = False,
        harpoon: int = 0,
        two_head: bool = False,
        open_head: bool = False,
        half_len: float = hl,
    ) -> GlyphDef:
        p0 = (cx - half_len, cy)
        p1 = (cx + half_len, cy)
        cs: GlyphContours = []
        shaft_end_r = p1[0] - (head * 0.35 if filled else 0.0)
        shaft_end_l = p0[0] + (head * 0.35 if (both and filled) else 0.0)

        if double_shaft:
            off = sw * 1.15
            s_r = p1[0] - head * 0.32
            s_l = p0[0] + (head * 0.32 if both else 0.0)
            cs.append(stroke_line((s_l, cy + off), (s_r, cy + off), sw * 0.72))
            cs.append(stroke_line((s_l, cy - off), (s_r, cy - off), sw * 0.72))
        elif dashed:
            segs = 3
            span = shaft_end_r - shaft_end_l
            for i in range(segs):
                a = shaft_end_l + span * (i / segs)
                b = a + span * 0.21
                cs.append(stroke_line((a, cy), (b, cy), sw))
        else:
            cs.append(stroke_line((shaft_end_l, cy), (shaft_end_r, cy), sw))

        if filled:
            cs.extend(_filled_head(p1, 0.0, head))
            if both:
                cs.extend(_filled_head(p0, 180.0, head))
        elif open_head:
            cs.extend([poly([p1, (p1[0] - head, cy + head * 0.65), (p1[0] - head, cy - head * 0.65)])])
        else:
            cs.extend(_chevron(p1, 0.0, head, sw, half_harpoon=harpoon))
            if two_head:
                cs.extend(_chevron((p1[0] - 115.0, cy), 0.0, head * 0.85, sw * 0.92, half_harpoon=harpoon))
            if both:
                cs.extend(_chevron(p0, 180.0, head, sw, half_harpoon=harpoon))

        if bar_tail:
            cs.append(stroke_line((p0[0], cy - 135.0), (p0[0], cy + 135.0), sw))
        if bar_head:
            cs.append(stroke_line((p1[0] + 18.0, cy - 135.0), (p1[0] + 18.0, cy + 135.0), sw))
        if hook:
            cs.append(arc_stroke(p0[0], cy + 68.0, 68.0, 68.0, sw, sw, 90.0, 270.0, cap_mode="radial"))

        if abs(deg) > 1e-3:
            cs = rotate_contours(cs, deg, cx, cy)
        return normalize_glyph(cs, 48 * sb, 48 * sb)

    def _pair_arrows(d1: float, d2: float, dy: float = 108.0) -> GlyphDef:
        c1, _ = _base_arrow(d1, half_len=hl * 0.92)
        c2, _ = _base_arrow(d2, half_len=hl * 0.92)
        # Re-center both before offsetting vertically
        cs = shift_contours(c1, 0.0, dy) + shift_contours(c2, 0.0, -dy)
        return normalize_glyph(cs, 48 * sb, 48 * sb)

    def _circular_arrow(deg_start: float, deg_end: float, tip_deg: float) -> GlyphDef:
        r = 190.0
        arc = arc_stroke(cx, cy, r, r, sw, sw, deg_start, deg_end, cap_mode="radial")
        rad = math.radians(deg_end)
        tip = (cx + (r - sw * 0.5) * math.cos(rad), cy + (r - sw * 0.5) * math.sin(rad))
        return normalize_glyph([arc] + _chevron(tip, tip_deg, head * 0.85, sw), 52 * sb, 52 * sb)

    out: Dict[int, GlyphDef] = {}

    # Core 8 directions (U+2190..U+2199)
    out[0x2190] = _base_arrow(180.0)
    out[0x2191] = _base_arrow(90.0)
    out[0x2192] = _base_arrow(0.0)
    out[0x2193] = _base_arrow(270.0)
    out[0x2194] = _base_arrow(0.0, both=True)
    out[0x2195] = _base_arrow(90.0, both=True)
    out[0x2196] = _base_arrow(135.0, half_len=hl * 0.95)
    out[0x2197] = _base_arrow(45.0, half_len=hl * 0.95)
    out[0x2198] = _base_arrow(-45.0, half_len=hl * 0.95)
    out[0x2199] = _base_arrow(-135.0, half_len=hl * 0.95)

    # Struck & wave arrows (U+219A..U+219D)
    for cp, deg in ((0x219A, 180.0), (0x219B, 0.0)):
        cs, _ = _base_arrow(deg)
        cs.append(stroke_line((260.0, cy - 135.0), (340.0, cy + 135.0), sw * 0.82))
        out[cp] = normalize_glyph(cs, 48 * sb, 48 * sb)
    for cp, deg in ((0x219C, 180.0), (0x219D, 0.0)):
        pts = [(cx - hl + i * (hl * 2.0 / 6.0), cy + (38.0 if i % 2 else -38.0)) for i in range(7)]
        cs = [stroke_line(pts[i], pts[i + 1], sw) for i in range(6)]
        cs.extend(_chevron((cx + hl, cy), 0.0, head * 0.90, sw))
        if deg == 180.0:
            cs = rotate_contours(cs, 180.0, cx, cy)
        out[cp] = normalize_glyph(cs, 48 * sb, 48 * sb)

    # Two-headed arrows (U+219E..U+21A1)
    out[0x219E] = _base_arrow(180.0, two_head=True)
    out[0x219F] = _base_arrow(90.0, two_head=True)
    out[0x21A0] = _base_arrow(0.0, two_head=True)
    out[0x21A1] = _base_arrow(270.0, two_head=True)

    # Tailed / bar / hook / loop / corner arrows (U+21A2..U+21B9)
    out[0x21A2] = _base_arrow(180.0, bar_tail=True)
    out[0x21A3] = _base_arrow(0.0, bar_tail=True)
    out[0x21A4] = _base_arrow(180.0, bar_tail=True)
    out[0x21A5] = _base_arrow(90.0, bar_tail=True)
    out[0x21A6] = _base_arrow(0.0, bar_tail=True)
    out[0x21A7] = _base_arrow(270.0, bar_tail=True)
    out[0x21A8] = normalize_glyph(_base_arrow(90.0, both=True)[0] + [stroke_line((cx - 135.0, cy - hl - 25.0), (cx + 135.0, cy - hl - 25.0), sw)], 48 * sb, 48 * sb)
    out[0x21A9] = _base_arrow(180.0, hook=True)
    out[0x21AA] = _base_arrow(0.0, hook=True)
    out[0x21AB] = _base_arrow(180.0, hook=True)
    out[0x21AC] = _base_arrow(0.0, hook=True)
    out[0x21AD] = _base_arrow(0.0, both=True, dashed=True)
    out[0x21AE] = normalize_glyph(_base_arrow(0.0, both=True)[0] + [stroke_line((260.0, cy - 135.0), (340.0, cy + 135.0), sw * 0.82)], 48 * sb, 48 * sb)
    out[0x21AF] = _base_arrow(270.0, dashed=True)

    # Corner bent arrows (U+21B0..U+21B5)
    def _bent(deg: float, tip_deg: float) -> GlyphDef:
        cs = [
            stroke_line((cx - 110.0, cy - 180.0), (cx - 110.0, cy + 110.0), sw),
            stroke_line((cx - 110.0, cy + 110.0), (cx + 150.0, cy + 110.0), sw),
        ] + _chevron((cx + 150.0, cy + 110.0), tip_deg, head * 0.85, sw)
        if abs(deg) > 1e-3:
            cs = rotate_contours(cs, deg, cx, cy)
        return normalize_glyph(cs, 48 * sb, 48 * sb)
    out[0x21B0] = _bent(90.0, 0.0)
    out[0x21B1] = _bent(0.0, 0.0)
    out[0x21B2] = _bent(180.0, 0.0)
    out[0x21B3] = _bent(270.0, 0.0)
    out[0x21B4] = _bent(0.0, 0.0)
    out[0x21B5] = _bent(180.0, 0.0)  # ↵

    # Semicircular / circular arrows (U+21B6..U+21BB)
    out[0x21B6] = _circular_arrow(15.0, 165.0, 240.0)
    out[0x21B7] = _circular_arrow(165.0, 15.0, -60.0)
    out[0x21B8] = _base_arrow(135.0, bar_head=True)
    out[0x21B9] = _pair_arrows(180.0, 0.0)
    out[0x21BA] = _circular_arrow(40.0, 325.0, 55.0)
    out[0x21BB] = _circular_arrow(140.0, -145.0, 125.0)

    # Harpoons (U+21BC..U+21C3)
    out[0x21BC] = _base_arrow(180.0, harpoon=-1)
    out[0x21BD] = _base_arrow(180.0, harpoon=1)
    out[0x21BE] = _base_arrow(90.0, harpoon=-1)
    out[0x21BF] = _base_arrow(90.0, harpoon=1)
    out[0x21C0] = _base_arrow(0.0, harpoon=1)
    out[0x21C1] = _base_arrow(0.0, harpoon=-1)
    out[0x21C2] = _base_arrow(270.0, harpoon=1)
    out[0x21C3] = _base_arrow(270.0, harpoon=-1)

    # Paired arrows (U+21C4..U+21CA)
    out[0x21C4] = _pair_arrows(0.0, 180.0)
    out[0x21C5] = normalize_glyph(
        shift_contours(_base_arrow(90.0, half_len=hl * 0.88)[0], -108.0, 0.0)
        + shift_contours(_base_arrow(270.0, half_len=hl * 0.88)[0], 108.0, 0.0),
        48 * sb, 48 * sb,
    )
    out[0x21C6] = _pair_arrows(180.0, 0.0)
    out[0x21C7] = _pair_arrows(180.0, 180.0)
    out[0x21C8] = normalize_glyph(
        shift_contours(_base_arrow(90.0, half_len=hl * 0.88)[0], -108.0, 0.0)
        + shift_contours(_base_arrow(90.0, half_len=hl * 0.88)[0], 108.0, 0.0),
        48 * sb, 48 * sb,
    )
    out[0x21C9] = _pair_arrows(0.0, 0.0)
    out[0x21CA] = normalize_glyph(
        shift_contours(_base_arrow(270.0, half_len=hl * 0.88)[0], -108.0, 0.0)
        + shift_contours(_base_arrow(270.0, half_len=hl * 0.88)[0], 108.0, 0.0),
        48 * sb, 48 * sb,
    )

    # Equilibrium harpoons (U+21CB..U+21CC)
    out[0x21CB] = normalize_glyph(
        shift_contours(_base_arrow(180.0, harpoon=-1, half_len=hl * 0.9)[0], 0.0, 72.0)
        + shift_contours(_base_arrow(0.0, harpoon=-1, half_len=hl * 0.9)[0], 0.0, -72.0),
        48 * sb, 48 * sb,
    )
    out[0x21CC] = normalize_glyph(
        shift_contours(_base_arrow(0.0, harpoon=1, half_len=hl * 0.9)[0], 0.0, 72.0)
        + shift_contours(_base_arrow(180.0, harpoon=1, half_len=hl * 0.9)[0], 0.0, -72.0),
        48 * sb, 48 * sb,
    )

    # Struck double arrows (U+21CD..U+21CF)
    for cp, deg, both in ((0x21CD, 180.0, False), (0x21CE, 0.0, True), (0x21CF, 0.0, False)):
        cs, _ = _base_arrow(deg, both=both, double_shaft=True)
        cs.append(stroke_line((260.0, cy - 135.0), (340.0, cy + 135.0), sw * 0.82))
        out[cp] = normalize_glyph(cs, 48 * sb, 48 * sb)

    # Double arrows (U+21D0..U+21D9)
    out[0x21D0] = _base_arrow(180.0, double_shaft=True)
    out[0x21D1] = _base_arrow(90.0, double_shaft=True)
    out[0x21D2] = _base_arrow(0.0, double_shaft=True)
    out[0x21D3] = _base_arrow(270.0, double_shaft=True)
    out[0x21D4] = _base_arrow(0.0, both=True, double_shaft=True)
    out[0x21D5] = _base_arrow(90.0, both=True, double_shaft=True)
    out[0x21D6] = _base_arrow(135.0, double_shaft=True, half_len=hl * 0.95)
    out[0x21D7] = _base_arrow(45.0, double_shaft=True, half_len=hl * 0.95)
    out[0x21D8] = _base_arrow(-45.0, double_shaft=True, half_len=hl * 0.95)
    out[0x21D9] = _base_arrow(-135.0, double_shaft=True, half_len=hl * 0.95)

    # Triple / quadruple / squiggle / dashed / bar / white arrows (U+21DA..U+21FF)
    for cp in range(0x21DA, 0x2200):
        idx = cp - 0x21DA
        deg = [180.0, 0.0, 180.0, 0.0, 180.0, 0.0, 180.0, 90.0, 0.0, 270.0][idx % 10]
        if cp in (0x21E4, 0x21E5):
            out[cp] = _base_arrow(180.0 if cp == 0x21E4 else 0.0, bar_head=True)
        elif cp in (0x21E6, 0x21E7, 0x21E8, 0x21E9, 0x21EA, 0x21EB, 0x21EC, 0x21ED, 0x21EE, 0x21EF, 0x21F0):
            dmap = {0x21E6: 180.0, 0x21E7: 90.0, 0x21E8: 0.0, 0x21E9: 270.0}
            out[cp] = _base_arrow(dmap.get(cp, 90.0), open_head=True, bar_tail=(cp >= 0x21EA))
        elif cp in (0x21F1, 0x21F2):
            out[cp] = _base_arrow(135.0 if cp == 0x21F1 else -45.0, bar_head=True)
        elif cp == 0x21F3:
            out[cp] = _base_arrow(90.0, both=True, double_shaft=True)
        elif cp in (0x21F4, 0x21F5, 0x21F6):
            out[cp] = _base_arrow(0.0 if cp != 0x21F5 else 270.0, both=(cp == 0x21F5), double_shaft=(cp == 0x21F6))
        elif cp in (0x21F7, 0x21F8, 0x21F9, 0x21FA, 0x21FB, 0x21FC):
            out[cp] = _base_arrow(180.0 if cp in (0x21F7, 0x21FA) else 0.0, both=(cp in (0x21F9, 0x21FC)), bar_tail=True)
        elif cp in (0x21FD, 0x21FE, 0x21FF):
            out[cp] = _base_arrow(180.0 if cp == 0x21FD else 0.0, both=(cp == 0x21FF), open_head=True)
        elif cp in (0x21E0, 0x21E1, 0x21E2, 0x21E3):
            out[cp] = _base_arrow([180.0, 90.0, 0.0, 270.0][cp - 0x21E0], dashed=True)
        else:
            out[cp] = _base_arrow(deg, double_shaft=(cp in (0x21DA, 0x21DB)))

    return out
