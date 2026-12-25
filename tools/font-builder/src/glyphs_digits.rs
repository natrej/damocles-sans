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
    // 8
    {
        let rt = 166.0 + st * 0.28;
        let rb = 198.0 + st * 0.28;
        let cx = rb;
        let top_cy = h + ov - rt;
        let bot_cy = rb - ov;
        let top_r = ring(cx, top_cy, rt, rt, st * 0.94, hb * 0.94);
        let bot_r = ring(cx, bot_cy, rb, rb, st * 0.98, hb * 0.98);
        g.insert(
            '8',
            normalize_glyph(
                vec![top_r[0].clone(), bot_r[0].clone(), top_r[1].clone(), bot_r[1].clone()],
                46.0 * sb,
                46.0 * sb,
            ),
        );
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
