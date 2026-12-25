"""Pure-Python vector contour builders and TrueType winding/conversion helpers."""

from __future__ import annotations

import math
from typing import Iterable, List, Optional, Sequence, Tuple

from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.ttGlyphPen import TTGlyphPen

Point = Tuple[float, float]
# A contour is a closed list of drawing commands:
#   ("moveTo", (p,))
#   ("lineTo", (p,))
#   ("curveTo", (c1, c2, p))
#   ("closePath", ())
Cmd = Tuple[str, Tuple[Point, ...]]
Contour = List[Cmd]
GlyphContours = List[Contour]

KAPPA = 4.0 * (math.sqrt(2.0) - 1.0) / 3.0


# ---------------------------------------------------------------------------
# Basic vector math & intersections
# ---------------------------------------------------------------------------

def line_intersect(p1: Point, p2: Point, p3: Point, p4: Point) -> Point:
    """Intersect infinite lines (p1, p2) and (p3, p4)."""
    x1, y1 = p1
    x2, y2 = p2
    x3, y3 = p3
    x4, y4 = p4
    denom = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4)
    if abs(denom) < 1e-9:
        return ((x2 + x3) * 0.5, (y2 + y3) * 0.5)
    t = ((x1 - x3) * (y3 - y4) - (y1 - y3) * (x3 - x4)) / denom
    return (x1 + t * (x2 - x1), y1 + t * (y2 - y1))


def horizontal_stroke_width(p0: Point, p1: Point, perp_w: float) -> float:
    """Horizontal slice width of a stroke along p0->p1 with perpendicular width perp_w."""
    dx = p1[0] - p0[0]
    dy = p1[1] - p0[1]
    length = math.hypot(dx, dy)
    if abs(dy) < 1e-6 or length < 1e-6:
        return perp_w
    return perp_w * length / abs(dy)


def _cubic_point(p0: Point, c1: Point, c2: Point, p3: Point, t: float) -> Point:
    mt = 1.0 - t
    x = mt**3 * p0[0] + 3 * mt**2 * t * c1[0] + 3 * mt * t**2 * c2[0] + t**3 * p3[0]
    y = mt**3 * p0[1] + 3 * mt**2 * t * c1[1] + 3 * mt * t**2 * c2[1] + t**3 * p3[1]
    return (x, y)


def _sample_contour(contour: Contour, steps: int = 12) -> List[Point]:
    pts: List[Point] = []
    cur: Point = (0.0, 0.0)
    for op, args in contour:
        if op == "moveTo":
            cur = args[0]
            pts.append(cur)
        elif op == "lineTo":
            cur = args[0]
            pts.append(cur)
        elif op == "curveTo":
            c1, c2, p3 = args
            for i in range(1, steps + 1):
                pts.append(_cubic_point(cur, c1, c2, p3, i / steps))
            cur = p3
    return pts


def signed_area(contour: Contour) -> float:
    """Positive = CCW, Negative = CW in standard Y-up font coordinates."""
    pts = _sample_contour(contour)
    if len(pts) < 3:
        return 0.0
    area = 0.0
    n = len(pts)
    for i in range(n):
        x1, y1 = pts[i]
        x2, y2 = pts[(i + 1) % n]
        area += x1 * y2 - x2 * y1
    return 0.5 * area


def reverse_contour(contour: Contour) -> Contour:
    """Reverse a closed cubic contour."""
    if not contour:
        return contour
    segs: List[Tuple[str, Tuple[Point, ...], Point]] = []
    start = contour[0][1][0]
    cur = start
    for op, args in contour[1:]:
        if op == "lineTo":
            segs.append(("lineTo", (args[0],), cur))
            cur = args[0]
        elif op == "curveTo":
            segs.append(("curveTo", args, cur))
            cur = args[2]
    # Implicit closing line if not back at start
    if math.hypot(cur[0] - start[0], cur[1] - start[1]) > 1e-4:
        segs.append(("lineTo", (start,), cur))
        cur = start

    out: Contour = [("moveTo", (cur,))]
    for op, args, prev in reversed(segs):
        if op == "lineTo":
            out.append(("lineTo", (prev,)))
        elif op == "curveTo":
            c1, c2, _ = args
            out.append(("curveTo", (c2, c1, prev)))
    out.append(("closePath", ()))
    return out


def ensure_winding(contour: Contour, hole: bool = False) -> Contour:
    """Enforce TrueType winding: outer = CW (area < 0), hole = CCW (area > 0)."""
    a = signed_area(contour)
    if (not hole and a > 0) or (hole and a < 0):
        return reverse_contour(contour)
    return contour


# ---------------------------------------------------------------------------
# Contour transformations & bounding box
# ---------------------------------------------------------------------------

def transform_contour(contour: Contour, fn) -> Contour:
    out: Contour = []
    for op, args in contour:
        if op == "closePath":
            out.append(("closePath", ()))
        else:
            out.append((op, tuple(fn(p) for p in args)))
    return out


def shift_contours(contours: GlyphContours, dx: float, dy: float) -> GlyphContours:
    return [transform_contour(c, lambda p: (p[0] + dx, p[1] + dy)) for c in contours]


def scale_contours(
    contours: GlyphContours,
    sx: float,
    sy: float,
    cx: float = 0.0,
    cy: float = 0.0,
) -> GlyphContours:
    flip = (sx * sy) < 0
    res: GlyphContours = []
    for c in contours:
        tc = transform_contour(c, lambda p: (cx + (p[0] - cx) * sx, cy + (p[1] - cy) * sy))
        res.append(reverse_contour(tc) if flip else tc)
    return res


def rotate_contours(contours: GlyphContours, deg: float, cx: float = 0.0, cy: float = 0.0) -> GlyphContours:
    rad = math.radians(deg)
    co, si = math.cos(rad), math.sin(rad)

    def _rot(p: Point) -> Point:
        dx, dy = p[0] - cx, p[1] - cy
        return (cx + dx * co - dy * si, cy + dx * si + dy * co)

    return [transform_contour(c, _rot) for c in contours]


def glyph_bbox(contours: GlyphContours) -> Optional[Tuple[float, float, float, float]]:
    if not contours:
        return None
    xs: List[float] = []
    ys: List[float] = []
    for c in contours:
        for x, y in _sample_contour(c, steps=16):
            xs.append(x)
            ys.append(y)
    if not xs:
        return None
    return (min(xs), min(ys), max(xs), max(ys))


def normalize_glyph(contours: GlyphContours, lsb: float, rsb: float) -> Tuple[GlyphContours, int]:
    """Shift glyph so its left extreme sits at lsb and return (contours, advance_width)."""
    bb = glyph_bbox(contours)
    if bb is None:
        return [], int(round(lsb + rsb))
    x0, _, x1, _ = bb
    dx = lsb - x0
    shifted = shift_contours(contours, dx, 0.0)
    adv = int(round((x1 - x0) + lsb + rsb))
    return shifted, max(1, adv)


# ---------------------------------------------------------------------------
# Shape builders (all auto-wound for TrueType)
# ---------------------------------------------------------------------------

def poly(pts: Sequence[Point], hole: bool = False) -> Contour:
    clean: List[Point] = []
    for p in pts:
        if not clean or math.hypot(p[0] - clean[-1][0], p[1] - clean[-1][1]) > 1e-4:
            clean.append((float(p[0]), float(p[1])))
    if len(clean) > 1 and math.hypot(clean[0][0] - clean[-1][0], clean[0][1] - clean[-1][1]) <= 1e-4:
        clean.pop()
    c: Contour = [("moveTo", (clean[0],))]
    for p in clean[1:]:
        c.append(("lineTo", (p,)))
    c.append(("closePath", ()))
    return ensure_winding(c, hole=hole)


def rect(x0: float, y0: float, x1: float, y1: float, hole: bool = False) -> Contour:
    if x1 < x0:
        x0, x1 = x1, x0
    if y1 < y0:
        y0, y1 = y1, y0
    return poly([(x0, y0), (x0, y1), (x1, y1), (x1, y0)], hole=hole)


def rounded_rect(
    x0: float, y0: float, x1: float, y1: float, r: float, hole: bool = False
) -> Contour:
    r = max(0.0, min(r, (x1 - x0) * 0.5, (y1 - y0) * 0.5))
    if r < 1e-3:
        return rect(x0, y0, x1, y1, hole=hole)
    k = r * KAPPA
    c: Contour = [
        ("moveTo", ((x0 + r, y0),)),
        ("lineTo", ((x1 - r, y0),)),
        ("curveTo", ((x1 - r + k, y0), (x1, y0 + r - k), (x1, y0 + r))),
        ("lineTo", ((x1, y1 - r),)),
        ("curveTo", ((x1, y1 - r + k), (x1 - r + k, y1), (x1 - r, y1))),
        ("lineTo", ((x0 + r, y1),)),
        ("curveTo", ((x0 + r - k, y1), (x0, y1 - r + k), (x0, y1 - r))),
        ("lineTo", ((x0, y0 + r),)),
        ("curveTo", ((x0, y0 + r - k), (x0 + r - k, y0), (x0 + r, y0))),
        ("closePath", ()),
    ]
    return ensure_winding(c, hole=hole)


def stroke_line(p0: Point, p1: Point, width: float, extend: float = 0.0) -> Contour:
    """Straight stroke with perpendicular width."""
    dx = p1[0] - p0[0]
    dy = p1[1] - p0[1]
    length = math.hypot(dx, dy)
    if length < 1e-6:
        hw = width * 0.5
        return rect(p0[0] - hw, p0[1] - hw, p0[0] + hw, p0[1] + hw)
    ux, uy = dx / length, dy / length
    nx, ny = -uy * width * 0.5, ux * width * 0.5
    s0 = (p0[0] - ux * extend, p0[1] - uy * extend)
    s1 = (p1[0] + ux * extend, p1[1] + uy * extend)
    return poly([
        (s0[0] + nx, s0[1] + ny),
        (s1[0] + nx, s1[1] + ny),
        (s1[0] - nx, s1[1] - ny),
        (s0[0] - nx, s0[1] - ny),
    ])


def stroke_diag_hcut(p0: Point, p1: Point, perp_w: float) -> Contour:
    """Diagonal stroke along centerline p0->p1 with horizontal flat cuts at y0 and y1."""
    hw = horizontal_stroke_width(p0, p1, perp_w) * 0.5
    return poly([
        (p0[0] - hw, p0[1]),
        (p0[0] + hw, p0[1]),
        (p1[0] + hw, p1[1]),
        (p1[0] - hw, p1[1]),
    ])


def ellipse(cx: float, cy: float, rx: float, ry: float, hole: bool = False) -> Contour:
    kx, ky = rx * KAPPA, ry * KAPPA
    c: Contour = [
        ("moveTo", ((cx + rx, cy),)),
        ("curveTo", ((cx + rx, cy - ky), (cx + kx, cy - ry), (cx, cy - ry))),
        ("curveTo", ((cx - kx, cy - ry), (cx - rx, cy - ky), (cx - rx, cy))),
        ("curveTo", ((cx - rx, cy + ky), (cx - kx, cy + ry), (cx, cy + ry))),
        ("curveTo", ((cx + kx, cy + ry), (cx + rx, cy + ky), (cx + rx, cy))),
        ("closePath", ()),
    ]
    return ensure_winding(c, hole=hole)


def ring(
    cx: float, cy: float,
    rx_out: float, ry_out: float,
    stroke_x: float, stroke_y: float,
) -> GlyphContours:
    return [
        ellipse(cx, cy, rx_out, ry_out, hole=False),
        ellipse(cx, cy, max(4.0, rx_out - stroke_x), max(4.0, ry_out - stroke_y), hole=True),
    ]


def arc_cubics(
    cx: float, cy: float,
    rx: float, ry: float,
    start_deg: float, end_deg: float,
    include_move: bool = False,
) -> List[Cmd]:
    """Generate cubic Bézier segments along an ellipse from start_deg to end_deg (CCW if end > start)."""
    delta = end_deg - start_deg
    n_segs = max(1, int(math.ceil(abs(delta) / 60.0)))
    step = math.radians(delta / n_segs)
    a0 = math.radians(start_deg)

    def _pt(a: float) -> Point:
        return (cx + rx * math.cos(a), cy + ry * math.sin(a))

    cmds: List[Cmd] = []
    if include_move:
        cmds.append(("moveTo", (_pt(a0),)))
    alpha = (4.0 / 3.0) * math.tan(step * 0.25)
    for i in range(n_segs):
        t1 = a0 + i * step
        t2 = t1 + step
        p1 = _pt(t1)
        p2 = _pt(t2)
        c1 = (p1[0] - alpha * rx * math.sin(t1), p1[1] + alpha * ry * math.cos(t1))
        c2 = (p2[0] + alpha * rx * math.sin(t2), p2[1] - alpha * ry * math.cos(t2))
        cmds.append(("curveTo", (c1, c2, p2)))
    return cmds


def arc_stroke(
    cx: float, cy: float,
    rx_out: float, ry_out: float,
    stroke_x: float, stroke_y: float,
    start_deg: float, end_deg: float,
    cap_mode: str = "radial",
) -> Contour:
    """Thick open elliptical arc from start_deg to end_deg.

    cap_mode:
      "radial" — crisp radial cut aligned with ellipse normal/center (classic Futura C/G)
      "vertical" — vertical flat cut at end x
      "horizontal" — horizontal flat cut at end y
    """
    rx_in = max(4.0, rx_out - stroke_x)
    ry_in = max(4.0, ry_out - stroke_y)
    cmds = arc_cubics(cx, cy, rx_out, ry_out, start_deg, end_deg, include_move=True)
    # Connect to inner arc end
    a_end = math.radians(end_deg)
    a_start = math.radians(start_deg)

    def _inner_end(a_rad: float, pt_out: Point) -> Point:
        if cap_mode == "horizontal":
            y = pt_out[1]
            # Keep same sign of x as outer
            t = max(-1.0, min(1.0, (y - cy) / ry_in))
            sx = 1.0 if math.cos(a_rad) >= 0 else -1.0
            return (cx + sx * rx_in * math.sqrt(max(0.0, 1.0 - t * t)), y)
        if cap_mode == "vertical":
            x = pt_out[0]
            t = max(-1.0, min(1.0, (x - cx) / rx_in))
            sy = 1.0 if math.sin(a_rad) >= 0 else -1.0
            return (x, cy + sy * ry_in * math.sqrt(max(0.0, 1.0 - t * t)))
        return (cx + rx_in * math.cos(a_rad), cy + ry_in * math.sin(a_rad))

    p_out_end = cmds[-1][1][-1]
    p_out_start = cmds[0][1][0]
    if cap_mode == "radial":
        p_in_end = (cx + rx_in * math.cos(a_end), cy + ry_in * math.sin(a_end))
        cmds.append(("lineTo", (p_in_end,)))
        cmds.extend(arc_cubics(cx, cy, rx_in, ry_in, end_deg, start_deg, include_move=False))
    else:
        p_in_end = _inner_end(a_end, p_out_end)
        p_in_start = _inner_end(a_start, p_out_start)
        ang_end_in = math.degrees(math.atan2((p_in_end[1] - cy) / ry_in, (p_in_end[0] - cx) / rx_in))
        ang_start_in = math.degrees(math.atan2((p_in_start[1] - cy) / ry_in, (p_in_start[0] - cx) / rx_in))
        # Ensure we travel opposite direction of outer arc
        if end_deg > start_deg:
            while ang_end_in < ang_start_in:
                ang_end_in += 360.0
        else:
            while ang_end_in > ang_start_in:
                ang_end_in -= 360.0
        cmds.append(("lineTo", (p_in_end,)))
        cmds.extend(arc_cubics(cx, cy, rx_in, ry_in, ang_end_in, ang_start_in, include_move=False))
    cmds.append(("closePath", ()))
    return ensure_winding(cmds, hole=False)


def rounded_bowl_right(
    x_left: float, y0: float, y1: float,
    x_straight: float, rx: float,
    stem: float, hbar: float,
) -> GlyphContours:
    """D / B / P / R style flat-left D-bowl with clean inner counter."""
    cy = (y0 + y1) * 0.5
    ry = (y1 - y0) * 0.5
    kx, ky = rx * KAPPA, ry * KAPPA
    outer: Contour = [
        ("moveTo", ((x_left, y0),)),
        ("lineTo", ((x_left, y1),)),
        ("lineTo", ((x_straight, y1),)),
        ("curveTo", ((x_straight + kx, y1), (x_straight + rx, cy + ky), (x_straight + rx, cy))),
        ("curveTo", ((x_straight + rx, cy - ky), (x_straight + kx, y0), (x_straight, y0))),
        ("closePath", ()),
    ]
    ix0 = x_left + stem
    iy0 = y0 + hbar
    iy1 = y1 - hbar
    irx = max(8.0, rx - stem)
    iry = max(8.0, (iy1 - iy0) * 0.5)
    ikx, iky = irx * KAPPA, iry * KAPPA
    isx = max(ix0 + 10.0, x_straight)
    inner: Contour = [
        ("moveTo", ((ix0, iy0),)),
        ("lineTo", ((ix0, iy1),)),
        ("lineTo", ((isx, iy1),)),
        ("curveTo", ((isx + ikx, iy1), (isx + irx, cy + iky), (isx + irx, cy))),
        ("curveTo", ((isx + irx, cy - iky), (isx + ikx, iy0), (isx, iy0))),
        ("closePath", ()),
    ]
    return [ensure_winding(outer, hole=False), ensure_winding(inner, hole=True)]


# ---------------------------------------------------------------------------
# Convert cubic contours to TrueType glyph
# ---------------------------------------------------------------------------

def contours_to_tt_glyph(contours: GlyphContours, max_err: float = 0.8):
    tt_pen = TTGlyphPen(None)
    cu_pen = Cu2QuPen(tt_pen, max_err=max_err, reverse_direction=False)
    for contour in contours:
        if not contour:
            continue
        for op, args in contour:
            if op == "moveTo":
                cu_pen.moveTo(args[0])
            elif op == "lineTo":
                cu_pen.lineTo(args[0])
            elif op == "curveTo":
                cu_pen.curveTo(*args)
            elif op == "closePath":
                cu_pen.closePath()
    return tt_pen.glyph()
