//! Uppercase geometric sans glyph builders (A-Z) for Damocles Sans (v0.100 parity).

use std::collections::BTreeMap;

use crate::geometry::{
    arc_stroke, line_intersect, normalize_glyph, poly, rect, ring, rounded_bowl_right,
    stroke_diag_hcut, stroke_line, stroke_smooth_cubic_ribbon, Contour, GlyphDef,
};
use crate::metrics::{CAP_HEIGHT, OVERSHOOT, WeightSpec};

pub fn build_s_contour(
    cx: f64,
    y0: f64,
    y1: f64,
    half_w_top: f64,
    half_w_bot: f64,
    stem: f64,
    hbar: f64,
) -> Contour {
    let h = y1 - y0;
    let ym = y0 + h * 0.525;
    let yt = y1 - hbar * 0.5;
    let yb = y0 + hbar * 0.5;
    let rx_t = (half_w_top - stem * 0.5).max(20.0);
    let rx_b = (half_w_bot - stem * 0.5).max(20.0);

    let p0 = (cx + rx_t * 0.90, yt - h * 0.135);
    let p1 = (cx, yt);
    let p2 = (cx - rx_t * 0.90, yt - h * 0.195);
    let p3 = (cx, ym);
    let p4 = (cx + rx_b * 0.96, yb + h * 0.215);
    let p5 = (cx, yb);
    let p6 = (cx - rx_b * 0.95, yb + h * 0.165);

    let segs = [
        ((cx + rx_t * 0.72, yt - h * 0.015), (cx + rx_t * 0.36, yt), p1),
        ((cx - rx_t * 0.50, yt), (cx - rx_t * 0.90, yt - h * 0.070), p2),
        ((cx - rx_t * 0.90, yt - h * 0.305), (cx - rx_t * 0.45, ym + h * 0.105), p3),
        ((cx + rx_b * 0.52, ym - h * 0.115), (cx + rx_b * 0.96, yb + h * 0.330), p4),
        ((cx + rx_b * 0.96, yb + h * 0.075), (cx + rx_b * 0.52, yb), p5),
        ((cx - rx_b * 0.42, yb), (cx - rx_b * 0.80, yb + h * 0.025), p6),
    ];
    stroke_smooth_cubic_ribbon(p0, &segs, stem, hbar)
}

pub fn build_upper(spec: &WeightSpec) -> BTreeMap<char, GlyphDef> {
    let h = CAP_HEIGHT as f64;
    let ov = OVERSHOOT;
    let st = spec.stem;
    let hb = spec.hbar;
    let dg = spec.diag;
    let sb = spec.sb_scale;

    let mut g = BTreeMap::new();

    // A
    {
        let w = 640.0 + st * 0.45;
        let cx = w * 0.5;
        let apex_y = h + ov;
        let hw = dg * cx.hypot(apex_y) / apex_y * 0.5;
        let inner_top_y = line_intersect(
            (hw * 2.0, 0.0), (cx + hw * 2.0, apex_y),
            (w - hw * 2.0, 0.0), (cx - hw * 2.0, apex_y),
        ).1;
        let bar_y0 = 198.0 - hb * 0.25;
        let bar_y1 = bar_y0 + hb * 0.96;
        let lx_in = |y: f64| hw * 2.0 + y * (cx / apex_y);
        let rx_in = |y: f64| w - hw * 2.0 - y * (cx / apex_y);
        let outer = poly(
            &[
                (0.0, 0.0), (cx, apex_y), (w, 0.0),
                (w - hw * 2.0, 0.0), (rx_in(bar_y0), bar_y0),
                (lx_in(bar_y0), bar_y0), (hw * 2.0, 0.0),
            ],
            false,
        );
        let inner = poly(
            &[(lx_in(bar_y1), bar_y1), (cx, inner_top_y), (rx_in(bar_y1), bar_y1)],
            true,
        );
        g.insert('A', normalize_glyph(vec![outer, inner], 22.0 * sb, 22.0 * sb));
    }

    // B
    {
        let split_y = h * 0.515 + hb * 0.10;
        let w_top = 468.0 + st * 0.4;
        let w_bot = 516.0 + st * 0.4;
        let top_r = (h - (split_y - hb * 0.90)) * 0.5;
        let bot_r = split_y * 0.5;
        let x_t_str = (w_top - top_r).max(st + 60.0);
        let x_b_str = (w_bot - bot_r).max(st + 60.0);
        let upper = rounded_bowl_right(0.0, split_y - hb * 0.92, h, x_t_str, top_r, st, hb);
        let lower = rounded_bowl_right(0.0, 0.0, split_y, x_b_str, bot_r, st, hb);
        g.insert(
            'B',
            normalize_glyph(
                vec![upper[0].clone(), lower[0].clone(), upper[1].clone(), lower[1].clone()],
                74.0 * sb,
                52.0 * sb,
            ),
        );
    }

    // C
    {
        let rx = h * 0.5 + ov;
        let ry = h * 0.5 + ov;
        let c = arc_stroke(rx, h * 0.5, rx, ry, st, hb, 46.0, 314.0);
        g.insert('C', normalize_glyph(vec![c], 50.0 * sb, 36.0 * sb));
    }

    // D
    {
        let ry = h * 0.5;
        let rx = ry * 0.96;
        let x_str = 212.0 + st * 0.55;
        let contours = rounded_bowl_right(0.0, 0.0, h, x_str, rx, st, hb);
        g.insert('D', normalize_glyph(contours, 74.0 * sb, 50.0 * sb));
    }

    // E
    {
        let w = 435.0 + st * 0.35;
        let mid_y = h * 0.525 - hb * 0.5;
        let outer = poly(
            &[
                (0.0, 0.0), (0.0, h), (w, h), (w, h - hb),
                (st, h - hb), (st, mid_y + hb), (w * 0.87, mid_y + hb),
                (w * 0.87, mid_y), (st, mid_y), (st, hb),
                (w, hb), (w, 0.0),
            ],
            false,
        );
        g.insert('E', normalize_glyph(vec![outer], 74.0 * sb, 48.0 * sb));
    }

    // F
    {
        let w = 420.0 + st * 0.35;
        let mid_y = h * 0.525 - hb * 0.5;
        let outer = poly(
            &[
                (0.0, 0.0), (0.0, h), (w, h), (w, h - hb),
                (st, h - hb), (st, mid_y + hb), (w * 0.85, mid_y + hb),
                (w * 0.85, mid_y), (st, mid_y), (st, 0.0),
            ],
            false,
        );
        g.insert('F', normalize_glyph(vec![outer], 74.0 * sb, 36.0 * sb));
    }

    // G
    {
        let rx = h * 0.5 + ov;
        let ry = h * 0.5 + ov;
        let cx = rx;
        let cy = h * 0.5;
        let arc = arc_stroke(cx, cy, rx, ry, st, hb, 46.0, 358.0);
        let bar_y1 = cy + hb * 0.15;
        let bar_y0 = bar_y1 - hb;
        let bar_x0 = cx + rx * 0.04;
        let bar_x1 = cx + rx * 0.992;
        let spur = rect(bar_x0, bar_y0, bar_x1, bar_y1, false);
        let lip = rect(bar_x1 - st * 0.98, cy - ry * 0.18, bar_x1, bar_y1, false);
        g.insert('G', normalize_glyph(vec![arc, spur, lip], 50.0 * sb, 50.0 * sb));
    }

    // H
    {
        let w = 490.0 + st * 1.1;
        let mid_y = h * 0.52 - hb * 0.5;
        let outer = poly(
            &[
                (0.0, 0.0), (0.0, h), (st, h), (st, mid_y + hb),
                (w - st, mid_y + hb), (w - st, h), (w, h),
                (w, 0.0), (w - st, 0.0), (w - st, mid_y),
                (st, mid_y), (st, 0.0),
            ],
            false,
        );
        g.insert('H', normalize_glyph(vec![outer], 74.0 * sb, 74.0 * sb));
    }

    // I
    g.insert('I', normalize_glyph(vec![rect(0.0, 0.0, st, h, false)], 76.0 * sb, 76.0 * sb));

    // J
    {
        let r = 165.0 + st * 0.35;
        let cx = r;
        let y_join = r + 10.0;
        let stem_c = rect(cx + r - st, y_join - 6.0, cx + r, h, false);
        let hook_c = arc_stroke(cx, y_join, r, r + ov, st, hb, 195.0, 360.0);
        g.insert('J', normalize_glyph(vec![stem_c, hook_c], 44.0 * sb, 72.0 * sb));
    }

    // K
    {
        let w = 458.0 + st * 0.55;
        let stem_c = rect(0.0, 0.0, st, h, false);
        let meet_y = h * 0.395;
        let arm_up = stroke_diag_hcut((st * 0.85, meet_y), (w - dg * 0.56, h), dg);
        let leg_start_x = st * 0.85 + (w - dg * 0.56 - st * 0.85) * 0.32;
        let leg_start_y = meet_y + (h - meet_y) * 0.32;
        let leg_dn = stroke_diag_hcut((leg_start_x, leg_start_y), (w - dg * 0.56 + 18.0, 0.0), dg);
        g.insert('K', normalize_glyph(vec![stem_c, arm_up, leg_dn], 74.0 * sb, 30.0 * sb));
    }

    // L
    {
        let w = 398.0 + st * 0.35;
        let outer = poly(
            &[(0.0, 0.0), (0.0, h), (st, h), (st, hb), (w, hb), (w, 0.0)],
            false,
        );
        g.insert('L', normalize_glyph(vec![outer], 74.0 * sb, 32.0 * sb));
    }

    // M
    {
        let w = 650.0 + st * 1.15;
        let cx = w * 0.5;
        let left_leg = rect(0.0, 0.0, st, h, false);
        let right_leg = rect(w - st, 0.0, w, h, false);
        let v_bot_y = 26.0 - spec.us_weight_class as f64 * 0.04;
        let left_d = stroke_diag_hcut((st * 0.55, h), (cx, v_bot_y), dg * 0.96);
        let right_d = stroke_diag_hcut((w - st * 0.55, h), (cx, v_bot_y), dg * 0.96);
        g.insert('M', normalize_glyph(vec![left_leg, right_leg, left_d, right_d], 72.0 * sb, 72.0 * sb));
    }

    // N
    {
        let w = 505.0 + st * 1.05;
        let left_leg = rect(0.0, 0.0, st, h, false);
        let right_leg = rect(w - st, 0.0, w, h, false);
        let diag = stroke_diag_hcut((st * 0.52, h), (w - st * 0.52, 0.0), dg * 0.98);
        g.insert('N', normalize_glyph(vec![left_leg, right_leg, diag], 74.0 * sb, 74.0 * sb));
    }

    // O
    {
        let rx = h * 0.5 + ov;
        let ry = h * 0.5 + ov;
        g.insert('O', normalize_glyph(ring(rx, h * 0.5, rx, ry, st, hb), 50.0 * sb, 50.0 * sb));
    }

    // P
    {
        let bowl_y0 = h * 0.435;
        let ry = (h - bowl_y0) * 0.5;
        let rx = ry * 0.98;
        let x_str = 195.0 + st * 0.5;
        let stem_c = rect(0.0, 0.0, st, h, false);
        let bowl = rounded_bowl_right(0.0, bowl_y0, h, x_str, rx, st, hb);
        g.insert('P', normalize_glyph(vec![stem_c, bowl[0].clone(), bowl[1].clone()], 74.0 * sb, 44.0 * sb));
    }

    // Q
    {
        let rx = h * 0.5 + ov;
        let ry = h * 0.5 + ov;
        let o_cs = ring(rx, h * 0.5, rx, ry, st, hb);
        let tail = stroke_line((rx + rx * 0.22, h * 0.29), (rx + rx * 0.92, -36.0), dg * 0.88, 0.0);
        g.insert('Q', normalize_glyph(vec![o_cs[0].clone(), o_cs[1].clone(), tail], 50.0 * sb, 44.0 * sb));
    }

    // R
    {
        let bowl_y0 = h * 0.435;
        let ry = (h - bowl_y0) * 0.5;
        let rx = ry * 0.96;
        let x_str = 198.0 + st * 0.5;
        let stem_c = rect(0.0, 0.0, st, h, false);
        let bowl = rounded_bowl_right(0.0, bowl_y0, h, x_str, rx, st, hb);
        let leg_x0 = x_str + rx * 0.14 - dg * 0.35;
        let leg_x1 = x_str + rx * 0.96;
        let leg = stroke_diag_hcut((leg_x0, bowl_y0 + hb * 0.45), (leg_x1, 0.0), dg * 0.98);
        g.insert('R', normalize_glyph(vec![stem_c, bowl[0].clone(), bowl[1].clone(), leg], 74.0 * sb, 34.0 * sb));
    }

    // S
    {
        let half_t = 228.0 + st * 0.25;
        let half_b = 248.0 + st * 0.25;
        let s_c = build_s_contour(half_b, -ov, h + ov, half_t, half_b, st * 0.98, hb * 0.98);
        g.insert('S', normalize_glyph(vec![s_c], 44.0 * sb, 44.0 * sb));
    }

    // T
    {
        let w = 510.0 + st * 0.45;
        let cx = w * 0.5;
        let outer = poly(
            &[
                (0.0, h), (w, h), (w, h - hb),
                (cx + st * 0.5, h - hb), (cx + st * 0.5, 0.0),
                (cx - st * 0.5, 0.0), (cx - st * 0.5, h - hb),
                (0.0, h - hb),
            ],
            false,
        );
        g.insert('T', normalize_glyph(vec![outer], 20.0 * sb, 20.0 * sb));
    }

    // U
    {
        let w = 480.0 + st * 0.95;
        let r_out = w * 0.5;
        let y_join = r_out;
        let cx = w * 0.5;
        let left_w = rect(0.0, y_join - 4.0, st, h, false);
        let right_w = rect(w - st, y_join - 4.0, w, h, false);
        let bot = arc_stroke(cx, y_join, r_out, r_out + ov, st, hb, 180.0, 360.0);
        g.insert('U', normalize_glyph(vec![left_w, right_w, bot], 70.0 * sb, 70.0 * sb));
    }

    // V
    {
        let w = 580.0 + st * 0.45;
        let cx = w * 0.5;
        let left_d = stroke_diag_hcut((dg * 0.54, h), (cx, -ov), dg);
        let right_d = stroke_diag_hcut((w - dg * 0.54, h), (cx, -ov), dg);
        g.insert('V', normalize_glyph(vec![left_d, right_d], 20.0 * sb, 20.0 * sb));
    }

    // W
    {
        let w = 810.0 + st * 0.70;
        let x0 = dg * 0.52;
        let x4 = w - dg * 0.52;
        let x2 = w * 0.5;
        let x1 = x0 + (x2 - x0) * 0.52;
        let x3 = x4 - (x4 - x2) * 0.52;
        let mid_top_y = h + ov * 0.55;
        let bot_y = -ov;
        let d1 = stroke_diag_hcut((x0, h), (x1, bot_y), dg * 0.92);
        let d2 = stroke_diag_hcut((x1, bot_y), (x2, mid_top_y), dg * 0.90);
        let d3 = stroke_diag_hcut((x2, mid_top_y), (x3, bot_y), dg * 0.90);
        let d4 = stroke_diag_hcut((x3, bot_y), (x4, h), dg * 0.92);
        g.insert('W', normalize_glyph(vec![d1, d2, d3, d4], 18.0 * sb, 18.0 * sb));
    }

    // X
    {
        let w = 528.0 + st * 0.55;
        let d1 = stroke_diag_hcut((dg * 0.56, h), (w - dg * 0.56, 0.0), dg);
        let d2 = stroke_diag_hcut((w - dg * 0.56, h), (dg * 0.56, 0.0), dg);
        g.insert('X', normalize_glyph(vec![d1, d2], 24.0 * sb, 24.0 * sb));
    }

    // Y
    {
        let w = 528.0 + st * 0.45;
        let cx = w * 0.5;
        let meet_y = h * 0.435;
        let d1 = stroke_diag_hcut((dg * 0.54, h), (cx, meet_y - 12.0), dg);
        let d2 = stroke_diag_hcut((w - dg * 0.54, h), (cx, meet_y - 12.0), dg);
        let stem_c = rect(cx - st * 0.5, 0.0, cx + st * 0.5, meet_y + 10.0, false);
        g.insert('Y', normalize_glyph(vec![d1, d2, stem_c], 20.0 * sb, 20.0 * sb));
    }

    // Z
    {
        let w = 486.0 + st * 0.40;
        let top_b = rect(0.0, h - hb, w, h, false);
        let bot_b = rect(0.0, 0.0, w, hb, false);
        let diag = stroke_diag_hcut((w - dg * 0.62, h - hb * 0.15), (dg * 0.62, hb * 0.15), dg * 0.96);
        g.insert('Z', normalize_glyph(vec![top_b, bot_b, diag], 42.0 * sb, 42.0 * sb));
    }

    g
}
