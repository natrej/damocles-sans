//! Lowercase geometric sans glyph builders (a-z) for Damocles Sans (v0.100 parity).

use std::collections::BTreeMap;

use crate::geometry::{
    arc_stroke, ellipse, normalize_glyph, rect, ring, stroke_diag_hcut, GlyphContours, GlyphDef,
};
use crate::glyphs_upper::build_s_contour;
use crate::metrics::{ASCENDER, DESCENDER, SMALL_OVERSHOOT, WeightSpec, X_HEIGHT};

pub fn build_lower(spec: &WeightSpec) -> BTreeMap<char, GlyphDef> {
    let xh = X_HEIGHT as f64;
    let asc = ASCENDER as f64;
    let desc = DESCENDER as f64;
    let ov = SMALL_OVERSHOOT;
    let st = spec.l_stem;
    let hb = spec.l_hbar;
    let dg = spec.l_diag;
    let sb = spec.sb_scale;

    let rx_o = xh * 0.505 + ov * 0.7;
    let ry_o = xh * 0.5 + ov;
    let cy_o = xh * 0.5;

    let arch_right = |x0: f64, width: f64, arch_top: f64, right_y_bot: f64| -> GlyphContours {
        let r_out = (width * 0.50).max(40.0);
        let cx = x0 + width - r_out;
        let y_join = arch_top - r_out * 0.90;
        let arch = arc_stroke(cx, y_join, r_out, r_out * 0.92 + ov, st, hb, 0.0, 180.0);
        let right_leg = rect(x0 + width - st, right_y_bot, x0 + width, y_join + 4.0, false);
        vec![arch, right_leg]
    };

    let mut g = BTreeMap::new();

    // a
    {
        let mut cs = ring(rx_o, cy_o, rx_o, ry_o, st, hb);
        cs.push(rect(rx_o * 2.0 - st, 0.0, rx_o * 2.0, xh, false));
        g.insert('a', normalize_glyph(cs, 52.0 * sb, 64.0 * sb));
    }
    // b
    {
        let mut cs = ring(rx_o, cy_o, rx_o, ry_o, st, hb);
        cs.push(rect(0.0, 0.0, st, asc, false));
        g.insert('b', normalize_glyph(cs, 64.0 * sb, 52.0 * sb));
    }
    // c
    {
        let c = arc_stroke(rx_o, cy_o, rx_o, ry_o, st, hb, 46.0, 314.0);
        g.insert('c', normalize_glyph(vec![c], 48.0 * sb, 34.0 * sb));
    }
    // d
    {
        let mut cs = ring(rx_o, cy_o, rx_o, ry_o, st, hb);
        cs.push(rect(rx_o * 2.0 - st, 0.0, rx_o * 2.0, asc, false));
        g.insert('d', normalize_glyph(cs, 52.0 * sb, 64.0 * sb));
    }
    // e
    {
        let c = arc_stroke(rx_o, cy_o, rx_o, ry_o, st, hb, 0.0, 326.0);
        let bar_y0 = cy_o - hb * 0.16;
        let bar_y1 = bar_y0 + hb * 0.90;
        let bar = rect(st * 0.65, bar_y0, rx_o * 2.0 - 2.0, bar_y1, false);
        g.insert('e', normalize_glyph(vec![c, bar], 48.0 * sb, 44.0 * sb));
    }
    // f
    {
        let r = 108.0 + st * 0.25;
        let y_join = asc - r - 6.0;
        let stem_c = rect(0.0, 0.0, st, y_join + 4.0, false);
        let hook = arc_stroke(r, y_join, r, r + ov * 0.6, st, hb, 76.0, 180.0);
        let bar = rect(-54.0, xh - hb, r + 44.0, xh, false);
        g.insert('f', normalize_glyph(vec![stem_c, hook, bar], 28.0 * sb, 22.0 * sb));
    }
    // g
    {
        let mut cs = ring(rx_o, cy_o, rx_o, ry_o, st, hb);
        let right_x = rx_o * 2.0;
        cs.push(rect(right_x - st, 0.0, right_x, xh, false));
        let r_h = rx_o * 0.94;
        let y_join = desc + r_h + 18.0;
        cs.push(rect(right_x - st, y_join - 4.0, right_x, 12.0, false));
        cs.push(arc_stroke(right_x - r_h, y_join, r_h, r_h + ov, st, hb, 204.0, 360.0));
        g.insert('g', normalize_glyph(cs, 52.0 * sb, 62.0 * sb));
    }
    // h
    {
        let w = 342.0 + st * 1.1;
        let mut cs = vec![rect(0.0, 0.0, st, asc, false)];
        cs.extend(arch_right(0.0, w, xh, 0.0));
        g.insert('h', normalize_glyph(cs, 64.0 * sb, 60.0 * sb));
    }
    // i
    {
        let stem_c = rect(0.0, 0.0, st, xh, false);
        let dot_r = st * 0.60;
        let dot = ellipse(st * 0.5, xh + 118.0 + dot_r * 0.35, dot_r, dot_r, false);
        g.insert('i', normalize_glyph(vec![stem_c, dot], 66.0 * sb, 66.0 * sb));
    }
    // j
    {
        let r = 108.0 + st * 0.30;
        let y_join = desc + r + 8.0;
        let stem_c = rect(r - st, y_join - 4.0, r, xh, false);
        let hook = arc_stroke(0.0, y_join, r, r + ov * 0.5, st, hb, 250.0, 360.0);
        let dot_r = st * 0.60;
        let dot = ellipse(r - st * 0.5, xh + 118.0 + dot_r * 0.35, dot_r, dot_r, false);
        g.insert('j', normalize_glyph(vec![stem_c, hook, dot], 22.0 * sb, 66.0 * sb));
    }
    // k
    {
        let w = 342.0 + st * 0.65;
        let stem_c = rect(0.0, 0.0, st, asc, false);
        let meet_y = xh * 0.44;
        let arm = stroke_diag_hcut((st * 0.85, meet_y), (w - dg * 0.56, xh), dg);
        let lx0 = st * 0.85 + (w - dg * 0.56 - st * 0.85) * 0.28;
        let ly0 = meet_y + (xh - meet_y) * 0.28;
        let leg = stroke_diag_hcut((lx0, ly0), (w - dg * 0.50 + 16.0, 0.0), dg);
        g.insert('k', normalize_glyph(vec![stem_c, arm, leg], 64.0 * sb, 28.0 * sb));
    }
    // l
    g.insert('l', normalize_glyph(vec![rect(0.0, 0.0, st, asc, false)], 66.0 * sb, 66.0 * sb));
    // m
    {
        let bay = 290.0 + st * 0.85;
        let mut cs = vec![rect(0.0, 0.0, st, xh, false)];
        cs.extend(arch_right(0.0, bay, xh, 0.0));
        cs.extend(arch_right(bay - st, bay, xh, 0.0));
        g.insert('m', normalize_glyph(cs, 64.0 * sb, 60.0 * sb));
    }
    // n
    {
        let w = 342.0 + st * 1.1;
        let mut cs = vec![rect(0.0, 0.0, st, xh, false)];
        cs.extend(arch_right(0.0, w, xh, 0.0));
        g.insert('n', normalize_glyph(cs, 64.0 * sb, 60.0 * sb));
    }
    // o
    g.insert('o', normalize_glyph(ring(rx_o, cy_o, rx_o, ry_o, st, hb), 48.0 * sb, 48.0 * sb));
    // p
    {
        let mut cs = ring(rx_o, cy_o, rx_o, ry_o, st, hb);
        cs.push(rect(0.0, desc, st, xh, false));
        g.insert('p', normalize_glyph(cs, 64.0 * sb, 52.0 * sb));
    }
    // q
    {
        let mut cs = ring(rx_o, cy_o, rx_o, ry_o, st, hb);
        cs.push(rect(rx_o * 2.0 - st, desc, rx_o * 2.0, xh, false));
        g.insert('q', normalize_glyph(cs, 52.0 * sb, 64.0 * sb));
    }
    // r
    {
        let stem_c = rect(0.0, 0.0, st, xh, false);
        let r = 165.0 + st * 0.35;
        let y_join = xh - r * 0.96;
        let shoulder = arc_stroke(r, y_join, r, r * 0.96 + ov, st, hb, 62.0, 180.0);
        g.insert('r', normalize_glyph(vec![stem_c, shoulder], 64.0 * sb, 22.0 * sb));
    }
    // s
    {
        let half_t = 168.0 + st * 0.25;
        let half_b = 186.0 + st * 0.25;
        let s_c = build_s_contour(half_b, -ov, xh + ov, half_t, half_b, st * 0.97, hb * 0.97);
        g.insert('s', normalize_glyph(vec![s_c], 40.0 * sb, 40.0 * sb));
    }
    // t
    {
        let stem_c = rect(64.0, 0.0, 64.0 + st, asc - 86.0, false);
        let bar = rect(0.0, xh - hb, 64.0 + st + 76.0, xh, false);
        g.insert('t', normalize_glyph(vec![stem_c, bar], 18.0 * sb, 22.0 * sb));
    }
    // u
    {
        let w = 342.0 + st * 1.1;
        let r_out = w * 0.50;
        let cx = r_out;
        let y_join = r_out * 0.90;
        let left_w = rect(0.0, y_join - 4.0, st, xh, false);
        let right_w = rect(w - st, 0.0, w, xh, false);
        let bot = arc_stroke(cx, y_join, r_out, r_out * 0.92 + ov, st, hb, 180.0, 360.0);
        g.insert('u', normalize_glyph(vec![left_w, right_w, bot], 60.0 * sb, 64.0 * sb));
    }
    // v
    {
        let w = 408.0 + st * 0.45;
        let cx = w * 0.5;
        let d1 = stroke_diag_hcut((dg * 0.54, xh), (cx, -ov), dg);
        let d2 = stroke_diag_hcut((w - dg * 0.54, xh), (cx, -ov), dg);
        g.insert('v', normalize_glyph(vec![d1, d2], 18.0 * sb, 18.0 * sb));
    }
    // w
    {
        let w = 590.0 + st * 0.65;
        let x0 = dg * 0.52;
        let x4 = w - dg * 0.52;
        let x2 = w * 0.5;
        let x1 = x0 + (x2 - x0) * 0.52;
        let x3 = x4 - (x4 - x2) * 0.52;
        let mid_y = xh + ov * 0.45;
        let d1 = stroke_diag_hcut((x0, xh), (x1, -ov), dg * 0.92);
        let d2 = stroke_diag_hcut((x1, -ov), (x2, mid_y), dg * 0.90);
        let d3 = stroke_diag_hcut((x2, mid_y), (x3, -ov), dg * 0.90);
        let d4 = stroke_diag_hcut((x3, -ov), (x4, xh), dg * 0.92);
        g.insert('w', normalize_glyph(vec![d1, d2, d3, d4], 16.0 * sb, 16.0 * sb));
    }
    // x
    {
        let w = 388.0 + st * 0.55;
        let d1 = stroke_diag_hcut((dg * 0.54, xh), (w - dg * 0.54, 0.0), dg);
        let d2 = stroke_diag_hcut((w - dg * 0.54, xh), (dg * 0.54, 0.0), dg);
        g.insert('x', normalize_glyph(vec![d1, d2], 22.0 * sb, 22.0 * sb));
    }
    // y
    {
        let w = 408.0 + st * 0.45;
        let cx = w * 0.5;
        let d1 = stroke_diag_hcut((dg * 0.54, xh), (cx, 12.0), dg);
        let d2 = stroke_diag_hcut((w - dg * 0.54, xh), (cx - dg * 0.14, 12.0), dg);
        let tail = stroke_diag_hcut((cx, 26.0), (cx - (cx * 0.44), desc), dg * 0.98);
        g.insert('y', normalize_glyph(vec![d1, d2, tail], 18.0 * sb, 18.0 * sb));
    }
    // z
    {
        let w = 368.0 + st * 0.40;
        let top_b = rect(0.0, xh - hb, w, xh, false);
        let bot_b = rect(0.0, 0.0, w, hb, false);
        let diag = stroke_diag_hcut((w - dg * 0.62, xh - hb * 0.12), (dg * 0.62, hb * 0.12), dg * 0.96);
        g.insert('z', normalize_glyph(vec![top_b, bot_b, diag], 36.0 * sb, 36.0 * sb));
    }

    g
}
