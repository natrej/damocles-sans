//! Geometric lining digits (0-9) for Damocles Sans (v0.100 parity).

use std::collections::BTreeMap;

use crate::geometry::{arc_stroke, normalize_glyph, poly, rect, ring, stroke_diag_hcut, GlyphDef};
use crate::metrics::{CAP_HEIGHT, OVERSHOOT, WeightSpec};

pub fn build_digits(spec: &WeightSpec) -> BTreeMap<char, GlyphDef> {
    let h = CAP_HEIGHT as f64;
    let ov = OVERSHOOT;
    let st = spec.stem;
    let hb = spec.hbar;
    let dg = spec.diag;
    let sb = spec.sb_scale;

    let mut g = BTreeMap::new();

    // 0
    {
        let rx0 = 250.0 + st * 0.25;
        let ry0 = h * 0.5 + ov;
        g.insert('0', normalize_glyph(ring(rx0, h * 0.5, rx0, ry0, st, hb), 54.0 * sb, 54.0 * sb));
    }
    // 1
    {
        let stem_c = rect(116.0, 0.0, 116.0 + st, h, false);
        let nose = poly(&[(0.0, h - hb), (0.0, h), (116.0 + st, h), (116.0 + st, h - hb)], false);
        g.insert('1', normalize_glyph(vec![stem_c, nose], 50.0 * sb, 98.0 * sb));
    }
    // 2
    {
        let r = 185.0 + st * 0.35;
        let cx = r + 14.0;
        let cy = h + ov - r;
        let arch = arc_stroke(cx, cy, r, r, st, hb, -28.0, 174.0);
        let a_r = (-28.0_f64).to_radians();
        let px = cx + (r - st * 0.50) * a_r.cos();
        let py = cy + (r - hb * 0.50) * a_r.sin();
        let diag = stroke_diag_hcut((px, py), (dg * 0.58, hb * 0.25), dg * 0.96);
        let foot = rect(0.0, 0.0, cx + r, hb, false);
        g.insert('2', normalize_glyph(vec![arch, diag, foot], 42.0 * sb, 44.0 * sb));
    }
    // 3
    {
        let rt = 168.0 + st * 0.30;
        let rb = 192.0 + st * 0.30;
        let cx = rt.max(rb);
        let top_cy = h + ov - rt;
        let bot_cy = rb - ov;
        let top_a = arc_stroke(cx, top_cy, rt, rt, st, hb, -98.0, 152.0);
        let bot_a = arc_stroke(cx, bot_cy, rb, rb, st, hb, -158.0, 98.0);
        g.insert('3', normalize_glyph(vec![top_a, bot_a], 42.0 * sb, 46.0 * sb));
    }
    // 4
    {
        let w = 456.0 + st * 0.55;
        let bar_y = 185.0;
        let stem_x = w - st - 78.0;
        let stem_c = rect(stem_x, 0.0, stem_x + st, h + ov, false);
        let diag = stroke_diag_hcut((stem_x + st * 0.55, h + ov), (dg * 0.56, bar_y + hb * 0.25), dg * 0.96);
        let bar = rect(0.0, bar_y, w, bar_y + hb, false);
        g.insert('4', normalize_glyph(vec![stem_c, diag, bar], 34.0 * sb, 34.0 * sb));
    }
    // 5
    {
        let rb = 205.0 + st * 0.32;
        let cx = rb;
        let bot_cy = rb - ov;
        let belly = arc_stroke(cx, bot_cy, rb, rb, st, hb, -158.0, 128.0);
        let top_b = rect(58.0, h - hb, cx + rb - 28.0, h, false);
        let left_s = rect(58.0, bot_cy + rb * 0.42, 58.0 + st, h, false);
        g.insert('5', normalize_glyph(vec![top_b, left_s, belly], 42.0 * sb, 46.0 * sb));
    }
    // 6
    {
        let rb = 212.0 + st * 0.32;
        let cx = rb;
        let cy = rb - ov;
        let mut cs = ring(cx, cy, rb, rb, st, hb);
        let spine = stroke_diag_hcut((cx - rb + dg * 0.52, cy + rb * 0.20), (cx + rb * 0.34, h), dg * 0.95);
        cs.push(spine);
        g.insert('6', normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }
    // 7
    {
        let w = 418.0 + st * 0.40;
        let top_b = rect(0.0, h - hb, w, h, false);
        let diag = stroke_diag_hcut((w - dg * 0.55, h - hb * 0.2), (dg * 1.15, 0.0), dg * 0.98);
        g.insert('7', normalize_glyph(vec![top_b, diag], 36.0 * sb, 36.0 * sb));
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
    // 9
    {
        let rt = 212.0 + st * 0.32;
        let cx = rt;
        let cy = h + ov - rt;
        let mut cs = ring(cx, cy, rt, rt, st, hb);
        let spine = stroke_diag_hcut((cx + rt - dg * 0.52, cy - rt * 0.20), (cx - rt * 0.34, 0.0), dg * 0.95);
        cs.push(spine);
        g.insert('9', normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }

    g
}
