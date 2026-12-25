//! Pure-Rust vector contour builders and TrueType cubic-to-quadratic conversion
//! with analytic extrema splitting, duplicate-point removal, and composite glyph support.

pub type Point = (f64, f64);

#[derive(Debug, Clone, Copy)]
pub enum Cmd {
    MoveTo(Point),
    LineTo(Point),
    CurveTo(Point, Point, Point),
    ClosePath,
}

pub type Contour = Vec<Cmd>;
pub type GlyphContours = Vec<Contour>;
pub type GlyphDef = (GlyphContours, i32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TtPoint {
    pub x: i16,
    pub y: i16,
    pub on_curve: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TtComponent {
    pub glyph_id: u16,
    pub dx: i16,
    pub dy: i16,
}

#[derive(Debug, Clone)]
pub struct TtGlyph {
    pub contours: Vec<Vec<TtPoint>>,
    pub components: Vec<TtComponent>,
    pub x_min: i16,
    pub y_min: i16,
    pub x_max: i16,
    pub y_max: i16,
    pub has_overlap: bool,
}

impl TtGlyph {
    pub fn empty() -> Self {
        Self {
            contours: Vec::new(),
            components: Vec::new(),
            x_min: 0,
            y_min: 0,
            x_max: 0,
            y_max: 0,
            has_overlap: false,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.contours.is_empty() && self.components.is_empty()
    }

    pub fn is_composite(&self) -> bool {
        !self.components.is_empty()
    }
}

pub fn kappa() -> f64 {
    4.0 * (2.0_f64.sqrt() - 1.0) / 3.0
}

#[inline]
pub fn py_round(x: f64) -> f64 {
    x.round_ties_even()
}

pub fn line_intersect(p1: Point, p2: Point, p3: Point, p4: Point) -> Point {
    let (x1, y1) = p1;
    let (x2, y2) = p2;
    let (x3, y3) = p3;
    let (x4, y4) = p4;
    let denom = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4);
    if denom.abs() < 1e-9 {
        return ((x2 + x3) * 0.5, (y2 + y3) * 0.5);
    }
    let t = ((x1 - x3) * (y3 - y4) - (y1 - y3) * (x3 - x4)) / denom;
    (x1 + t * (x2 - x1), y1 + t * (y2 - y1))
}

pub fn horizontal_stroke_width(p0: Point, p1: Point, perp_w: f64) -> f64 {
    let dx = p1.0 - p0.0;
    let dy = p1.1 - p0.1;
    let length = dx.hypot(dy);
    if dy.abs() < 1e-6 || length < 1e-6 {
        return perp_w;
    }
    perp_w * length / dy.abs()
}

fn cubic_point(p0: Point, c1: Point, c2: Point, p3: Point, t: f64) -> Point {
    let mt = 1.0 - t;
    let x = mt * mt * mt * p0.0
        + 3.0 * mt * mt * t * c1.0
        + 3.0 * mt * t * t * c2.0
        + t * t * t * p3.0;
    let y = mt * mt * mt * p0.1
        + 3.0 * mt * mt * t * c1.1
        + 3.0 * mt * t * t * c2.1
        + t * t * t * p3.1;
    (x, y)
}

fn sample_contour(contour: &[Cmd], steps: usize) -> Vec<Point> {
    let mut pts = Vec::new();
    let mut cur = (0.0, 0.0);
    for &cmd in contour {
        match cmd {
            Cmd::MoveTo(p) => {
                cur = p;
                pts.push(cur);
            }
            Cmd::LineTo(p) => {
                cur = p;
                pts.push(cur);
            }
            Cmd::CurveTo(c1, c2, p3) => {
                for i in 1..=steps {
                    pts.push(cubic_point(cur, c1, c2, p3, i as f64 / steps as f64));
                }
                cur = p3;
            }
            Cmd::ClosePath => {}
        }
    }
    pts
}

pub fn signed_area(contour: &[Cmd]) -> f64 {
    let pts = sample_contour(contour, 12);
    if pts.len() < 3 {
        return 0.0;
    }
    let mut area = 0.0;
    let n = pts.len();
    for i in 0..n {
        let (x1, y1) = pts[i];
        let (x2, y2) = pts[(i + 1) % n];
        area += x1 * y2 - x2 * y1;
    }
    0.5 * area
}

pub fn reverse_contour(contour: &[Cmd]) -> Contour {
    if contour.is_empty() {
        return Vec::new();
    }
    let start = match contour[0] {
        Cmd::MoveTo(p) => p,
        _ => return contour.to_vec(),
    };
    enum Seg {
        Line,
        Curve(Point, Point),
    }
    let mut segs = Vec::new();
    let mut cur = start;
    for &cmd in &contour[1..] {
        match cmd {
            Cmd::LineTo(p) => {
                segs.push((Seg::Line, cur));
                cur = p;
            }
            Cmd::CurveTo(c1, c2, p3) => {
                segs.push((Seg::Curve(c1, c2), cur));
                cur = p3;
            }
            _ => {}
        }
    }
    if (cur.0 - start.0).hypot(cur.1 - start.1) > 1e-4 {
        segs.push((Seg::Line, cur));
        cur = start;
    }
    let mut out = Vec::with_capacity(contour.len() + 1);
    out.push(Cmd::MoveTo(cur));
    for (seg, prev) in segs.into_iter().rev() {
        match seg {
            Seg::Line => out.push(Cmd::LineTo(prev)),
            Seg::Curve(c1, c2) => out.push(Cmd::CurveTo(c2, c1, prev)),
        }
    }
    out.push(Cmd::ClosePath);
    out
}

pub fn ensure_winding(contour: Contour, hole: bool) -> Contour {
    let a = signed_area(&contour);
    if (!hole && a > 0.0) || (hole && a < 0.0) {
        reverse_contour(&contour)
    } else {
        contour
    }
}

pub fn transform_contour<F: Fn(Point) -> Point>(contour: &[Cmd], f: &F) -> Contour {
    contour
        .iter()
        .map(|&cmd| match cmd {
            Cmd::MoveTo(p) => Cmd::MoveTo(f(p)),
            Cmd::LineTo(p) => Cmd::LineTo(f(p)),
            Cmd::CurveTo(c1, c2, p3) => Cmd::CurveTo(f(c1), f(c2), f(p3)),
            Cmd::ClosePath => Cmd::ClosePath,
        })
        .collect()
}

pub fn shift_contours(contours: &[Contour], dx: f64, dy: f64) -> GlyphContours {
    contours
        .iter()
        .map(|c| transform_contour(c, &|p| (p.0 + dx, p.1 + dy)))
        .collect()
}

pub fn scale_contours(contours: &[Contour], sx: f64, sy: f64, cx: f64, cy: f64) -> GlyphContours {
    let flip = (sx * sy) < 0.0;
    contours
        .iter()
        .map(|c| {
            let tc = transform_contour(c, &|p| (cx + (p.0 - cx) * sx, cy + (p.1 - cy) * sy));
            if flip { reverse_contour(&tc) } else { tc }
        })
        .collect()
}

pub fn rotate_contours(contours: &[Contour], deg: f64, cx: f64, cy: f64) -> GlyphContours {
    let rad = deg.to_radians();
    let (si, co) = rad.sin_cos();
    contours
        .iter()
        .map(|c| {
            transform_contour(c, &|p| {
                let dx = p.0 - cx;
                let dy = p.1 - cy;
                (cx + dx * co - dy * si, cy + dx * si + dy * co)
            })
        })
        .collect()
}

pub fn glyph_bbox(contours: &[Contour]) -> Option<(f64, f64, f64, f64)> {
    if contours.is_empty() {
        return None;
    }
    let mut x0 = f64::INFINITY;
    let mut y0 = f64::INFINITY;
    let mut x1 = f64::NEG_INFINITY;
    let mut y1 = f64::NEG_INFINITY;
    let mut any = false;
    for c in contours {
        for (x, y) in sample_contour(c, 16) {
            any = true;
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    if any { Some((x0, y0, x1, y1)) } else { None }
}

pub fn normalize_glyph(contours: GlyphContours, lsb: f64, rsb: f64) -> GlyphDef {
    let Some((x0, _, x1, _)) = glyph_bbox(&contours) else {
        return (Vec::new(), py_round(lsb + rsb) as i32);
    };
    let dx = lsb - x0;
    let shifted = shift_contours(&contours, dx, 0.0);
    let adv = (py_round((x1 - x0) + lsb + rsb) as i32).max(1);
    (shifted, adv)
}

pub fn poly(pts: &[Point], hole: bool) -> Contour {
    let mut clean: Vec<Point> = Vec::with_capacity(pts.len());
    for &p in pts {
        if clean
            .last()
            .map_or(true, |last| (p.0 - last.0).hypot(p.1 - last.1) > 1e-4)
        {
            clean.push(p);
        }
    }
    if clean.len() > 1 {
        let first = clean[0];
        let last = *clean.last().unwrap();
        if (first.0 - last.0).hypot(first.1 - last.1) <= 1e-4 {
            clean.pop();
        }
    }
    let mut c = Vec::with_capacity(clean.len() + 1);
    c.push(Cmd::MoveTo(clean[0]));
    for &p in &clean[1..] {
        c.push(Cmd::LineTo(p));
    }
    c.push(Cmd::ClosePath);
    ensure_winding(c, hole)
}

pub fn rect(mut x0: f64, mut y0: f64, mut x1: f64, mut y1: f64, hole: bool) -> Contour {
    if x1 < x0 {
        std::mem::swap(&mut x0, &mut x1);
    }
    if y1 < y0 {
        std::mem::swap(&mut y0, &mut y1);
    }
    poly(&[(x0, y0), (x0, y1), (x1, y1), (x1, y0)], hole)
}

pub fn stroke_line(p0: Point, p1: Point, width: f64, extend: f64) -> Contour {
    let dx = p1.0 - p0.0;
    let dy = p1.1 - p0.1;
    let length = dx.hypot(dy);
    if length < 1e-6 {
        let hw = width * 0.5;
        return rect(p0.0 - hw, p0.1 - hw, p0.0 + hw, p0.1 + hw, false);
    }
    let ux = dx / length;
    let uy = dy / length;
    let nx = -uy * width * 0.5;
    let ny = ux * width * 0.5;
    let s0 = (p0.0 - ux * extend, p0.1 - uy * extend);
    let s1 = (p1.0 + ux * extend, p1.1 + uy * extend);
    poly(
        &[
            (s0.0 + nx, s0.1 + ny),
            (s1.0 + nx, s1.1 + ny),
            (s1.0 - nx, s1.1 - ny),
            (s0.0 - nx, s0.1 - ny),
        ],
        false,
    )
}

pub fn stroke_diag_hcut(p0: Point, p1: Point, perp_w: f64) -> Contour {
    let hw = horizontal_stroke_width(p0, p1, perp_w) * 0.5;
    poly(
        &[
            (p0.0 - hw, p0.1),
            (p0.0 + hw, p0.1),
            (p1.0 + hw, p1.1),
            (p1.0 - hw, p1.1),
        ],
        false,
    )
}

pub fn ellipse(cx: f64, cy: f64, rx: f64, ry: f64, hole: bool) -> Contour {
    let k = kappa();
    let kx = rx * k;
    let ky = ry * k;
    let c = vec![
        Cmd::MoveTo((cx + rx, cy)),
        Cmd::CurveTo((cx + rx, cy - ky), (cx + kx, cy - ry), (cx, cy - ry)),
        Cmd::CurveTo((cx - kx, cy - ry), (cx - rx, cy - ky), (cx - rx, cy)),
        Cmd::CurveTo((cx - rx, cy + ky), (cx - kx, cy + ry), (cx, cy + ry)),
        Cmd::CurveTo((cx + kx, cy + ry), (cx + rx, cy + ky), (cx + rx, cy)),
        Cmd::ClosePath,
    ];
    ensure_winding(c, hole)
}

pub fn ring(cx: f64, cy: f64, rx_out: f64, ry_out: f64, stroke_x: f64, stroke_y: f64) -> GlyphContours {
    vec![
        ellipse(cx, cy, rx_out, ry_out, false),
        ellipse(cx, cy, (rx_out - stroke_x).max(4.0), (ry_out - stroke_y).max(4.0), true),
    ]
}

pub fn arc_cubics(
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    start_deg: f64,
    end_deg: f64,
    include_move: bool,
) -> Vec<Cmd> {
    let delta = end_deg - start_deg;
    let n_segs = ((delta.abs() / 60.0).ceil() as usize).max(1);
    let step = (delta / n_segs as f64).to_radians();
    let a0 = start_deg.to_radians();
    let pt = |a: f64| (cx + rx * a.cos(), cy + ry * a.sin());

    let mut cmds = Vec::with_capacity(n_segs + usize::from(include_move));
    if include_move {
        cmds.push(Cmd::MoveTo(pt(a0)));
    }
    let alpha = (4.0 / 3.0) * (step * 0.25).tan();
    for i in 0..n_segs {
        let t1 = a0 + i as f64 * step;
        let t2 = t1 + step;
        let p1 = pt(t1);
        let p2 = pt(t2);
        let c1 = (p1.0 - alpha * rx * t1.sin(), p1.1 + alpha * ry * t1.cos());
        let c2 = (p2.0 + alpha * rx * t2.sin(), p2.1 - alpha * ry * t2.cos());
        cmds.push(Cmd::CurveTo(c1, c2, p2));
    }
    cmds
}

pub fn arc_stroke(
    cx: f64,
    cy: f64,
    rx_out: f64,
    ry_out: f64,
    stroke_x: f64,
    stroke_y: f64,
    start_deg: f64,
    end_deg: f64,
) -> Contour {
    let rx_in = (rx_out - stroke_x).max(4.0);
    let ry_in = (ry_out - stroke_y).max(4.0);
    let mut cmds = arc_cubics(cx, cy, rx_out, ry_out, start_deg, end_deg, true);
    let a_end = end_deg.to_radians();
    let p_in_end = (cx + rx_in * a_end.cos(), cy + ry_in * a_end.sin());
    cmds.push(Cmd::LineTo(p_in_end));
    cmds.extend(arc_cubics(cx, cy, rx_in, ry_in, end_deg, start_deg, false));
    cmds.push(Cmd::ClosePath);
    ensure_winding(cmds, false)
}

/// Smooth variable-thickness Bézier ribbon from a cubic spline chain (true cubic curves, NOT polygonized).
/// Offsets each cubic segment orthogonally with thickness modulated by normal direction (`stem` on vertical
/// tangents, `hbar` on horizontal tangents) and preserves smooth tangent alignment at every node.
pub fn stroke_smooth_cubic_ribbon(
    start: Point,
    segs: &[(Point, Point, Point)],
    stem: f64,
    hbar: f64,
) -> Contour {
    #[inline]
    fn cubic_tan(p0: Point, c1: Point, c2: Point, p3: Point, t: f64) -> Point {
        let mt = 1.0 - t;
        let dx = 3.0 * mt * mt * (c1.0 - p0.0)
            + 6.0 * mt * t * (c2.0 - c1.0)
            + 3.0 * t * t * (p3.0 - c2.0);
        let dy = 3.0 * mt * mt * (c1.1 - p0.1)
            + 6.0 * mt * t * (c2.1 - c1.1)
            + 3.0 * t * t * (p3.1 - c2.1);
        let len = dx.hypot(dy);
        if len < 1e-9 { (1.0, 0.0) } else { (dx / len, dy / len) }
    }
    #[inline]
    fn offset_pt(p: Point, t: Point, side: f64, stem: f64, hbar: f64) -> Point {
        let nx = -t.1;
        let ny = t.0;
        let hw = 0.5 * (stem * nx).hypot(hbar * ny);
        (p.0 + side * nx * hw, p.1 + side * ny * hw)
    }

    let mut left_segs: Vec<(Point, Point, Point)> = Vec::with_capacity(segs.len());
    let mut right_segs: Vec<(Point, Point, Point)> = Vec::with_capacity(segs.len());

    let mut cur = start;
    let mut left_start = start;
    let mut right_start = start;

    for (idx, &(c1, c2, p3)) in segs.iter().enumerate() {
        let t0 = cubic_tan(cur, c1, c2, p3, 0.0);
        let t1 = cubic_tan(cur, c1, c2, p3, 1.0);
        let tm = cubic_tan(cur, c1, c2, p3, 0.5);
        let pm = cubic_point(cur, c1, c2, p3, 0.5);

        let build_side = |side: f64| -> (Point, Point, Point, Point) {
            let q0 = offset_pt(cur, t0, side, stem, hbar);
            let q3 = offset_pt(p3, t1, side, stem, hbar);
            let qm = offset_pt(pm, tm, side, stem, hbar);
            // Project handle lengths smoothly proportional to original cubic handles & chord ratio
            let chord_orig = (p3.0 - cur.0).hypot(p3.1 - cur.1).max(1.0);
            let chord_off = (q3.0 - q0.0).hypot(q3.1 - q0.1).max(1.0);
            let ratio = (chord_off / chord_orig).clamp(0.4, 1.8);
            let h1_len = ((c1.0 - cur.0).hypot(c1.1 - cur.1) * ratio).max(1.0);
            let h2_len = ((p3.0 - c2.0).hypot(p3.1 - c2.1) * ratio).max(1.0);
            let mut h1 = (q0.0 + t0.0 * h1_len, q0.1 + t0.1 * h1_len);
            let mut h2 = (q3.0 - t1.0 * h2_len, q3.1 - t1.1 * h2_len);

            // Refine handle scale along tangents so midpoint hits offset curve midpoint accurately (1 Newton-like step)
            let est_m = cubic_point(q0, h1, h2, q3, 0.5);
            let err_x = qm.0 - est_m.0;
            let err_y = qm.1 - est_m.1;
            let shift = (8.0 / 3.0) * 0.5;
            let dot1 = err_x * t0.0 + err_y * t0.1;
            let dot2 = -(err_x * t1.0 + err_y * t1.1);
            let l1 = (h1_len + dot1 * shift * 0.5).clamp(h1_len * 0.45, h1_len * 1.65);
            let l2 = (h2_len + dot2 * shift * 0.5).clamp(h2_len * 0.45, h2_len * 1.65);
            h1 = (q0.0 + t0.0 * l1, q0.1 + t0.1 * l1);
            h2 = (q3.0 - t1.0 * l2, q3.1 - t1.1 * l2);
            (q0, h1, h2, q3)
        };

        let (l0, lc1, lc2, l3) = build_side(1.0);
        let (r0, rc1, rc2, r3) = build_side(-1.0);
        if idx == 0 {
            left_start = l0;
            right_start = r0;
        }
        left_segs.push((lc1, lc2, l3));
        right_segs.push((rc1, rc2, r3));
        cur = p3;
    }

    let mut contour = Vec::with_capacity(segs.len() * 2 + 4);
    contour.push(Cmd::MoveTo(left_start));
    for (c1, c2, p3) in left_segs {
        contour.push(Cmd::CurveTo(c1, c2, p3));
    }
    // End cap line to right side end
    let r_end = right_segs.last().unwrap().2;
    contour.push(Cmd::LineTo(r_end));
    // Reverse right segments back to start
    for i in (0..right_segs.len()).rev() {
        let (c1, c2, _) = right_segs[i];
        let prev = if i == 0 { right_start } else { right_segs[i - 1].2 };
        contour.push(Cmd::CurveTo(c2, c1, prev));
    }
    contour.push(Cmd::ClosePath);
    ensure_winding(contour, false)
}

/// Smooth geometric tilde wave using true cubic Bézier curves.
pub fn tilde_wave(cx: f64, y_mid: f64, half_w: f64, amp: f64, thickness: f64) -> Contour {
    let p0 = (cx - half_w, y_mid - amp * 0.45);
    let c1 = (cx - half_w * 0.55, y_mid + amp * 1.15);
    let c2 = (cx + half_w * 0.55, y_mid - amp * 1.15);
    let p3 = (cx + half_w, y_mid + amp * 0.45);
    stroke_smooth_cubic_ribbon(p0, &[(c1, c2, p3)], thickness, thickness * 0.90)
}

pub fn rounded_bowl_right(
    x_left: f64,
    y0: f64,
    y1: f64,
    x_straight: f64,
    rx: f64,
    stem: f64,
    hbar: f64,
) -> GlyphContours {
    let k = kappa();
    let cy = (y0 + y1) * 0.5;
    let ry = (y1 - y0) * 0.5;
    let kx = rx * k;
    let ky = ry * k;
    let outer = vec![
        Cmd::MoveTo((x_left, y0)),
        Cmd::LineTo((x_left, y1)),
        Cmd::LineTo((x_straight, y1)),
        Cmd::CurveTo((x_straight + kx, y1), (x_straight + rx, cy + ky), (x_straight + rx, cy)),
        Cmd::CurveTo((x_straight + rx, cy - ky), (x_straight + kx, y0), (x_straight, y0)),
        Cmd::ClosePath,
    ];
    let ix0 = x_left + stem;
    let iy0 = y0 + hbar;
    let iy1 = y1 - hbar;
    let irx = (rx - stem).max(8.0);
    let iry = ((iy1 - iy0) * 0.5).max(8.0);
    let ikx = irx * k;
    let iky = iry * k;
    let isx = x_straight.max(ix0 + 10.0);
    let inner = vec![
        Cmd::MoveTo((ix0, iy0)),
        Cmd::LineTo((ix0, iy1)),
        Cmd::LineTo((isx, iy1)),
        Cmd::CurveTo((isx + ikx, iy1), (isx + irx, cy + iky), (isx + irx, cy)),
        Cmd::CurveTo((isx + irx, cy - iky), (isx + ikx, iy0), (isx, iy0)),
        Cmd::ClosePath,
    ];
    vec![ensure_winding(outer, false), ensure_winding(inner, true)]
}

// ---------------------------------------------------------------------------
// Cubic extrema splitting & TrueType Quadratic spline conversion
// ---------------------------------------------------------------------------

#[inline]
fn lerp(a: Point, b: Point, t: f64) -> Point {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

fn split_cubic(
    p0: Point,
    p1: Point,
    p2: Point,
    p3: Point,
    t: f64,
) -> ((Point, Point, Point, Point), (Point, Point, Point, Point)) {
    let p01 = lerp(p0, p1, t);
    let p12 = lerp(p1, p2, t);
    let p23 = lerp(p2, p3, t);
    let p012 = lerp(p01, p12, t);
    let p123 = lerp(p12, p23, t);
    let p0123 = lerp(p012, p123, t);
    ((p0, p01, p012, p0123), (p0123, p123, p23, p3))
}

fn axis_extrema_ts(p0: f64, p1: f64, p2: f64, p3: f64, out: &mut Vec<f64>) {
    // Derivative of cubic is 3*(a*t^2 + 2*b*t + c)
    let a = -p0 + 3.0 * p1 - 3.0 * p2 + p3;
    let b = p0 - 2.0 * p1 + p2;
    let c = p1 - p0;
    if a.abs() < 1e-9 {
        if b.abs() > 1e-9 {
            let t = -c / (2.0 * b);
            if t > 1e-4 && t < 1.0 - 1e-4 {
                out.push(t);
            }
        }
        return;
    }
    let disc = b * b - a * c;
    if disc < 0.0 {
        return;
    }
    let sd = disc.sqrt();
    for t in [(-b - sd) / a, (-b + sd) / a] {
        if t > 1e-4 && t < 1.0 - 1e-4 {
            out.push(t);
        }
    }
}

fn split_cubic_at_extrema(p0: Point, p1: Point, p2: Point, p3: Point) -> Vec<(Point, Point, Point, Point)> {
    let mut ts = Vec::with_capacity(4);
    axis_extrema_ts(p0.0, p1.0, p2.0, p3.0, &mut ts);
    axis_extrema_ts(p0.1, p1.1, p2.1, p3.1, &mut ts);
    ts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    ts.dedup_by(|a, b| (*a - *b).abs() < 1e-3);

    let mut out = Vec::with_capacity(ts.len() + 1);
    let mut cur = (p0, p1, p2, p3);
    let mut prev_t = 0.0;
    for t in ts {
        let local_t = (t - prev_t) / (1.0 - prev_t);
        if local_t > 1e-4 && local_t < 1.0 - 1e-4 {
            let (left, right) = split_cubic(cur.0, cur.1, cur.2, cur.3, local_t);
            out.push(left);
            cur = right;
            prev_t = t;
        }
    }
    out.push(cur);
    out
}

fn cubic_approx_quadratic(p0: Point, p1: Point, p2: Point, p3: Point) -> (Point, f64) {
    let c = (
        0.75 * (p1.0 + p2.0) - 0.25 * (p0.0 + p3.0),
        0.75 * (p1.1 + p2.1) - 0.25 * (p0.1 + p3.1),
    );
    let mut max_err = 0.0_f64;
    for s in 1..=7 {
        let t = s as f64 / 8.0;
        let mt = 1.0 - t;
        let bx = mt * mt * mt * p0.0 + 3.0 * mt * mt * t * p1.0 + 3.0 * mt * t * t * p2.0 + t * t * t * p3.0;
        let by = mt * mt * mt * p0.1 + 3.0 * mt * mt * t * p1.1 + 3.0 * mt * t * t * p2.1 + t * t * t * p3.1;
        let qx = mt * mt * p0.0 + 2.0 * mt * t * c.0 + t * t * p3.0;
        let qy = mt * mt * p0.1 + 2.0 * mt * t * c.1 + t * t * p3.1;
        max_err = max_err.max((bx - qx).hypot(by - qy));
    }
    (c, max_err)
}

fn cubic_to_quads_recursive(
    p0: Point,
    p1: Point,
    p2: Point,
    p3: Point,
    max_err: f64,
    depth: u8,
    out: &mut Vec<(Point, Point)>,
) {
    // Clamp degenerate near-straight control points tightly inside endpoints' bbox
    let (ctrl, err) = cubic_approx_quadratic(p0, p1, p2, p3);
    if err <= max_err || depth >= 8 {
        // Clamp tiny rounding overshoots past extrema-split endpoints
        let min_x = p0.0.min(p3.0);
        let max_x = p0.0.max(p3.0);
        let min_y = p0.1.min(p3.1);
        let max_y = p0.1.max(p3.1);
        let clamped = (ctrl.0.clamp(min_x, max_x), ctrl.1.clamp(min_y, max_y));
        out.push((clamped, p3));
    } else {
        let (left, right) = split_cubic(p0, p1, p2, p3, 0.5);
        cubic_to_quads_recursive(left.0, left.1, left.2, left.3, max_err, depth + 1, out);
        cubic_to_quads_recursive(right.0, right.1, right.2, right.3, max_err, depth + 1, out);
    }
}

fn contour_has_overlap(contours: &[Vec<TtPoint>]) -> bool {
    if contours.len() < 2 {
        return false;
    }
    let bbox = |pts: &[TtPoint]| -> (i16, i16, i16, i16) {
        let (mut x0, mut y0, mut x1, mut y1) = (i16::MAX, i16::MAX, i16::MIN, i16::MIN);
        for p in pts {
            x0 = x0.min(p.x);
            y0 = y0.min(p.y);
            x1 = x1.max(p.x);
            y1 = y1.max(p.y);
        }
        (x0, y0, x1, y1)
    };
    let seg_cross = |a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)| -> bool {
        let cr = |o: (f64, f64), p: (f64, f64), q: (f64, f64)| {
            (p.0 - o.0) * (q.1 - o.1) - (p.1 - o.1) * (q.0 - o.0)
        };
        let d1 = cr(a, b, c);
        let d2 = cr(a, b, d);
        let d3 = cr(c, d, a);
        let d4 = cr(c, d, b);
        ((d1 > 1e-6 && d2 < -1e-6) || (d1 < -1e-6 && d2 > 1e-6))
            && ((d3 > 1e-6 && d4 < -1e-6) || (d3 < -1e-6 && d4 > 1e-6))
    };
    let flatten = |pts: &[TtPoint]| -> Vec<(f64, f64)> {
        let n = pts.len();
        let mut exp = Vec::with_capacity(n * 2);
        for i in 0..n {
            let p = pts[i];
            let next = pts[(i + 1) % n];
            exp.push((p.x as f64, p.y as f64, p.on_curve));
            if !p.on_curve && !next.on_curve {
                exp.push(((p.x as f64 + next.x as f64) * 0.5, (p.y as f64 + next.y as f64) * 0.5, true));
            }
        }
        let s0 = exp.iter().position(|p| p.2).unwrap_or(0);
        let m = exp.len();
        let mut out = vec![(exp[s0].0, exp[s0].1)];
        let mut i = 1;
        while i <= m {
            let cur = exp[(s0 + i) % m];
            if cur.2 {
                out.push((cur.0, cur.1));
                i += 1;
            } else {
                let prev = *out.last().unwrap();
                let end = exp[(s0 + i + 1) % m];
                for s in 1..=4 {
                    let t = s as f64 / 4.0;
                    let mt = 1.0 - t;
                    out.push((
                        mt * mt * prev.0 + 2.0 * mt * t * cur.0 + t * t * end.0,
                        mt * mt * prev.1 + 2.0 * mt * t * cur.1 + t * t * end.1,
                    ));
                }
                i += 2;
            }
        }
        out
    };
    let bbs: Vec<_> = contours.iter().map(|c| bbox(c)).collect();
    let polys: Vec<_> = contours.iter().map(|c| flatten(c)).collect();
    for i in 0..contours.len() {
        for j in (i + 1)..contours.len() {
            let (ax0, ay0, ax1, ay1) = bbs[i];
            let (bx0, by0, bx1, by1) = bbs[j];
            if ax1 <= bx0 || bx1 <= ax0 || ay1 <= by0 || by1 <= ay0 {
                continue;
            }
            let pa = &polys[i];
            let pb = &polys[j];
            for u in 0..pa.len().saturating_sub(1) {
                for v in 0..pb.len().saturating_sub(1) {
                    if seg_cross(pa[u], pa[u + 1], pb[v], pb[v + 1]) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Convert cubic contour list to TrueType glyph with extrema splits, deduplicated integer coords,
/// exact integer bounding box, and overlap detection.
pub fn contours_to_tt_glyph(contours: &[Contour], max_err: f64) -> TtGlyph {
    let mut tt_contours: Vec<Vec<TtPoint>> = Vec::with_capacity(contours.len());

    for contour in contours {
        if contour.is_empty() {
            continue;
        }
        let mut pts: Vec<TtPoint> = Vec::new();
        let mut cur = (0.0, 0.0);
        let mut quad_run: Vec<(Point, Point)> = Vec::new();

        let flush_quads = |run: &mut Vec<(Point, Point)>, out: &mut Vec<TtPoint>| {
            for i in 0..run.len() {
                let (c, end) = run[i];
                let ic = TtPoint {
                    x: py_round(c.0) as i16,
                    y: py_round(c.1) as i16,
                    on_curve: false,
                };
                out.push(ic);
                let iend = TtPoint {
                    x: py_round(end.0) as i16,
                    y: py_round(end.1) as i16,
                    on_curve: true,
                };
                if i + 1 < run.len() {
                    let next_c = run[i + 1].0;
                    let mid_x = (ic.x as f64 + py_round(next_c.0)) * 0.5;
                    let mid_y = (ic.y as f64 + py_round(next_c.1)) * 0.5;
                    if (mid_x - iend.x as f64).abs() <= 0.51 && (mid_y - iend.y as f64).abs() <= 0.51 {
                        continue;
                    }
                }
                out.push(iend);
            }
            run.clear();
        };

        for &cmd in contour {
            match cmd {
                Cmd::MoveTo(p) => {
                    cur = p;
                    pts.push(TtPoint {
                        x: py_round(p.0) as i16,
                        y: py_round(p.1) as i16,
                        on_curve: true,
                    });
                }
                Cmd::LineTo(p) => {
                    if !quad_run.is_empty() {
                        flush_quads(&mut quad_run, &mut pts);
                    }
                    pts.push(TtPoint {
                        x: py_round(p.0) as i16,
                        y: py_round(p.1) as i16,
                        on_curve: true,
                    });
                    cur = p;
                }
                Cmd::CurveTo(c1, c2, p3) => {
                    // Split cubic analytically at x/y extrema first so every extremum is on-curve
                    for (sp0, sc1, sc2, sp3) in split_cubic_at_extrema(cur, c1, c2, p3) {
                        let mut segs = Vec::new();
                        cubic_to_quads_recursive(sp0, sc1, sc2, sp3, max_err, 0, &mut segs);
                        quad_run.extend(segs);
                    }
                    cur = p3;
                }
                Cmd::ClosePath => {
                    if !quad_run.is_empty() {
                        flush_quads(&mut quad_run, &mut pts);
                    }
                }
            }
        }

        // Deduplicate consecutive identical coordinates (including wrap-around)
        let mut clean: Vec<TtPoint> = Vec::with_capacity(pts.len());
        for p in pts {
            if let Some(prev) = clean.last_mut() {
                if prev.x == p.x && prev.y == p.y {
                    // Prefer keeping an on-curve point over off-curve when collapsed
                    if !prev.on_curve && p.on_curve {
                        prev.on_curve = true;
                    }
                    continue;
                }
            }
            clean.push(p);
        }
        while clean.len() > 1 {
            let first = clean[0];
            let last = *clean.last().unwrap();
            if first.x == last.x && first.y == last.y {
                if !first.on_curve && last.on_curve {
                    clean[0].on_curve = true;
                }
                clean.pop();
            } else {
                break;
            }
        }

        if clean.len() >= 3 {
            tt_contours.push(clean);
        }
    }

    let mut x_min = i16::MAX;
    let mut y_min = i16::MAX;
    let mut x_max = i16::MIN;
    let mut y_max = i16::MIN;
    let mut any = false;
    for c in &tt_contours {
        for p in c {
            any = true;
            x_min = x_min.min(p.x);
            y_min = y_min.min(p.y);
            x_max = x_max.max(p.x);
            y_max = y_max.max(p.y);
        }
    }
    if !any {
        return TtGlyph::empty();
    }

    let has_overlap = contour_has_overlap(&tt_contours);
    TtGlyph {
        contours: tt_contours,
        components: Vec::new(),
        x_min,
        y_min,
        x_max,
        y_max,
        has_overlap,
    }
}

fn sorted_extrema_ts(p0: Point, p1: Point, p2: Point, p3: Point) -> Vec<f64> {
    let mut ts = Vec::with_capacity(4);
    axis_extrema_ts(p0.0, p1.0, p2.0, p3.0, &mut ts);
    axis_extrema_ts(p0.1, p1.1, p2.1, p3.1, &mut ts);
    ts.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    ts.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
    ts
}

fn split_cubic_at_ts(
    p0: Point,
    p1: Point,
    p2: Point,
    p3: Point,
    ts: &[f64],
) -> Vec<(Point, Point, Point, Point)> {
    let mut out = Vec::with_capacity(ts.len() + 1);
    let mut cur = (p0, p1, p2, p3);
    let mut prev_t = 0.0;
    for &t in ts {
        let clamped = t.clamp(prev_t + 1e-4, 1.0 - 1e-4);
        let local_t = (clamped - prev_t) / (1.0 - prev_t);
        let (left, right) = split_cubic(cur.0, cur.1, cur.2, cur.3, local_t);
        out.push(left);
        cur = right;
        prev_t = clamped;
    }
    out.push(cur);
    out
}

fn cubic_to_quads_compat(
    segs: [(Point, Point, Point, Point); 4],
    max_err: f64,
    depth: u8,
    outs: &mut [Vec<(Point, Point)>; 4],
) {
    let mut ctrls = [(0.0, 0.0); 4];
    let mut all_ok = true;
    for k in 0..4 {
        let (p0, p1, p2, p3) = segs[k];
        let (c, err) = cubic_approx_quadratic(p0, p1, p2, p3);
        ctrls[k] = c;
        if err > max_err {
            all_ok = false;
        }
    }
    if all_ok || depth >= 8 {
        for k in 0..4 {
            let (p0, _, _, p3) = segs[k];
            let min_x = p0.0.min(p3.0);
            let max_x = p0.0.max(p3.0);
            let min_y = p0.1.min(p3.1);
            let max_y = p0.1.max(p3.1);
            let clamped = (ctrls[k].0.clamp(min_x, max_x), ctrls[k].1.clamp(min_y, max_y));
            outs[k].push((clamped, p3));
        }
    } else {
        let mut lefts = [((0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0)); 4];
        let mut rights = lefts;
        for k in 0..4 {
            let (l, r) = split_cubic(segs[k].0, segs[k].1, segs[k].2, segs[k].3, 0.5);
            lefts[k] = l;
            rights[k] = r;
        }
        cubic_to_quads_compat(lefts, max_err, depth + 1, outs);
        cubic_to_quads_compat(rights, max_err, depth + 1, outs);
    }
}

fn cmd_kind(cmd: Cmd) -> u8 {
    match cmd {
        Cmd::MoveTo(_) => 0,
        Cmd::LineTo(_) => 1,
        Cmd::CurveTo(_, _, _) => 2,
        Cmd::ClosePath => 3,
    }
}

/// Convert 4 compatible cubic contour masters into TrueType glyphs with guaranteed identical
/// contour count, point count, and on-curve flag sequence for 100% `gvar` interpolation.
/// Returns `None` if the masters' contour/command topology differs.
pub fn contours_to_tt_glyphs_compatible(
    masters: &[&[Contour]; 4],
    max_err: f64,
) -> Option<[TtGlyph; 4]> {
    let nc = masters[0].len();
    for k in 1..4 {
        if masters[k].len() != nc {
            return None;
        }
    }
    for ci in 0..nc {
        let cl = masters[0][ci].len();
        for k in 1..4 {
            if masters[k][ci].len() != cl {
                return None;
            }
            for i in 0..cl {
                if cmd_kind(masters[0][ci][i]) != cmd_kind(masters[k][ci][i]) {
                    return None;
                }
            }
        }
    }

    let mut all_tt: [Vec<Vec<TtPoint>>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];

    for ci in 0..nc {
        let cl = masters[0][ci].len();
        if cl == 0 {
            continue;
        }
        let mut pts: [Vec<TtPoint>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        let mut curs = [(0.0, 0.0); 4];
        let mut quad_runs: [Vec<(Point, Point)>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];

        let flush_all = |runs: &mut [Vec<(Point, Point)>; 4], outs: &mut [Vec<TtPoint>; 4]| {
            let n = runs[0].len();
            if n == 0 {
                return;
            }
            for i in 0..n {
                let mut ics = [TtPoint { x: 0, y: 0, on_curve: false }; 4];
                let mut iends = [TtPoint { x: 0, y: 0, on_curve: true }; 4];
                for k in 0..4 {
                    let (c, end) = runs[k][i];
                    ics[k] = TtPoint { x: py_round(c.0) as i16, y: py_round(c.1) as i16, on_curve: false };
                    iends[k] = TtPoint { x: py_round(end.0) as i16, y: py_round(end.1) as i16, on_curve: true };
                    outs[k].push(ics[k]);
                }
                let mut can_elide = i + 1 < n;
                if can_elide {
                    for k in 0..4 {
                        let next_c = runs[k][i + 1].0;
                        let mid_x = (ics[k].x as f64 + py_round(next_c.0)) * 0.5;
                        let mid_y = (ics[k].y as f64 + py_round(next_c.1)) * 0.5;
                        if (mid_x - iends[k].x as f64).abs() > 0.51
                            || (mid_y - iends[k].y as f64).abs() > 0.51
                        {
                            can_elide = false;
                            break;
                        }
                    }
                }
                if !can_elide {
                    for k in 0..4 {
                        outs[k].push(iends[k]);
                    }
                }
            }
            for k in 0..4 {
                runs[k].clear();
            }
        };

        for idx in 0..cl {
            match masters[0][ci][idx] {
                Cmd::MoveTo(_) => {
                    for k in 0..4 {
                        if let Cmd::MoveTo(p) = masters[k][ci][idx] {
                            curs[k] = p;
                            pts[k].push(TtPoint {
                                x: py_round(p.0) as i16,
                                y: py_round(p.1) as i16,
                                on_curve: true,
                            });
                        }
                    }
                }
                Cmd::LineTo(_) => {
                    flush_all(&mut quad_runs, &mut pts);
                    for k in 0..4 {
                        if let Cmd::LineTo(p) = masters[k][ci][idx] {
                            pts[k].push(TtPoint {
                                x: py_round(p.0) as i16,
                                y: py_round(p.1) as i16,
                                on_curve: true,
                            });
                            curs[k] = p;
                        }
                    }
                }
                Cmd::CurveTo(_, _, _) => {
                    let mut cubics = [((0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0)); 4];
                    let mut ts_all: [Vec<f64>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
                    let mut ref_k = 0usize;
                    for k in 0..4 {
                        if let Cmd::CurveTo(c1, c2, p3) = masters[k][ci][idx] {
                            cubics[k] = (curs[k], c1, c2, p3);
                            ts_all[k] = sorted_extrema_ts(curs[k], c1, c2, p3);
                            if ts_all[k].len() > ts_all[ref_k].len() {
                                ref_k = k;
                            }
                            curs[k] = p3;
                        }
                    }
                    let target_n = ts_all[ref_k].len();
                    let ref_ts = ts_all[ref_k].clone();
                    let mut splits: [Vec<(Point, Point, Point, Point)>; 4] =
                        [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
                    for k in 0..4 {
                        let chosen: Vec<f64> = if ts_all[k].len() == target_n {
                            ts_all[k].clone()
                        } else {
                            let mut v: Vec<f64> = Vec::with_capacity(target_n);
                            for &rt in &ref_ts {
                                let best = ts_all[k]
                                    .iter()
                                    .copied()
                                    .filter(|&cand| (cand - rt).abs() < 0.12 && v.last().map_or(true, |&prev| cand > prev + 1e-3))
                                    .min_by(|a, b| (a - rt).abs().partial_cmp(&(b - rt).abs()).unwrap_or(std::cmp::Ordering::Equal));
                                v.push(best.unwrap_or(rt));
                            }
                            v
                        };
                        splits[k] = split_cubic_at_ts(cubics[k].0, cubics[k].1, cubics[k].2, cubics[k].3, &chosen);
                    }
                    let sub_n = splits[0].len();
                    for s in 0..sub_n {
                        let mut seg_out: [Vec<(Point, Point)>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
                        cubic_to_quads_compat(
                            [splits[0][s], splits[1][s], splits[2][s], splits[3][s]],
                            max_err,
                            0,
                            &mut seg_out,
                        );
                        for k in 0..4 {
                            quad_runs[k].extend(seg_out[k].iter().copied());
                        }
                    }
                }
                Cmd::ClosePath => {
                    flush_all(&mut quad_runs, &mut pts);
                }
            }
        }

        // Deduplicate index i ONLY if ALL 4 masters collapse identically
        let npts = pts[0].len();
        let mut clean: [Vec<TtPoint>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        for i in 0..npts {
            let all_dup = clean[0].last().is_some()
                && (0..4).all(|k| {
                    let prev = clean[k].last().unwrap();
                    prev.x == pts[k][i].x && prev.y == pts[k][i].y
                });
            if all_dup {
                for k in 0..4 {
                    let prev = clean[k].last_mut().unwrap();
                    if !prev.on_curve && pts[k][i].on_curve {
                        prev.on_curve = true;
                    }
                }
                continue;
            }
            for k in 0..4 {
                clean[k].push(pts[k][i]);
            }
        }
        while clean[0].len() > 1 {
            let all_wrap = (0..4).all(|k| {
                let first = clean[k][0];
                let last = *clean[k].last().unwrap();
                first.x == last.x && first.y == last.y
            });
            if all_wrap {
                for k in 0..4 {
                    let last = clean[k].pop().unwrap();
                    if !clean[k][0].on_curve && last.on_curve {
                        clean[k][0].on_curve = true;
                    }
                }
            } else {
                break;
            }
        }
        if clean[0].len() >= 3 {
            for k in 0..4 {
                all_tt[k].push(std::mem::take(&mut clean[k]));
            }
        }
    }

    let build_one = |cs: Vec<Vec<TtPoint>>| -> TtGlyph {
        let mut x_min = i16::MAX;
        let mut y_min = i16::MAX;
        let mut x_max = i16::MIN;
        let mut y_max = i16::MIN;
        let mut any = false;
        for c in &cs {
            for p in c {
                any = true;
                x_min = x_min.min(p.x);
                y_min = y_min.min(p.y);
                x_max = x_max.max(p.x);
                y_max = y_max.max(p.y);
            }
        }
        if !any {
            return TtGlyph::empty();
        }
        let has_overlap = contour_has_overlap(&cs);
        TtGlyph { contours: cs, components: Vec::new(), x_min, y_min, x_max, y_max, has_overlap }
    };

    Some([
        build_one(std::mem::take(&mut all_tt[0])),
        build_one(std::mem::take(&mut all_tt[1])),
        build_one(std::mem::take(&mut all_tt[2])),
        build_one(std::mem::take(&mut all_tt[3])),
    ])
}
