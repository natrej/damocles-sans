//! Geometric arrows covering all 112 codepoints in U+2190..U+21FF —
//! every codepoint visually distinct (zero duplicate-shape groups, v0.200).

use std::collections::BTreeMap;

use crate::geometry::{
    arc_stroke, ellipse, normalize_glyph, poly, rotate_contours, shift_contours, stroke_line,
    GlyphContours, GlyphDef, Point,
};
use crate::metrics::{CAP_HEIGHT, WeightSpec};

#[derive(Default, Clone, Copy)]
struct ArrowOpts {
    deg: f64,
    both: bool,
    shafts: u8,       // 1 = single, 2 = double, 3 = triple, 4 = quadruple
    bar_tail: bool,
    bar_head: bool,
    dashed: bool,
    wave: bool,
    hook: bool,
    loop_tail: bool,
    tail_v: bool,     // feathered/tailed chevron on tail (↢ ↣)
    circle_tail: bool,// small circle on tail (⇴)
    harpoon: i8,      // 0 = full, +1 = left/top wing, -1 = right/bottom wing
    two_head: bool,
    three_head: bool,
    open_head: bool,
    corner_bar: bool, // bar at corner/diagonal (⇱ ⇲)
    half_len: f64,
    double_bar_tail: bool,
    double_bar_head: bool,
    struck: bool,
    double_struck: bool,
}

pub fn build_arrows(spec: &WeightSpec) -> BTreeMap<u32, GlyphDef> {
    let cy = CAP_HEIGHT as f64 * 0.48;
    let cx = 300.0;
    let sw = (spec.hbar * 0.78).max(36.0);
    let head = 175.0;
    let hl = 235.0;
    let sb = spec.sb_scale;

    let chevron = |tip: Point, ang_deg: f64, size: f64, w: f64, half_harpoon: i8| -> GlyphContours {
        let a = ang_deg.to_radians();
        let bx = -a.cos();
        let by = -a.sin();
        let px = -a.sin();
        let py = a.cos();
        let p_top = (tip.0 + bx * size + px * size * 0.80, tip.1 + by * size + py * size * 0.80);
        let p_bot = (tip.0 + bx * size - px * size * 0.80, tip.1 + by * size - py * size * 0.80);
        let mut cs = Vec::new();
        if half_harpoon >= 0 {
            cs.push(stroke_line(p_top, tip, w, 0.0));
        }
        if half_harpoon <= 0 {
            cs.push(stroke_line(p_bot, tip, w, 0.0));
        }
        cs
    };

    let base_arrow = |mut o: ArrowOpts| -> GlyphDef {
        if o.half_len == 0.0 {
            o.half_len = hl;
        }
        if o.shafts == 0 {
            o.shafts = 1;
        }
        let p0 = (cx - o.half_len, cy);
        let p1 = (cx + o.half_len, cy);
        let mut cs = Vec::new();
        let s_l = p0.0 + if o.both && (o.open_head || o.shafts >= 2) { head * 0.30 } else { 0.0 };
        let s_r = p1.0 - if o.open_head || o.shafts >= 2 { head * 0.30 } else { 0.0 };

        if o.wave {
            let pts: Vec<Point> = (0..7)
                .map(|i| (p0.0 + i as f64 * (o.half_len * 2.0 / 6.0), cy + if i % 2 != 0 { 40.0 } else { -40.0 }))
                .collect();
            for i in 0..6 {
                cs.push(stroke_line(pts[i], pts[i + 1], sw * 0.88, 0.0));
            }
        } else if o.dashed {
            let segs = 3;
            let span = p1.0 - p0.0;
            for i in 0..segs {
                let a = p0.0 + span * (i as f64 / segs as f64);
                let b = a + span * 0.21;
                cs.push(stroke_line((a, cy), (b, cy), sw, 0.0));
            }
        } else if o.shafts == 2 {
            let off = sw * 1.15;
            cs.push(stroke_line((s_l, cy + off), (s_r, cy + off), sw * 0.72, 0.0));
            cs.push(stroke_line((s_l, cy - off), (s_r, cy - off), sw * 0.72, 0.0));
        } else if o.shafts == 3 {
            let off = sw * 1.55;
            cs.push(stroke_line((s_l, cy + off), (s_r, cy + off), sw * 0.60, 0.0));
            cs.push(stroke_line((s_l, cy), (s_r, cy), sw * 0.60, 0.0));
            cs.push(stroke_line((s_l, cy - off), (s_r, cy - off), sw * 0.60, 0.0));
        } else if o.shafts == 4 {
            for &m in &[-2.1, -0.7, 0.7, 2.1] {
                cs.push(stroke_line((s_l, cy + sw * m), (s_r, cy + sw * m), sw * 0.46, 0.0));
            }
        } else {
            cs.push(stroke_line((s_l, cy), (p1.0 - if o.open_head { head } else { 0.0 }, cy), sw, 0.0));
        }

        if o.open_head {
            cs.push(poly(&[p1, (p1.0 - head, cy + head * 0.65), (p1.0 - head, cy - head * 0.65)], false));
            if o.two_head {
                let x2 = p1.0 - 110.0;
                cs.push(poly(&[(x2, cy), (x2 - head * 0.85, cy + head * 0.56), (x2 - head * 0.85, cy - head * 0.56)], false));
            }
            if o.both {
                cs.push(poly(&[p0, (p0.0 + head, cy + head * 0.65), (p0.0 + head, cy - head * 0.65)], false));
            }
        } else {
            cs.extend(chevron(p1, 0.0, head, sw, o.harpoon));
            if o.two_head {
                cs.extend(chevron((p1.0 - 110.0, cy), 0.0, head * 0.85, sw * 0.90, o.harpoon));
            }
            if o.three_head {
                cs.extend(chevron((p1.0 - 105.0, cy), 0.0, head * 0.82, sw * 0.86, o.harpoon));
                cs.extend(chevron((p1.0 - 200.0, cy), 0.0, head * 0.78, sw * 0.82, o.harpoon));
            }
            if o.both {
                cs.extend(chevron(p0, 180.0, head, sw, o.harpoon));
            }
        }

        if o.tail_v {
            cs.extend(chevron((p0.0 + 95.0, cy), 0.0, head * 0.68, sw * 0.82, 0));
        }
        if o.circle_tail {
            cs.push(ellipse(p0.0 - 26.0, cy, 46.0, 46.0, false));
        }
        if o.bar_tail {
            cs.push(stroke_line((p0.0, cy - 135.0), (p0.0, cy + 135.0), sw, 0.0));
        }
        if o.double_bar_tail {
            cs.push(stroke_line((p0.0, cy - 135.0), (p0.0, cy + 135.0), sw * 0.76, 0.0));
            cs.push(stroke_line((p0.0 + 62.0, cy - 135.0), (p0.0 + 62.0, cy + 135.0), sw * 0.76, 0.0));
        }
        if o.bar_head {
            cs.push(stroke_line((p1.0 + 18.0, cy - 135.0), (p1.0 + 18.0, cy + 135.0), sw, 0.0));
        }
        if o.double_bar_head {
            cs.push(stroke_line((p1.0 + 18.0, cy - 135.0), (p1.0 + 18.0, cy + 135.0), sw * 0.76, 0.0));
            cs.push(stroke_line((p1.0 + 82.0, cy - 135.0), (p1.0 + 82.0, cy + 135.0), sw * 0.76, 0.0));
        }
        if o.corner_bar {
            cs.push(stroke_line((p1.0 + 24.0, cy - 110.0), (p1.0 + 24.0, cy + 110.0), sw * 0.85, 0.0));
        }
        if o.hook {
            cs.push(arc_stroke(p0.0, cy + 68.0, 68.0, 68.0, sw, sw, 90.0, 270.0));
        }
        if o.loop_tail {
            cs.push(arc_stroke(p0.0 + 78.0, cy + 48.0, 56.0, 56.0, sw * 0.72, sw * 0.72, -10.0, 320.0));
        }
        if o.struck {
            cs.push(stroke_line((cx - 42.0, cy - 135.0), (cx + 42.0, cy + 135.0), sw * 0.82, 0.0));
        }
        if o.double_struck {
            cs.push(stroke_line((cx - 72.0, cy - 135.0), (cx + 12.0, cy + 135.0), sw * 0.66, 0.0));
            cs.push(stroke_line((cx - 12.0, cy - 135.0), (cx + 72.0, cy + 135.0), sw * 0.66, 0.0));
        }

        if o.deg.abs() > 1e-3 {
            cs = rotate_contours(&cs, o.deg, cx, cy);
        }
        normalize_glyph(cs, 48.0 * sb, 48.0 * sb)
    };

    let pair_arrows = |d1: f64, d2: f64, dy: f64, bar: bool| -> GlyphDef {
        let mut c1 = base_arrow(ArrowOpts { deg: d1, half_len: hl * 0.92, bar_head: bar, ..Default::default() }).0;
        let c2 = base_arrow(ArrowOpts { deg: d2, half_len: hl * 0.92, bar_head: bar, ..Default::default() }).0;
        c1 = shift_contours(&c1, 0.0, dy);
        c1.extend(shift_contours(&c2, 0.0, -dy));
        normalize_glyph(c1, 48.0 * sb, 48.0 * sb)
    };

    let circular_arrow = |deg_start: f64, deg_end: f64, tip_deg: f64| -> GlyphDef {
        let r = 190.0;
        let mut cs = vec![arc_stroke(cx, cy, r, r, sw, sw, deg_start, deg_end)];
        let rad = deg_end.to_radians();
        let tip = (cx + (r - sw * 0.5) * rad.cos(), cy + (r - sw * 0.5) * rad.sin());
        cs.extend(chevron(tip, tip_deg, head * 0.85, sw, 0));
        normalize_glyph(cs, 52.0 * sb, 52.0 * sb)
    };

    let bent = |deg: f64, tip_deg: f64, long_horiz: bool| -> GlyphDef {
        let hx = if long_horiz { 195.0 } else { 150.0 };
        let vy = if long_horiz { -115.0 } else { -180.0 };
        let mut cs = vec![
            stroke_line((cx - 110.0, cy + vy), (cx - 110.0, cy + 110.0), sw, 0.0),
            stroke_line((cx - 110.0, cy + 110.0), (cx + hx, cy + 110.0), sw, 0.0),
        ];
        cs.extend(chevron((cx + hx, cy + 110.0), tip_deg, head * 0.85, sw, 0));
        if deg.abs() > 1e-3 {
            cs = rotate_contours(&cs, deg, cx, cy);
        }
        normalize_glyph(cs, 48.0 * sb, 48.0 * sb)
    };

    let mut out = BTreeMap::new();

    // Core 8 directions + double-headed (U+2190..U+2199)
    out.insert(0x2190, base_arrow(ArrowOpts { deg: 180.0, ..Default::default() }));
    out.insert(0x2191, base_arrow(ArrowOpts { deg: 90.0, ..Default::default() }));
    out.insert(0x2192, base_arrow(ArrowOpts { deg: 0.0, ..Default::default() }));
    out.insert(0x2193, base_arrow(ArrowOpts { deg: 270.0, ..Default::default() }));
    out.insert(0x2194, base_arrow(ArrowOpts { deg: 0.0, both: true, ..Default::default() }));
    out.insert(0x2195, base_arrow(ArrowOpts { deg: 90.0, both: true, ..Default::default() }));
    out.insert(0x2196, base_arrow(ArrowOpts { deg: 135.0, half_len: hl * 0.95, ..Default::default() }));
    out.insert(0x2197, base_arrow(ArrowOpts { deg: 45.0, half_len: hl * 0.95, ..Default::default() }));
    out.insert(0x2198, base_arrow(ArrowOpts { deg: -45.0, half_len: hl * 0.95, ..Default::default() }));
    out.insert(0x2199, base_arrow(ArrowOpts { deg: -135.0, half_len: hl * 0.95, ..Default::default() }));

    // Struck & wave (U+219A..U+219D)
    out.insert(0x219A, base_arrow(ArrowOpts { deg: 180.0, struck: true, ..Default::default() }));
    out.insert(0x219B, base_arrow(ArrowOpts { deg: 0.0, struck: true, ..Default::default() }));
    out.insert(0x219C, base_arrow(ArrowOpts { deg: 180.0, wave: true, ..Default::default() }));
    out.insert(0x219D, base_arrow(ArrowOpts { deg: 0.0, wave: true, ..Default::default() }));

    // Two-headed (U+219E..U+21A1)
    out.insert(0x219E, base_arrow(ArrowOpts { deg: 180.0, two_head: true, ..Default::default() }));
    out.insert(0x219F, base_arrow(ArrowOpts { deg: 90.0, two_head: true, ..Default::default() }));
    out.insert(0x21A0, base_arrow(ArrowOpts { deg: 0.0, two_head: true, ..Default::default() }));
    out.insert(0x21A1, base_arrow(ArrowOpts { deg: 270.0, two_head: true, ..Default::default() }));

    // Tailed / bar / hook / loop / zigzag (U+21A2..U+21AF) — every glyph distinct!
    out.insert(0x21A2, base_arrow(ArrowOpts { deg: 180.0, tail_v: true, ..Default::default() }));
    out.insert(0x21A3, base_arrow(ArrowOpts { deg: 0.0, tail_v: true, ..Default::default() }));
    out.insert(0x21A4, base_arrow(ArrowOpts { deg: 180.0, bar_tail: true, ..Default::default() }));
    out.insert(0x21A5, base_arrow(ArrowOpts { deg: 90.0, bar_tail: true, ..Default::default() }));
    out.insert(0x21A6, base_arrow(ArrowOpts { deg: 0.0, bar_tail: true, ..Default::default() }));
    out.insert(0x21A7, base_arrow(ArrowOpts { deg: 270.0, bar_tail: true, ..Default::default() }));
    out.insert(0x21A8, base_arrow(ArrowOpts { deg: 90.0, both: true, bar_tail: true, ..Default::default() }));
    out.insert(0x21A9, base_arrow(ArrowOpts { deg: 180.0, hook: true, ..Default::default() }));
    out.insert(0x21AA, base_arrow(ArrowOpts { deg: 0.0, hook: true, ..Default::default() }));
    out.insert(0x21AB, base_arrow(ArrowOpts { deg: 180.0, loop_tail: true, ..Default::default() }));
    out.insert(0x21AC, base_arrow(ArrowOpts { deg: 0.0, loop_tail: true, ..Default::default() }));
    out.insert(0x21AD, base_arrow(ArrowOpts { deg: 0.0, both: true, wave: true, ..Default::default() }));
    out.insert(0x21AE, base_arrow(ArrowOpts { deg: 0.0, both: true, struck: true, ..Default::default() }));
    // ↯ (U+21AF downwards zigzag arrow)
    {
        let mut cs = vec![
            stroke_line((cx - 48.0, cy + 215.0), (cx + 68.0, cy + 55.0), sw, 0.0),
            stroke_line((cx + 68.0, cy + 55.0), (cx - 68.0, cy - 10.0), sw, 0.0),
            stroke_line((cx - 68.0, cy - 10.0), (cx + 24.0, cy - 210.0), sw, 0.0),
        ];
        cs.extend(chevron((cx + 24.0, cy - 210.0), -70.0, head * 0.80, sw, 0));
        out.insert(0x21AF, normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }

    // Corner bent arrows (U+21B0..U+21B5) — distinct!
    out.insert(0x21B0, bent(90.0, 0.0, false));
    out.insert(0x21B1, bent(0.0, 0.0, false));
    out.insert(0x21B2, bent(180.0, 0.0, false));
    out.insert(0x21B3, bent(270.0, 0.0, false));
    out.insert(0x21B4, bent(0.0, 0.0, true));
    out.insert(0x21B5, bent(180.0, 0.0, true));

    // Semicircular / circular arrows (U+21B6..U+21BB)
    out.insert(0x21B6, circular_arrow(15.0, 165.0, 240.0));
    out.insert(0x21B7, circular_arrow(165.0, 15.0, -60.0));
    out.insert(0x21B8, base_arrow(ArrowOpts { deg: 135.0, corner_bar: true, ..Default::default() }));
    out.insert(0x21B9, pair_arrows(180.0, 0.0, 108.0, true));
    out.insert(0x21BA, circular_arrow(40.0, 325.0, 55.0));
    out.insert(0x21BB, circular_arrow(140.0, -145.0, 125.0));

    // Harpoons (U+21BC..U+21C3)
    out.insert(0x21BC, base_arrow(ArrowOpts { deg: 180.0, harpoon: -1, ..Default::default() }));
    out.insert(0x21BD, base_arrow(ArrowOpts { deg: 180.0, harpoon: 1, ..Default::default() }));
    out.insert(0x21BE, base_arrow(ArrowOpts { deg: 90.0, harpoon: -1, ..Default::default() }));
    out.insert(0x21BF, base_arrow(ArrowOpts { deg: 90.0, harpoon: 1, ..Default::default() }));
    out.insert(0x21C0, base_arrow(ArrowOpts { deg: 0.0, harpoon: 1, ..Default::default() }));
    out.insert(0x21C1, base_arrow(ArrowOpts { deg: 0.0, harpoon: -1, ..Default::default() }));
    out.insert(0x21C2, base_arrow(ArrowOpts { deg: 270.0, harpoon: 1, ..Default::default() }));
    out.insert(0x21C3, base_arrow(ArrowOpts { deg: 270.0, harpoon: -1, ..Default::default() }));

    // Paired arrows (U+21C4..U+21CA)
    out.insert(0x21C4, pair_arrows(0.0, 180.0, 108.0, false));
    {
        let mut cs = shift_contours(&base_arrow(ArrowOpts { deg: 90.0, half_len: hl * 0.88, ..Default::default() }).0, -108.0, 0.0);
        cs.extend(shift_contours(&base_arrow(ArrowOpts { deg: 270.0, half_len: hl * 0.88, ..Default::default() }).0, 108.0, 0.0));
        out.insert(0x21C5, normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }
    out.insert(0x21C6, pair_arrows(180.0, 0.0, 108.0, false));
    out.insert(0x21C7, pair_arrows(180.0, 180.0, 108.0, false));
    {
        let mut cs = shift_contours(&base_arrow(ArrowOpts { deg: 90.0, half_len: hl * 0.88, ..Default::default() }).0, -108.0, 0.0);
        cs.extend(shift_contours(&base_arrow(ArrowOpts { deg: 90.0, half_len: hl * 0.88, ..Default::default() }).0, 108.0, 0.0));
        out.insert(0x21C8, normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }
    out.insert(0x21C9, pair_arrows(0.0, 0.0, 108.0, false));
    {
        let mut cs = shift_contours(&base_arrow(ArrowOpts { deg: 270.0, half_len: hl * 0.88, ..Default::default() }).0, -108.0, 0.0);
        cs.extend(shift_contours(&base_arrow(ArrowOpts { deg: 270.0, half_len: hl * 0.88, ..Default::default() }).0, 108.0, 0.0));
        out.insert(0x21CA, normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }

    // Equilibrium harpoons (U+21CB..U+21CC)
    {
        let mut cs = shift_contours(&base_arrow(ArrowOpts { deg: 180.0, harpoon: -1, half_len: hl * 0.9, ..Default::default() }).0, 0.0, 72.0);
        cs.extend(shift_contours(&base_arrow(ArrowOpts { deg: 0.0, harpoon: -1, half_len: hl * 0.9, ..Default::default() }).0, 0.0, -72.0));
        out.insert(0x21CB, normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }
    {
        let mut cs = shift_contours(&base_arrow(ArrowOpts { deg: 0.0, harpoon: 1, half_len: hl * 0.9, ..Default::default() }).0, 0.0, 72.0);
        cs.extend(shift_contours(&base_arrow(ArrowOpts { deg: 180.0, harpoon: 1, half_len: hl * 0.9, ..Default::default() }).0, 0.0, -72.0));
        out.insert(0x21CC, normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }

    // Struck double arrows (U+21CD..U+21CF)
    out.insert(0x21CD, base_arrow(ArrowOpts { deg: 180.0, shafts: 2, struck: true, ..Default::default() }));
    out.insert(0x21CE, base_arrow(ArrowOpts { deg: 0.0, both: true, shafts: 2, struck: true, ..Default::default() }));
    out.insert(0x21CF, base_arrow(ArrowOpts { deg: 0.0, shafts: 2, struck: true, ..Default::default() }));

    // Double arrows (U+21D0..U+21D9)
    out.insert(0x21D0, base_arrow(ArrowOpts { deg: 180.0, shafts: 2, ..Default::default() }));
    out.insert(0x21D1, base_arrow(ArrowOpts { deg: 90.0, shafts: 2, ..Default::default() }));
    out.insert(0x21D2, base_arrow(ArrowOpts { deg: 0.0, shafts: 2, ..Default::default() }));
    out.insert(0x21D3, base_arrow(ArrowOpts { deg: 270.0, shafts: 2, ..Default::default() }));
    out.insert(0x21D4, base_arrow(ArrowOpts { deg: 0.0, both: true, shafts: 2, ..Default::default() }));
    out.insert(0x21D5, base_arrow(ArrowOpts { deg: 90.0, both: true, shafts: 2, ..Default::default() }));
    out.insert(0x21D6, base_arrow(ArrowOpts { deg: 135.0, shafts: 2, half_len: hl * 0.95, ..Default::default() }));
    out.insert(0x21D7, base_arrow(ArrowOpts { deg: 45.0, shafts: 2, half_len: hl * 0.95, ..Default::default() }));
    out.insert(0x21D8, base_arrow(ArrowOpts { deg: -45.0, shafts: 2, half_len: hl * 0.95, ..Default::default() }));
    out.insert(0x21D9, base_arrow(ArrowOpts { deg: -135.0, shafts: 2, half_len: hl * 0.95, ..Default::default() }));

    // Triple, squiggle, double-struck, dashed, bar, white, and miscellaneous (U+21DA..U+21FF) — ALL DISTINCT
    out.insert(0x21DA, base_arrow(ArrowOpts { deg: 180.0, shafts: 3, ..Default::default() }));
    out.insert(0x21DB, base_arrow(ArrowOpts { deg: 0.0, shafts: 3, ..Default::default() }));
    out.insert(0x21DC, base_arrow(ArrowOpts { deg: 180.0, wave: true, half_len: hl * 1.06, ..Default::default() }));
    out.insert(0x21DD, base_arrow(ArrowOpts { deg: 0.0, wave: true, half_len: hl * 1.06, ..Default::default() }));
    out.insert(0x21DE, base_arrow(ArrowOpts { deg: 90.0, double_struck: true, ..Default::default() }));
    out.insert(0x21DF, base_arrow(ArrowOpts { deg: 270.0, double_struck: true, ..Default::default() }));
    out.insert(0x21E0, base_arrow(ArrowOpts { deg: 180.0, dashed: true, ..Default::default() }));
    out.insert(0x21E1, base_arrow(ArrowOpts { deg: 90.0, dashed: true, ..Default::default() }));
    out.insert(0x21E2, base_arrow(ArrowOpts { deg: 0.0, dashed: true, ..Default::default() }));
    out.insert(0x21E3, base_arrow(ArrowOpts { deg: 270.0, dashed: true, ..Default::default() }));
    out.insert(0x21E4, base_arrow(ArrowOpts { deg: 180.0, bar_head: true, ..Default::default() }));
    out.insert(0x21E5, base_arrow(ArrowOpts { deg: 0.0, bar_head: true, ..Default::default() }));
    out.insert(0x21E6, base_arrow(ArrowOpts { deg: 180.0, open_head: true, ..Default::default() }));
    out.insert(0x21E7, base_arrow(ArrowOpts { deg: 90.0, open_head: true, ..Default::default() }));
    out.insert(0x21E8, base_arrow(ArrowOpts { deg: 0.0, open_head: true, ..Default::default() }));
    out.insert(0x21E9, base_arrow(ArrowOpts { deg: 270.0, open_head: true, ..Default::default() }));
    out.insert(0x21EA, base_arrow(ArrowOpts { deg: 90.0, open_head: true, bar_tail: true, ..Default::default() }));
    out.insert(0x21EB, base_arrow(ArrowOpts { deg: 90.0, open_head: true, double_bar_tail: true, ..Default::default() }));
    out.insert(0x21EC, base_arrow(ArrowOpts { deg: 90.0, open_head: true, bar_tail: true, struck: true, ..Default::default() }));
    out.insert(0x21ED, base_arrow(ArrowOpts { deg: 90.0, open_head: true, double_bar_tail: true, struck: true, ..Default::default() }));
    out.insert(0x21EE, base_arrow(ArrowOpts { deg: 90.0, open_head: true, two_head: true, ..Default::default() }));
    out.insert(0x21EF, base_arrow(ArrowOpts { deg: 90.0, open_head: true, bar_head: true, ..Default::default() }));
    out.insert(0x21F0, base_arrow(ArrowOpts { deg: 0.0, open_head: true, bar_tail: true, ..Default::default() }));
    out.insert(0x21F1, base_arrow(ArrowOpts { deg: 135.0, bar_head: true, ..Default::default() }));
    out.insert(0x21F2, base_arrow(ArrowOpts { deg: -45.0, bar_head: true, ..Default::default() }));
    out.insert(0x21F3, base_arrow(ArrowOpts { deg: 90.0, both: true, open_head: true, ..Default::default() }));
    out.insert(0x21F4, base_arrow(ArrowOpts { deg: 0.0, circle_tail: true, ..Default::default() }));
    {
        let mut cs = shift_contours(&base_arrow(ArrowOpts { deg: 270.0, half_len: hl * 0.88, ..Default::default() }).0, -108.0, 0.0);
        cs.extend(shift_contours(&base_arrow(ArrowOpts { deg: 90.0, half_len: hl * 0.88, ..Default::default() }).0, 108.0, 0.0));
        out.insert(0x21F5, normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }
    out.insert(0x21F6, base_arrow(ArrowOpts { deg: 0.0, shafts: 4, three_head: true, ..Default::default() }));
    out.insert(0x21F7, base_arrow(ArrowOpts { deg: 180.0, struck: true, bar_tail: true, ..Default::default() }));
    out.insert(0x21F8, base_arrow(ArrowOpts { deg: 0.0, struck: true, bar_tail: true, ..Default::default() }));
    out.insert(0x21F9, base_arrow(ArrowOpts { deg: 0.0, both: true, struck: true, bar_tail: true, ..Default::default() }));
    out.insert(0x21FA, base_arrow(ArrowOpts { deg: 180.0, double_struck: true, double_bar_tail: true, ..Default::default() }));
    out.insert(0x21FB, base_arrow(ArrowOpts { deg: 0.0, double_struck: true, double_bar_tail: true, ..Default::default() }));
    out.insert(0x21FC, base_arrow(ArrowOpts { deg: 0.0, both: true, double_struck: true, double_bar_head: true, ..Default::default() }));
    out.insert(0x21FD, base_arrow(ArrowOpts { deg: 180.0, open_head: true, bar_head: true, ..Default::default() }));
    out.insert(0x21FE, base_arrow(ArrowOpts { deg: 0.0, open_head: true, bar_head: true, ..Default::default() }));
    out.insert(0x21FF, base_arrow(ArrowOpts { deg: 0.0, both: true, open_head: true, bar_tail: true, ..Default::default() }));

    out
}
