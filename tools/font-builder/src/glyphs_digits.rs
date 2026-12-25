//! Geometric lining digits (0-9) for Damocles Sans (v0.100 parity).

use std::collections::BTreeMap;

use crate::geometry::{ensure_winding, normalize_glyph, poly, ring, rotate_contours, Cmd, GlyphDef};
use crate::metrics::{CAP_HEIGHT, OVERSHOOT, WeightSpec};

fn push_cubic_arc(
    out: &mut Vec<Cmd>,
    acx: f64,
    acy: f64,
    arx: f64,
    ary: f64,
    a0: f64,
    a1: f64,
    nseg: usize,
) {
    let da = (a1 - a0) / nseg as f64;
    let kap = (4.0 / 3.0) * (da / 4.0).tan();
    for s in 0..nseg {
        let t0 = a0 + s as f64 * da;
        let t1 = t0 + da;
        let (s0, c0) = t0.sin_cos();
        let (s1, c1) = t1.sin_cos();
        let p1 = (acx + arx * (c0 - kap * s0), acy + ary * (s0 + kap * c0));
        let p2 = (acx + arx * (c1 + kap * s1), acy + ary * (s1 - kap * c1));
        let p3 = (acx + arx * c1, acy + ary * s1);
        out.push(Cmd::CurveTo(p1, p2, p3));
    }
}

pub fn build_digits(spec: &WeightSpec) -> BTreeMap<char, GlyphDef> {
    let h = CAP_HEIGHT as f64;
    let ov = OVERSHOOT;
    let st = spec.stem;
    let hb = spec.hbar;
    let dg = spec.diag;
    let sb = spec.sb_scale;

    let mut g = BTreeMap::new();

    // 0 — sleek geometric oval matching numeral family rhythm (0 overlaps)
    {
        let rx0 = 232.0 + st * 0.24;
        let ry0 = h * 0.5 + ov;
        g.insert('0', normalize_glyph(ring(rx0, h * 0.5, rx0, ry0, st, hb), 50.0 * sb, 50.0 * sb));
    }
    // 1 — single crisp 6-point CW contour (0 overlaps)
    {
        let sx = 116.0;
        let c = poly(
            &[
                (0.0, h - hb),
                (0.0, h),
                (sx + st, h),
                (sx + st, 0.0),
                (sx, 0.0),
                (sx, h - hb),
            ],
            false,
        );
        g.insert('1', normalize_glyph(vec![c], 50.0 * sb, 98.0 * sb));
    }
    // 2 — single non-overlapping contour with exact ellipse-tangent diagonal and crisp baseline foot
    {
        let top_y = h + ov;
        let rx = 188.0 + st * 0.24;
        let ry = rx * 0.98;
        let cx = 18.0 + rx;
        let cy = top_y - ry;
        let right_x = cx + rx;
        let foot_h = hb * 0.96;
        let rise = (foot_h * 0.78).max(16.0);
        let dg_2 = dg * 0.94;

        // Exact tangent from bottom-left outer corner (0, rise) to INNER arch ellipse (upper/left edge of diagonal)
        let rx_in = (rx - st * 0.96).max(40.0);
        let ry_in = (ry - hb * 0.96).max(40.0);
        let ui = (0.0 - cx) / rx_in;
        let vi = (rise - cy) / ry_in;
        let ri = (ui * ui + vi * vi).sqrt().max(1.001);
        let theta_in = vi.atan2(ui) + (1.0 / ri).clamp(-1.0, 1.0).acos();
        let tx_in = cx + rx_in * theta_in.cos();
        let ty_in = cy + ry_in * theta_in.sin();

        // Shift that diagonal DOWN/RIGHT along its unit normal by dg_2 to get lower/right edge of diagonal
        let ddx = tx_in;
        let ddy = ty_in - rise;
        let dlen = (ddx * ddx + ddy * ddy).sqrt().max(1.0);
        let nx = ddy / dlen;
        let ny = -ddx / dlen;
        let off_x = nx * dg_2;
        let off_y = ny * dg_2;
        let t_foot = (foot_h - (rise + off_y)) / ddy;
        let ix_foot = (off_x + t_foot * ddx).max(0.0);

        // Exact tangent from inner foot corner (ix_foot, foot_h) to OUTER arch ellipse
        let uo = (ix_foot - cx) / rx;
        let vo = (foot_h - cy) / ry;
        let ro = (uo * uo + vo * vo).sqrt().max(1.001);
        let theta_out = vo.atan2(uo) + (1.0 / ro).clamp(-1.0, 1.0).acos();

        // Helper: cubic Bezier arc sampled as exact CurveTo segments
        let push_arc = |out: &mut Vec<crate::geometry::Cmd>,
                        acx: f64,
                        acy: f64,
                        arx: f64,
                        ary: f64,
                        a0: f64,
                        a1: f64,
                        nseg: usize| {
            let da = (a1 - a0) / nseg as f64;
            let kap = (4.0 / 3.0) * (da / 4.0).tan();
            for s in 0..nseg {
                let t0 = a0 + s as f64 * da;
                let t1 = t0 + da;
                let (s0, c0) = t0.sin_cos();
                let (s1, c1) = t1.sin_cos();
                let p1 = (acx + arx * (c0 - kap * s0), acy + ary * (s0 + kap * c0));
                let p2 = (acx + arx * (c1 + kap * s1), acy + ary * (s1 - kap * c1));
                let p3 = (acx + arx * c1, acy + ary * s1);
                out.push(crate::geometry::Cmd::CurveTo(p1, p2, p3));
            }
        };

        let left_ang = 178.0_f64.to_radians();
        let lx_out = cx + rx * left_ang.cos();
        let ly_out = cy + ry * left_ang.sin();

        let mut c = vec![
            crate::geometry::Cmd::MoveTo((0.0, 0.0)),
            crate::geometry::Cmd::LineTo((0.0, rise)),
            crate::geometry::Cmd::LineTo((tx_in, ty_in)),
        ];
        // Inner arch CCW from theta_in up over crown to left terminal (178 deg)
        push_arc(&mut c, cx, cy, rx_in, ry_in, theta_in, left_ang, 3);
        // Flat horizontal left terminal
        c.push(crate::geometry::Cmd::LineTo((lx_out, ly_out)));
        // Outer arch CW back down from 178 deg to theta_out
        push_arc(&mut c, cx, cy, rx, ry, left_ang, theta_out, 3);
        // Lower/right edge of diagonal down to foot corner
        c.push(crate::geometry::Cmd::LineTo((ix_foot, foot_h)));
        c.push(crate::geometry::Cmd::LineTo((right_x, foot_h)));
        c.push(crate::geometry::Cmd::LineTo((right_x, 0.0)));
        c.push(crate::geometry::Cmd::ClosePath);

        g.insert('2', normalize_glyph(vec![crate::geometry::ensure_winding(c, false)], 40.0 * sb, 40.0 * sb));
    }
    // 3 — single sculpted non-overlapping contour matching '8' vertical rhythm & pinched waist
    {
        let k = crate::geometry::kappa();
        let top_y = h + ov;
        let bot_y = -ov;
        let ym = h * 0.525;
        let rx_t = 176.0 + st * 0.24;
        let rx_b = 202.0 + st * 0.26;
        let cx = rx_b;
        let top_cy = (ym + top_y) * 0.5 + 8.0;
        let bot_cy = (bot_y + ym) * 0.5 - 6.0;
        let waist_x = (rx_t * 0.54 + st * 0.14).max(st * 1.08);
        let waist_h = hb * 0.86;

        // Open-left terminal angles (clean horizontal cuts matching geometric '3')
        let top_term_a = 158.0_f64.to_radians();
        let bot_term_a = -158.0_f64.to_radians();
        let top_ry = top_y - top_cy;
        let bot_ry = bot_cy - bot_y;

        let t_out_x = cx + rx_t * top_term_a.cos();
        let t_out_y = top_cy + top_ry * top_term_a.sin();
        let b_out_x = cx + rx_b * bot_term_a.cos();
        let b_out_y = bot_cy + bot_ry * bot_term_a.sin();

        let t_in_rx = (rx_t - st * 0.95).max(32.0);
        let t_in_y1 = top_y - hb * 0.94;
        let t_in_y0 = ym + waist_h * 0.5;
        let t_in_cy = (t_in_y0 + t_in_y1) * 0.5;
        let t_in_ry = ((t_in_y1 - t_in_y0) * 0.5).max(28.0);

        let b_in_rx = (rx_b - st * 0.96).max(36.0);
        let b_in_y1 = ym - waist_h * 0.5;
        let b_in_y0 = bot_y + hb * 0.96;
        let b_in_cy = (b_in_y0 + b_in_y1) * 0.5;
        let b_in_ry = ((b_in_y1 - b_in_y0) * 0.5).max(32.0);

        let t_in_x = cx + t_in_rx * top_term_a.cos();
        let t_in_y = t_out_y.min(t_in_cy + t_in_ry * 0.65);
        let b_in_x = cx + b_in_rx * bot_term_a.cos();
        let b_in_y = b_out_y.max(b_in_cy - b_in_ry * 0.65);
        let mid_tip_x = cx - 98.0 + st * 0.12;

        // Trace clockwise: top-left terminal -> crown -> waist pinch -> bottom -> bottom-left terminal -> inner bowls & crossbar
        let c = vec![
            crate::geometry::Cmd::MoveTo((t_out_x, t_out_y)),
            // Upper-left shoulder to top crown
            crate::geometry::Cmd::CurveTo(
                (t_out_x + 28.0, top_y - 12.0),
                (cx - rx_t * k, top_y),
                (cx, top_y),
            ),
            // Top crown to upper-right shoulder
            crate::geometry::Cmd::CurveTo(
                (cx + rx_t * k, top_y),
                (cx + rx_t, top_cy + top_ry * k),
                (cx + rx_t, top_cy),
            ),
            // Upper-right shoulder tapering cleanly into pinched waist
            crate::geometry::Cmd::CurveTo(
                (cx + rx_t, top_cy - (top_cy - ym) * 0.56),
                (cx + waist_x + (rx_t - waist_x) * 0.18, ym + (top_cy - ym) * 0.24),
                (cx + waist_x, ym),
            ),
            // Waist flaring smoothly into lower-right belly
            crate::geometry::Cmd::CurveTo(
                (cx + waist_x + (rx_b - waist_x) * 0.22, ym - (ym - bot_cy) * 0.22),
                (cx + rx_b, bot_cy + (ym - bot_cy) * 0.54),
                (cx + rx_b, bot_cy),
            ),
            // Lower-right belly to bottom nadir
            crate::geometry::Cmd::CurveTo(
                (cx + rx_b, bot_cy - bot_ry * k),
                (cx + rx_b * k, bot_y),
                (cx, bot_y),
            ),
            // Bottom nadir to bottom-left outer terminal
            crate::geometry::Cmd::CurveTo(
                (cx - rx_b * k, bot_y),
                (b_out_x + 28.0, bot_y + 12.0),
                (b_out_x, b_out_y),
            ),
            // Bottom-left flat horizontal terminal
            crate::geometry::Cmd::LineTo((b_in_x, b_in_y)),
            // Inner lower bowl back up-left to bottom nadir
            crate::geometry::Cmd::CurveTo(
                (b_in_x + 16.0, b_in_y0 + 10.0),
                (cx - b_in_rx * k, b_in_y0),
                (cx, b_in_y0),
            ),
            // Inner lower nadir to inner lower-right wall
            crate::geometry::Cmd::CurveTo(
                (cx + b_in_rx * k, b_in_y0),
                (cx + b_in_rx, b_in_cy - b_in_ry * k),
                (cx + b_in_rx, b_in_cy),
            ),
            // Inner lower-right wall back to bottom of middle bar
            crate::geometry::Cmd::CurveTo(
                (cx + b_in_rx, b_in_cy + b_in_ry * k),
                (cx + b_in_rx * k, b_in_y1),
                (cx, b_in_y1),
            ),
            // Middle bar underside -> flat vertical tip -> middle bar topside
            crate::geometry::Cmd::LineTo((mid_tip_x, b_in_y1)),
            crate::geometry::Cmd::LineTo((mid_tip_x, t_in_y0)),
            crate::geometry::Cmd::LineTo((cx, t_in_y0)),
            // Inner upper-right bowl up to inner upper crown
            crate::geometry::Cmd::CurveTo(
                (cx + t_in_rx * k, t_in_y0),
                (cx + t_in_rx, t_in_cy - t_in_ry * k),
                (cx + t_in_rx, t_in_cy),
            ),
            crate::geometry::Cmd::CurveTo(
                (cx + t_in_rx, t_in_cy + t_in_ry * k),
                (cx + t_in_rx * k, t_in_y1),
                (cx, t_in_y1),
            ),
            // Inner upper crown back down to top-left inner terminal
            crate::geometry::Cmd::CurveTo(
                (cx - t_in_rx * k, t_in_y1),
                (t_in_x + 16.0, t_in_y1 - 10.0),
                (t_in_x, t_in_y),
            ),
            crate::geometry::Cmd::ClosePath,
        ];

        g.insert('3', normalize_glyph(vec![crate::geometry::ensure_winding(c, false)], 40.0 * sb, 44.0 * sb));
    }
    // 4 — single non-overlapping outer contour + crisp CCW triangular counter (optically thinned bar/diag)
    {
        let top_y = h + ov;
        let w = 456.0 + st * 0.50;
        let stem_r = w - 76.0;
        let stem_l = stem_r - st;
        let bar_y0 = 198.0;
        let bar_h = hb * 0.94;
        let bar_y1 = bar_y0 + bar_h;
        let apex_l = stem_r - st * 0.92;
        let dg_4 = dg * 0.92;

        // Outer CW contour (zero overlaps, crisp apex & clean mitered bottom-left corner)
        let outer = poly(
            &[
                (0.0, bar_y0),
                (apex_l, top_y),
                (stem_r, top_y),
                (stem_r, bar_y1),
                (w, bar_y1),
                (w, bar_y0),
                (stem_r, bar_y0),
                (stem_r, 0.0),
                (stem_l, 0.0),
                (stem_l, bar_y0),
            ],
            false,
        );

        // Inner CCW triangular counter (inner diagonal offset inward by dg_4)
        let ddx = apex_l;
        let ddy = top_y - bar_y0;
        let dlen = (ddx * ddx + ddy * ddy).sqrt().max(1.0);
        let dx_shift = dg_4 * dlen / ddy;
        let ix_at_y = |y: f64| dx_shift + (y - bar_y0) * ddx / ddy;
        let iy_at_x = |x: f64| bar_y0 + (x - dx_shift) * ddy / ddx;

        let hole_bl = (ix_at_y(bar_y1), bar_y1);
        let hole_top = (stem_l, iy_at_x(stem_l));
        let hole_br = (stem_l, bar_y1);
        let hole = poly(&[hole_bl, hole_top, hole_br], true);

        g.insert('4', normalize_glyph(vec![outer, hole], 34.0 * sb, 34.0 * sb));
    }
    // 5 — single sculpted non-overlapping contour (no stem/belly step, matching 3 & 8 rhythm)
    {
        let k = crate::geometry::kappa();
        let top_y = h;
        let top_bar_h = hb * 0.96;
        let st_v = st * 0.96;
        let bot_y = -ov;
        let rx_b = 204.0 + st * 0.26;
        let cx = rx_b;
        let stem_x = cx - rx_b + 38.0;
        let top_r = cx + rx_b - 32.0;

        let bow_top = h * 0.625;
        let bot_cy = (bot_y + bow_top) * 0.5;
        let bot_ry = (bow_top - bot_y) * 0.5;

        let b_in_rx = (rx_b - st * 0.96).max(36.0);
        let b_in_y0 = bot_y + hb * 0.96;
        let b_in_y1 = bow_top - hb * 0.90;
        let b_in_cy = (b_in_y0 + b_in_y1) * 0.5;
        let b_in_ry = ((b_in_y1 - b_in_y0) * 0.5).max(32.0);

        let bot_term_a = -156.0_f64.to_radians();
        let b_out_x = cx + rx_b * bot_term_a.cos();
        let b_out_y = bot_cy + bot_ry * bot_term_a.sin();
        let b_in_x = cx + b_in_rx * bot_term_a.cos();
        let b_in_y = b_out_y.max(b_in_cy - b_in_ry * 0.68);

        // Right edge of stem joins the OUTER top shoulder of the bowl (no crossing!),
        // and left edge of stem joins the INNER top shoulder of the bowl.
        let stem_r = stem_x + st_v;
        let neck_out_y = bow_top - hb * 0.56;
        let neck_in_y = b_in_y1 - hb * 0.44;

        let c = vec![
            Cmd::MoveTo((stem_x, top_y)),
            Cmd::LineTo((top_r, top_y)),
            Cmd::LineTo((top_r, top_y - top_bar_h)),
            Cmd::LineTo((stem_r, top_y - top_bar_h)),
            Cmd::LineTo((stem_r, neck_out_y)),
            // Smooth OUTER shoulder rising from stem_r up to outer crown of belly
            Cmd::CurveTo(
                (stem_r + (cx - stem_r) * 0.22, bow_top - (bow_top - neck_out_y) * 0.24),
                (cx - rx_b * k * 0.58, bow_top),
                (cx, bow_top),
            ),
            // Outer right belly down to outer bottom nadir
            Cmd::CurveTo(
                (cx + rx_b * k, bow_top),
                (cx + rx_b, bot_cy + bot_ry * k),
                (cx + rx_b, bot_cy),
            ),
            Cmd::CurveTo(
                (cx + rx_b, bot_cy - bot_ry * k),
                (cx + rx_b * k, bot_y),
                (cx, bot_y),
            ),
            // Outer bottom nadir to bottom-left outer terminal
            Cmd::CurveTo(
                (cx - rx_b * k, bot_y),
                (b_out_x + 28.0, bot_y + 12.0),
                (b_out_x, b_out_y),
            ),
            // Crisp horizontal bottom-left open terminal
            Cmd::LineTo((b_in_x, b_in_y)),
            // Inner bottom nadir around inner right belly up to inner upper crown
            Cmd::CurveTo(
                (b_in_x + 18.0, b_in_y0 + 10.0),
                (cx - b_in_rx * k, b_in_y0),
                (cx, b_in_y0),
            ),
            Cmd::CurveTo(
                (cx + b_in_rx * k, b_in_y0),
                (cx + b_in_rx, b_in_cy - b_in_ry * k),
                (cx + b_in_rx, b_in_cy),
            ),
            Cmd::CurveTo(
                (cx + b_in_rx, b_in_cy + b_in_ry * k),
                (cx + b_in_rx * k, b_in_y1),
                (cx, b_in_y1),
            ),
            // Smooth INNER shoulder back down to left edge of stem (stem_x)
            Cmd::CurveTo(
                (cx - b_in_rx * k * 0.72, b_in_y1),
                (stem_x + (cx - stem_x) * 0.24, b_in_y1 - (b_in_y1 - neck_in_y) * 0.24),
                (stem_x, neck_in_y),
            ),
            Cmd::ClosePath,
        ];
        g.insert('5', normalize_glyph(vec![ensure_winding(c, false)], 40.0 * sb, 44.0 * sb));
    }
    // 6 & 9 — exact 180-degree rotational twins (1 CW outer + 1 CCW hole, 0 overlaps)
    let (six_cs, six_cx) = {
        let rx = 208.0 + st * 0.26;
        let ry = (h * 0.62 + ov) * 0.5;
        let cx = rx;
        let cy = ry - ov;
        let rx_in = (rx - st * 0.96).max(36.0);
        let ry_in = (ry - hb * 0.96).max(36.0);
        let dg_6 = dg * 0.93;

        // Top-left spine endpoint at y = h, exact left-upper tangent to outer bowl ellipse
        let top_l = cx + rx * 0.04;
        let u = (top_l - cx) / rx;
        let v = (h - cy) / ry;
        let r = (u * u + v * v).sqrt().max(1.001);
        let theta_l = v.atan2(u) + (1.0 / r).clamp(-1.0, 1.0).acos();
        let tx_l = cx + rx * theta_l.cos();
        let ty_l = cy + ry * theta_l.sin();

        // Shift tangent spine right/down by dg_6 along inward normal for uniform optical thickness
        let ddx = tx_l - top_l;
        let ddy = ty_l - h;
        let dlen = (ddx * ddx + ddy * ddy).sqrt().max(1.0);
        // Since going down-left (ddx < 0, ddy < 0), right/down normal is (-ddy, ddx)/dlen
        let nx = -ddy / dlen;
        let ny = ddx / dlen;
        let p0x = top_l + nx * dg_6;
        let p0y = h + ny * dg_6;
        // Intersect shifted line with y = h -> top_r
        let t_top = (h - p0y) / ddy;
        let top_r = p0x + t_top * ddx;

        // Exact ray-ellipse intersection of inner spine edge (from (top_r, h) along (ddx, ddy)) with outer bowl
        let ox = (top_r - cx) / rx;
        let oy = (h - cy) / ry;
        let vx = ddx / rx;
        let vy = ddy / ry;
        let qa = vx * vx + vy * vy;
        let qb = 2.0 * (ox * vx + oy * vy);
        let qc = ox * ox + oy * oy - 1.0;
        let disc = (qb * qb - 4.0 * qa * qc).max(0.0).sqrt();
        let t_hit = (-qb - disc) / (2.0 * qa);
        let jx = top_r + t_hit * ddx;
        let jy = h + t_hit * ddy;
        let theta_j = ((jy - cy) / ry).atan2((jx - cx) / rx);

        // Sweep CW around bowl from theta_j down-right -> bottom (-90°) -> left up to theta_l
        // Ensure theta_l < theta_j in continuous angle so CW sweep goes the long way around bottom
        let mut a_end = theta_l;
        while a_end >= theta_j {
            a_end -= std::f64::consts::TAU;
        }

        let mut outer = vec![
            Cmd::MoveTo((top_l, h)),
            Cmd::LineTo((top_r, h)),
            Cmd::LineTo((jx, jy)),
        ];
        push_cubic_arc(&mut outer, cx, cy, rx, ry, theta_j, a_end, 5);
        outer.push(Cmd::ClosePath);

        let hole = crate::geometry::ellipse(cx, cy, rx_in, ry_in, true);
        (vec![ensure_winding(outer, false), hole], cx)
    };
    g.insert('6', normalize_glyph(six_cs.clone(), 46.0 * sb, 46.0 * sb));
    // 7 — single crisp non-overlapping contour (zero top-right step, uniform optical diagonal)
    {
        let w = 428.0 + st * 0.36;
        let top_y = h;
        let bar_y = h - hb;
        let bar_y_r = h - hb * 0.86;
        let foot_l = 96.0 + st * 0.12;
        let dg_7 = dg * 0.98;

        // Solve foot_r so perpendicular thickness of diagonal (w, bar_y_r) -> (foot_r, 0) equals dg_7
        let mut foot_r = foot_l + dg_7 * 1.12;
        for _ in 0..4 {
            let ddx = w - foot_r;
            let ddy = bar_y_r;
            let dlen = (ddx * ddx + ddy * ddy).sqrt().max(1.0);
            foot_r = foot_l + dg_7 * dlen / ddy;
        }
        let ddx = w - foot_r;
        let ddy = bar_y_r;
        let inner_x = foot_l + bar_y * ddx / ddy;

        let c = poly(
            &[
                (0.0, top_y),
                (w, top_y),
                (w, bar_y_r),
                (foot_r, 0.0),
                (foot_l, 0.0),
                (inner_x, bar_y),
                (0.0, bar_y),
            ],
            false,
        );
        g.insert('7', normalize_glyph(vec![c], 36.0 * sb, 36.0 * sb));
    }
    // 8 — sculpted single-outer contour + two clean counters (0 overlaps, optically thinned waist)
    {
        let k = crate::geometry::kappa();
        let top_y = h + ov;
        let bot_y = -ov;
        let ym = h * 0.525;
        let rx_t = 178.0 + st * 0.25;
        let rx_b = 206.0 + st * 0.28;
        let cx = rx_b;
        let top_cy = (ym + top_y) * 0.5 + 8.0;
        let bot_cy = (bot_y + ym) * 0.5 - 6.0;
        let waist_x = (rx_t * 0.56 + st * 0.22).max(st * 1.15);

        let outer = vec![
            crate::geometry::Cmd::MoveTo((cx, top_y)),
            // Upper-right crown to shoulder
            crate::geometry::Cmd::CurveTo(
                (cx + rx_t * k, top_y),
                (cx + rx_t, top_cy + (top_y - top_cy) * k),
                (cx + rx_t, top_cy),
            ),
            // Upper-right shoulder tapering cleanly into waist
            crate::geometry::Cmd::CurveTo(
                (cx + rx_t, top_cy - (top_cy - ym) * 0.56),
                (cx + waist_x + (rx_t - waist_x) * 0.18, ym + (top_cy - ym) * 0.24),
                (cx + waist_x, ym),
            ),
            // Waist flaring smoothly into lower-right belly
            crate::geometry::Cmd::CurveTo(
                (cx + waist_x + (rx_b - waist_x) * 0.22, ym - (ym - bot_cy) * 0.22),
                (cx + rx_b, bot_cy + (ym - bot_cy) * 0.54),
                (cx + rx_b, bot_cy),
            ),
            // Lower-right belly to bottom nadir
            crate::geometry::Cmd::CurveTo(
                (cx + rx_b, bot_cy - (bot_cy - bot_y) * k),
                (cx + rx_b * k, bot_y),
                (cx, bot_y),
            ),
            // Bottom nadir to lower-left belly
            crate::geometry::Cmd::CurveTo(
                (cx - rx_b * k, bot_y),
                (cx - rx_b, bot_cy - (bot_cy - bot_y) * k),
                (cx - rx_b, bot_cy),
            ),
            // Lower-left belly tapering smoothly into waist
            crate::geometry::Cmd::CurveTo(
                (cx - rx_b, bot_cy + (ym - bot_cy) * 0.54),
                (cx - waist_x - (rx_b - waist_x) * 0.22, ym - (ym - bot_cy) * 0.22),
                (cx - waist_x, ym),
            ),
            // Waist flaring smoothly into upper-left shoulder
            crate::geometry::Cmd::CurveTo(
                (cx - waist_x - (rx_t - waist_x) * 0.18, ym + (top_cy - ym) * 0.24),
                (cx - rx_t, top_cy - (top_cy - ym) * 0.56),
                (cx - rx_t, top_cy),
            ),
            // Upper-left shoulder back to top crown
            crate::geometry::Cmd::CurveTo(
                (cx - rx_t, top_cy + (top_y - top_cy) * k),
                (cx - rx_t * k, top_y),
                (cx, top_y),
            ),
            crate::geometry::Cmd::ClosePath,
        ];
        let outer = crate::geometry::ensure_winding(outer, false);

        // Optically thinned waist bar between clean elliptical inner counters
        let waist_h = hb * 0.86;
        let t_in_y0 = ym + waist_h * 0.5;
        let t_in_y1 = top_y - hb * 0.94;
        let t_in_rx = (rx_t - st * 0.95).max(32.0);
        let t_in_ry = ((t_in_y1 - t_in_y0) * 0.5).max(28.0);
        let top_hole = crate::geometry::ellipse(cx, (t_in_y0 + t_in_y1) * 0.5, t_in_rx, t_in_ry, true);

        let b_in_y0 = bot_y + hb * 0.96;
        let b_in_y1 = ym - waist_h * 0.5;
        let b_in_rx = (rx_b - st * 0.96).max(36.0);
        let b_in_ry = ((b_in_y1 - b_in_y0) * 0.5).max(32.0);
        let bot_hole = crate::geometry::ellipse(cx, (b_in_y0 + b_in_y1) * 0.5, b_in_rx, b_in_ry, true);

        g.insert('8', normalize_glyph(vec![outer, top_hole, bot_hole], 46.0 * sb, 46.0 * sb));
    }
    // 9 — exact 180-degree rotational twin of '6' (0 overlaps, +13 top overshoot)
    {
        let nine_cs = rotate_contours(&six_cs, 180.0, six_cx, h * 0.5);
        g.insert('9', normalize_glyph(nine_cs, 46.0 * sb, 46.0 * sb));
    }

    g
}
