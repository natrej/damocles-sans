//! ASCII punctuation, Latin-1 symbols, U+2010..U+2027, UI/math symbols,
//! global currencies, and ligatures (v0.200).

use std::collections::BTreeMap;

use crate::geometry::{
    arc_stroke, ellipse, glyph_bbox, normalize_glyph, poly, py_round, rect, ring,
    scale_contours, shift_contours, stroke_diag_hcut, stroke_line, tilde_wave,
    GlyphContours, GlyphDef,
};
use crate::metrics::{ASCENDER, CAP_HEIGHT, DESCENDER, OVERSHOOT, WeightSpec, X_HEIGHT};

pub fn build_punct(
    spec: &WeightSpec,
    upper: &BTreeMap<char, GlyphDef>,
    lower: &BTreeMap<char, GlyphDef>,
    digits: &BTreeMap<char, GlyphDef>,
) -> BTreeMap<u32, GlyphDef> {
    let h = CAP_HEIGHT as f64;
    let xh = X_HEIGHT as f64;
    let asc = ASCENDER as f64;
    let desc = DESCENDER as f64;
    let ov = OVERSHOOT;
    let st = spec.stem;
    let hb = spec.hbar;
    let dg = spec.diag;
    let sb = spec.sb_scale;
    let dot_r = st * 0.62;

    let mut out = BTreeMap::new();

    let dot = |cx: f64, cy: f64, r: f64| ellipse(cx, cy, r, r, false);
    let comma_shape = |cx: f64, cy: f64, r: f64| -> GlyphContours {
        let d = ellipse(cx, cy, r, r, false);
        let tail = poly(
            &[
                (cx - r * 0.15, cy - r * 0.1),
                (cx + r * 0.96, cy - r * 0.1),
                (cx + r * 0.30, cy - r * 2.55),
                (cx - r * 0.45, cy - r * 2.55),
            ],
            false,
        );
        vec![d, tail]
    };
    let quote_mark = |cx: f64, y_top: f64, scale: f64, flip: bool| -> GlyphContours {
        let r = dot_r * 0.72 * scale;
        if flip {
            let d = ellipse(cx, y_top - 115.0 * scale, r, r, false);
            let tail = poly(
                &[
                    (cx - r * 0.96, y_top - 115.0 * scale),
                    (cx + r * 0.15, y_top - 115.0 * scale),
                    (cx + r * 0.45, y_top - 5.0 * scale),
                    (cx - r * 0.30, y_top - 5.0 * scale),
                ],
                false,
            );
            vec![d, tail]
        } else {
            let d = ellipse(cx, y_top - r, r, r, false);
            let tail = poly(
                &[
                    (cx - r * 0.15, y_top - r),
                    (cx + r * 0.96, y_top - r),
                    (cx + r * 0.25, y_top - 135.0 * scale),
                    (cx - r * 0.48, y_top - 135.0 * scale),
                ],
                false,
            );
            vec![d, tail]
        }
    };
    let quote_mark_reversed = |cx: f64, y_top: f64, scale: f64| -> GlyphContours {
        let r = dot_r * 0.72 * scale;
        let d = ellipse(cx, y_top - r, r, r, false);
        // Reversed tail sweeping down-right instead of down-left
        let tail = poly(
            &[
                (cx - r * 0.96, y_top - r),
                (cx + r * 0.15, y_top - r),
                (cx + r * 0.48, y_top - 135.0 * scale),
                (cx - r * 0.25, y_top - 135.0 * scale),
            ],
            false,
        );
        vec![d, tail]
    };

    // Space & NBSP
    out.insert(0x0020, (Vec::new(), py_round(270.0 * sb) as i32));
    out.insert(0x00A0, (Vec::new(), py_round(270.0 * sb) as i32));
    // Soft hyphen U+00AD: empty/invisible zero-width glyph (standard OpenType behavior)
    out.insert(0x00AD, (Vec::new(), 1));

    // !
    out.insert(
        '!' as u32,
        normalize_glyph(
            vec![rect(0.0, dot_r * 2.0 + 78.0, st * 0.95, h, false), dot(st * 0.475, dot_r, dot_r)],
            62.0 * sb,
            62.0 * sb,
        ),
    );
    // "
    out.insert(
        '"' as u32,
        normalize_glyph(
            vec![
                rect(0.0, h - 205.0, st * 0.72, h, false),
                rect(st * 0.72 + 56.0, h - 205.0, st * 1.44 + 56.0, h, false),
            ],
            54.0 * sb,
            54.0 * sb,
        ),
    );
    // #
    {
        let tw = hb * 0.80;
        out.insert(
            '#' as u32,
            normalize_glyph(
                vec![
                    stroke_diag_hcut((135.0, 0.0), (225.0, h), tw),
                    stroke_diag_hcut((325.0, 0.0), (415.0, h), tw),
                    rect(20.0, h * 0.34, 480.0, h * 0.34 + tw, false),
                    rect(60.0, h * 0.66 - tw, 520.0, h * 0.66, false),
                ],
                32.0 * sb,
                32.0 * sb,
            ),
        );
    }
    // $
    {
        let mut cs = scale_contours(&upper[&'S'].0, 0.94, 0.88, 250.0, h * 0.5);
        cs.push(rect(236.0 - st * 0.36, -64.0, 236.0 + st * 0.36, h + 64.0, false));
        out.insert('$' as u32, normalize_glyph(cs, 46.0 * sb, 46.0 * sb));
    }
    // %
    {
        let ro = 122.0 + st * 0.12;
        let mut cs = ring(ro, h - ro + 10.0, ro, ro, st * 0.72, hb * 0.72);
        cs.extend(ring(530.0 - ro, ro - 10.0, ro, ro, st * 0.72, hb * 0.72));
        cs.push(stroke_diag_hcut((455.0, h), (75.0, 0.0), dg * 0.72));
        out.insert('%' as u32, normalize_glyph(cs, 44.0 * sb, 44.0 * sb));
    }
    // ‰ (per mille U+2030)
    {
        let ro = 104.0 + st * 0.10;
        let mut cs = ring(ro, h - ro + 10.0, ro, ro, st * 0.64, hb * 0.64);
        cs.extend(ring(490.0 - ro, ro - 10.0, ro, ro, st * 0.64, hb * 0.64));
        cs.extend(ring(490.0 - ro + ro * 2.15 + 22.0, ro - 10.0, ro, ro, st * 0.64, hb * 0.64));
        cs.push(stroke_diag_hcut((430.0, h), (65.0, 0.0), dg * 0.66));
        out.insert(0x2030, normalize_glyph(cs, 40.0 * sb, 40.0 * sb));
    }
    // &
    {
        let rt = 136.0 + st * 0.18;
        let rb = 198.0 + st * 0.22;
        let cx = rb;
        let mut cs = ring(cx, h - rt + 4.0, rt, rt, st * 0.86, hb * 0.86);
        cs.push(arc_stroke(cx, rb - ov, rb, rb, st * 0.92, hb * 0.92, 95.0, 326.0));
        cs.push(stroke_diag_hcut((cx - rt * 0.35, h * 0.56), (cx + rb * 1.15, 0.0), dg * 0.92));
        out.insert('&' as u32, normalize_glyph(cs, 40.0 * sb, 30.0 * sb));
    }
    // '
    out.insert(
        '\'' as u32,
        normalize_glyph(vec![rect(0.0, h - 205.0, st * 0.72, h, false)], 58.0 * sb, 58.0 * sb),
    );
    // ( )
    out.insert(
        '(' as u32,
        normalize_glyph(
            vec![arc_stroke(180.0, (h + desc) * 0.5 + 40.0, 180.0, 510.0, st * 0.84, hb * 0.84, 130.0, 230.0)],
            52.0 * sb,
            28.0 * sb,
        ),
    );
    out.insert(
        ')' as u32,
        normalize_glyph(
            vec![arc_stroke(0.0, (h + desc) * 0.5 + 40.0, 180.0, 510.0, st * 0.84, hb * 0.84, -50.0, 50.0)],
            28.0 * sb,
            52.0 * sb,
        ),
    );
    // *
    {
        let cy = h - 155.0;
        let r = 128.0;
        let w = hb * 0.68;
        let cs = [90.0_f64, 162.0, 234.0, 306.0, 18.0]
            .iter()
            .map(|deg| {
                let rad = deg.to_radians();
                stroke_line((0.0, cy), (r * rad.cos(), cy + r * rad.sin()), w, 0.0)
            })
            .collect();
        out.insert('*' as u32, normalize_glyph(cs, 38.0 * sb, 38.0 * sb));
    }
    // +
    {
        let cy = h * 0.44;
        let w = 340.0;
        let th = hb * 0.88;
        out.insert(
            '+' as u32,
            normalize_glyph(
                vec![
                    rect(0.0, cy - th * 0.5, w, cy + th * 0.5, false),
                    rect(w * 0.5 - th * 0.5, cy - w * 0.5, w * 0.5 + th * 0.5, cy + w * 0.5, false),
                ],
                56.0 * sb,
                56.0 * sb,
            ),
        );
    }
    // , - . /
    out.insert(',' as u32, normalize_glyph(comma_shape(dot_r, dot_r, dot_r * 0.90), 54.0 * sb, 54.0 * sb));
    out.insert(
        '-' as u32,
        normalize_glyph(vec![rect(0.0, h * 0.40 - hb * 0.44, 240.0, h * 0.40 + hb * 0.44, false)], 48.0 * sb, 48.0 * sb),
    );
    out.insert('.' as u32, normalize_glyph(vec![dot(dot_r, dot_r, dot_r)], 58.0 * sb, 58.0 * sb));
    out.insert(
        '/' as u32,
        normalize_glyph(vec![stroke_diag_hcut((310.0, h + 40.0), (0.0, -90.0), dg * 0.78)], 24.0 * sb, 24.0 * sb),
    );
    // : ;
    out.insert(
        ':' as u32,
        normalize_glyph(vec![dot(dot_r, dot_r, dot_r), dot(dot_r, xh - dot_r, dot_r)], 62.0 * sb, 62.0 * sb),
    );
    {
        let mut cs = comma_shape(dot_r, dot_r, dot_r * 0.90);
        cs.push(dot(dot_r, xh - dot_r, dot_r));
        out.insert(';' as u32, normalize_glyph(cs, 58.0 * sb, 58.0 * sb));
    }
    // < = >
    let lt_cy = h * 0.44;
    out.insert(
        '<' as u32,
        normalize_glyph(
            vec![
                stroke_line((290.0, lt_cy + 165.0), (0.0, lt_cy), hb * 0.82, 0.0),
                stroke_line((0.0, lt_cy), (290.0, lt_cy - 165.0), hb * 0.82, 0.0),
            ],
            56.0 * sb,
            56.0 * sb,
        ),
    );
    out.insert(
        '=' as u32,
        normalize_glyph(
            vec![
                rect(0.0, lt_cy + 54.0, 340.0, lt_cy + 54.0 + hb * 0.86, false),
                rect(0.0, lt_cy - 54.0 - hb * 0.86, 340.0, lt_cy - 54.0, false),
            ],
            56.0 * sb,
            56.0 * sb,
        ),
    );
    out.insert(
        '>' as u32,
        normalize_glyph(
            vec![
                stroke_line((0.0, lt_cy + 165.0), (290.0, lt_cy), hb * 0.82, 0.0),
                stroke_line((290.0, lt_cy), (0.0, lt_cy - 165.0), hb * 0.82, 0.0),
            ],
            56.0 * sb,
            56.0 * sb,
        ),
    );
    // ?
    {
        let r = 160.0 + st * 0.25;
        let cx = r;
        let top_cy = h + ov - r;
        let arc = arc_stroke(cx, top_cy, r, r, st * 0.92, hb * 0.92, -62.0, 175.0);
        let stem = rect(cx - st * 0.46, dot_r * 2.0 + 72.0, cx + st * 0.46, top_cy - r * 0.65, false);
        let d = dot(cx, dot_r, dot_r);
        out.insert('?' as u32, normalize_glyph(vec![arc, stem, d], 40.0 * sb, 44.0 * sb));
    }
    // @
    {
        let ro = 325.0;
        let cy = (h + desc) * 0.5 + 80.0;
        let outer = arc_stroke(ro, cy, ro, ro, st * 0.66, hb * 0.66, -24.0, 355.0);
        let a_s = scale_contours(&lower[&'a'].0, 0.56, 0.56, 0.0, 0.0);
        let abb = glyph_bbox(&a_s).unwrap();
        let acx = (abb.0 + abb.2) * 0.5;
        let acy = (abb.1 + abb.3) * 0.5;
        let mut cs = vec![outer];
        cs.extend(shift_contours(&a_s, ro - acx, cy - acy));
        out.insert('@' as u32, normalize_glyph(cs, 46.0 * sb, 46.0 * sb));
    }
    // [ \ ]
    out.insert(
        '[' as u32,
        normalize_glyph(
            vec![
                rect(0.0, -90.0, st * 0.84, h + 40.0, false),
                rect(0.0, h + 40.0 - hb * 0.84, 185.0, h + 40.0, false),
                rect(0.0, -90.0, 185.0, -90.0 + hb * 0.84, false),
            ],
            60.0 * sb,
            28.0 * sb,
        ),
    );
    out.insert(
        '\\' as u32,
        normalize_glyph(vec![stroke_diag_hcut((0.0, h + 40.0), (310.0, -90.0), dg * 0.78)], 24.0 * sb, 24.0 * sb),
    );
    out.insert(
        ']' as u32,
        normalize_glyph(
            vec![
                rect(185.0 - st * 0.84, -90.0, 185.0, h + 40.0, false),
                rect(0.0, h + 40.0 - hb * 0.84, 185.0, h + 40.0, false),
                rect(0.0, -90.0, 185.0, -90.0 + hb * 0.84, false),
            ],
            28.0 * sb,
            60.0 * sb,
        ),
    );
    // ^ _ `
    out.insert(
        '^' as u32,
        normalize_glyph(
            vec![
                stroke_line((0.0, h - 180.0), (145.0, h + 20.0), hb * 0.80, 0.0),
                stroke_line((145.0, h + 20.0), (290.0, h - 180.0), hb * 0.80, 0.0),
            ],
            42.0 * sb,
            42.0 * sb,
        ),
    );
    out.insert(
        '_' as u32,
        normalize_glyph(vec![rect(0.0, -110.0, 440.0, -110.0 + hb * 0.78, false)], 12.0 * sb, 12.0 * sb),
    );
    out.insert(
        '`' as u32,
        normalize_glyph(vec![stroke_line((0.0, h + 52.0), (125.0, h - 56.0), hb * 0.86, 0.0)], 68.0 * sb, 68.0 * sb),
    );
    // { | } ~ (smooth Bézier tilde!)
    out.insert(
        '{' as u32,
        normalize_glyph(
            vec![
                rect(75.0, (h - 90.0) * 0.5 + 48.0, 75.0 + st * 0.78, h + 40.0, false),
                rect(75.0, -90.0, 75.0 + st * 0.78, (h - 90.0) * 0.5 - 48.0, false),
                rect(75.0, h + 40.0 - hb * 0.78, 210.0, h + 40.0, false),
                rect(75.0, -90.0, 210.0, -90.0 + hb * 0.78, false),
                stroke_line((0.0, (h - 90.0) * 0.5), (75.0 + st * 0.65, (h - 90.0) * 0.5 + 52.0), hb * 0.74, 0.0),
                stroke_line((0.0, (h - 90.0) * 0.5), (75.0 + st * 0.65, (h - 90.0) * 0.5 - 52.0), hb * 0.74, 0.0),
            ],
            46.0 * sb,
            28.0 * sb,
        ),
    );
    out.insert(
        '|' as u32,
        normalize_glyph(vec![rect(0.0, -140.0, st * 0.78, h + 90.0, false)], 92.0 * sb, 92.0 * sb),
    );
    out.insert(
        '}' as u32,
        normalize_glyph(
            vec![
                rect(135.0 - st * 0.78, (h - 90.0) * 0.5 + 48.0, 135.0, h + 40.0, false),
                rect(135.0 - st * 0.78, -90.0, 135.0, (h - 90.0) * 0.5 - 48.0, false),
                rect(0.0, h + 40.0 - hb * 0.78, 135.0, h + 40.0, false),
                rect(0.0, -90.0, 135.0, -90.0 + hb * 0.78, false),
                stroke_line((210.0, (h - 90.0) * 0.5), (135.0 - st * 0.65, (h - 90.0) * 0.5 + 52.0), hb * 0.74, 0.0),
                stroke_line((210.0, (h - 90.0) * 0.5), (135.0 - st * 0.65, (h - 90.0) * 0.5 - 52.0), hb * 0.74, 0.0),
            ],
            28.0 * sb,
            46.0 * sb,
        ),
    );
    out.insert(
        '~' as u32,
        normalize_glyph(vec![tilde_wave(175.0, lt_cy, 170.0, 48.0, hb * 0.76)], 48.0 * sb, 48.0 * sb),
    );

    // --- Latin-1 symbols (0x00A1..0x00BF) ---
    out.insert(
        0x00A1,
        normalize_glyph(
            vec![rect(0.0, 0.0, st * 0.95, xh - dot_r * 2.0 - 40.0, false), dot(st * 0.475, xh - dot_r, dot_r)],
            62.0 * sb,
            62.0 * sb,
        ),
    );
    {
        let mut cs = lower[&'c'].0.clone();
        cs.push(rect(195.0 - st * 0.35, -80.0, 195.0 + st * 0.35, xh + 90.0, false));
        out.insert(0x00A2, normalize_glyph(cs, 46.0 * sb, 46.0 * sb));
    }
    out.insert(
        0x00A3,
        normalize_glyph(
            vec![
                arc_stroke(245.0, h - 150.0, 150.0, 155.0, st * 0.86, hb * 0.86, 18.0, 180.0),
                rect(95.0, 0.0, 95.0 + st * 0.86, h - 145.0, false),
                rect(0.0, 0.0, 390.0, hb * 0.88, false),
                rect(20.0, h * 0.46, 300.0, h * 0.46 + hb * 0.80, false),
            ],
            44.0 * sb,
            44.0 * sb,
        ),
    );
    {
        let mut cs = ring(180.0, lt_cy, 130.0, 130.0, st * 0.68, hb * 0.68);
        cs.push(stroke_line((35.0, lt_cy + 145.0), (105.0, lt_cy + 75.0), hb * 0.65, 0.0));
        cs.push(stroke_line((325.0, lt_cy + 145.0), (255.0, lt_cy + 75.0), hb * 0.65, 0.0));
        cs.push(stroke_line((35.0, lt_cy - 145.0), (105.0, lt_cy - 75.0), hb * 0.65, 0.0));
        cs.push(stroke_line((325.0, lt_cy - 145.0), (255.0, lt_cy - 75.0), hb * 0.65, 0.0));
        out.insert(0x00A4, normalize_glyph(cs, 50.0 * sb, 50.0 * sb));
    }
    {
        let mut cs = upper[&'Y'].0.clone();
        cs.push(rect(60.0, h * 0.34, 480.0, h * 0.34 + hb * 0.72, false));
        cs.push(rect(60.0, h * 0.20, 480.0, h * 0.20 + hb * 0.72, false));
        out.insert(0x00A5, normalize_glyph(cs, 24.0 * sb, 24.0 * sb));
    }
    out.insert(
        0x00A6,
        normalize_glyph(
            vec![
                rect(0.0, -140.0, st * 0.78, (h - 50.0) * 0.5 - 48.0, false),
                rect(0.0, (h - 50.0) * 0.5 + 48.0, st * 0.78, h + 90.0, false),
            ],
            92.0 * sb,
            92.0 * sb,
        ),
    );
    // § — clean symmetric overlapping geometric S-curves
    {
        let sw = st * 0.72;
        let hw = hb * 0.72;
        let r = 138.0;
        let cx = 180.0;
        let top_loop = arc_stroke(cx, h * 0.70, r, r * 0.94, sw, hw, 18.0, 218.0);
        let mid_right = arc_stroke(cx, h * 0.44, r * 1.06, r * 0.96, sw, hw, -58.0, 122.0);
        let mid_left = arc_stroke(cx, h * 0.44, r * 1.06, r * 0.96, sw, hw, 122.0, 302.0);
        let bot_loop = arc_stroke(cx, h * 0.18, r, r * 0.94, sw, hw, 198.0, 398.0);
        out.insert(0x00A7, normalize_glyph(vec![top_loop, mid_right, mid_left, bot_loop], 52.0 * sb, 52.0 * sb));
    }
    out.insert(
        0x00A8,
        normalize_glyph(vec![dot(0.0, h + 95.0, st * 0.50), dot(170.0, h + 95.0, st * 0.50)], 72.0 * sb, 72.0 * sb),
    );
    let circled = |src_cs: &[crate::geometry::Contour], scale: f64| -> GlyphDef {
        let inner = scale_contours(src_cs, scale, scale, 0.0, 0.0);
        let bb = glyph_bbox(&inner).unwrap();
        let cx_i = (bb.0 + bb.2) * 0.5;
        let cy_i = (bb.1 + bb.3) * 0.5;
        let mut outer = ring(320.0, h * 0.5, 320.0, 320.0, st * 0.65, hb * 0.65);
        outer.extend(shift_contours(&inner, 320.0 - cx_i, h * 0.5 - cy_i));
        normalize_glyph(outer, 46.0 * sb, 46.0 * sb)
    };
    out.insert(0x00A9, circled(&upper[&'C'].0, 0.50));
    {
        let mut cs = shift_contours(&scale_contours(&lower[&'a'].0, 0.52, 0.52, 0.0, 0.0), 0.0, h - 270.0);
        cs.push(rect(0.0, h - 325.0, 235.0, h - 325.0 + hb * 0.52, false));
        out.insert(0x00AA, normalize_glyph(cs, 40.0 * sb, 40.0 * sb));
    }
    let guillemet = |right: bool, single: bool| -> GlyphContours {
        let mut cs = Vec::new();
        let offsets: &[f64] = if single { &[0.0] } else { &[0.0, 148.0] };
        for &off in offsets {
            if right {
                cs.push(stroke_line((off, xh * 0.5 + 140.0), (off + 125.0, xh * 0.5), hb * 0.72, 0.0));
                cs.push(stroke_line((off + 125.0, xh * 0.5), (off, xh * 0.5 - 140.0), hb * 0.72, 0.0));
            } else {
                cs.push(stroke_line((off + 125.0, xh * 0.5 + 140.0), (off, xh * 0.5), hb * 0.72, 0.0));
                cs.push(stroke_line((off, xh * 0.5), (off + 125.0, xh * 0.5 - 140.0), hb * 0.72, 0.0));
            }
        }
        cs
    };
    out.insert(0x00AB, normalize_glyph(guillemet(false, false), 48.0 * sb, 48.0 * sb));
    out.insert(0x2039, normalize_glyph(guillemet(false, true), 52.0 * sb, 52.0 * sb));
    out.insert(0x203A, normalize_glyph(guillemet(true, true), 52.0 * sb, 52.0 * sb));
    out.insert(
        0x00AC,
        normalize_glyph(
            vec![
                rect(0.0, lt_cy, 340.0, lt_cy + hb * 0.80, false),
                rect(340.0 - st * 0.80, h * 0.24, 340.0, lt_cy + hb * 0.80, false),
            ],
            52.0 * sb,
            52.0 * sb,
        ),
    );
    out.insert(0x00AE, circled(&upper[&'R'].0, 0.48));
    out.insert(
        0x00AF,
        normalize_glyph(vec![rect(0.0, h + 75.0, 290.0, h + 75.0 + hb * 0.78, false)], 54.0 * sb, 54.0 * sb),
    );
    out.insert(
        0x00B0,
        normalize_glyph(ring(106.0, h - 106.0, 106.0, 106.0, st * 0.62, hb * 0.62), 38.0 * sb, 38.0 * sb),
    );
    out.insert(
        0x00B1,
        normalize_glyph(
            vec![
                rect(0.0, h * 0.48, 340.0, h * 0.48 + hb * 0.82, false),
                rect(170.0 - hb * 0.41, h * 0.48 - 140.0, 170.0 + hb * 0.41, h * 0.48 + 140.0 + hb * 0.82, false),
                rect(0.0, 0.0, 340.0, hb * 0.82, false),
            ],
            56.0 * sb,
            56.0 * sb,
        ),
    );
    out.insert(
        0x00B2,
        normalize_glyph(shift_contours(&scale_contours(&digits[&'2'].0, 0.56, 0.56, 0.0, 0.0), 0.0, h - 365.0), 34.0 * sb, 34.0 * sb),
    );
    out.insert(
        0x00B3,
        normalize_glyph(shift_contours(&scale_contours(&digits[&'3'].0, 0.56, 0.56, 0.0, 0.0), 0.0, h - 365.0), 34.0 * sb, 34.0 * sb),
    );
    out.insert(
        0x00B4,
        normalize_glyph(vec![stroke_line((125.0, h + 52.0), (0.0, h - 56.0), hb * 0.86, 0.0)], 68.0 * sb, 68.0 * sb),
    );
    {
        let mut cs = lower[&'u'].0.clone();
        cs.push(rect(60.0, desc, 60.0 + spec.l_stem, 60.0, false));
        out.insert(0x00B5, normalize_glyph(cs, 56.0 * sb, 56.0 * sb));
    }
    out.insert(
        0x00B6,
        normalize_glyph(
            vec![
                rect(190.0, 0.0, 190.0 + st * 0.78, h, false),
                rect(300.0, 0.0, 300.0 + st * 0.78, h, false),
                rect(160.0, h - hb * 0.8, 378.0, h, false),
                arc_stroke(170.0, h - 155.0, 155.0, 155.0, st * 0.8, hb * 0.8, 90.0, 270.0),
            ],
            48.0 * sb,
            48.0 * sb,
        ),
    );
    out.insert(0x00B7, normalize_glyph(vec![dot(dot_r * 0.9, lt_cy, dot_r * 0.9)], 66.0 * sb, 66.0 * sb));
    out.insert(
        0x00B8,
        normalize_glyph(
            vec![
                stroke_line((85.0, 0.0), (45.0, -90.0), hb * 0.62, 0.0),
                arc_stroke(52.0, -108.0, 58.0, 54.0, st * 0.52, hb * 0.52, -135.0, 65.0),
            ],
            70.0 * sb,
            70.0 * sb,
        ),
    );
    out.insert(
        0x00B9,
        normalize_glyph(shift_contours(&scale_contours(&digits[&'1'].0, 0.56, 0.56, 0.0, 0.0), 0.0, h - 365.0), 34.0 * sb, 34.0 * sb),
    );
    {
        let mut cs = shift_contours(&scale_contours(&lower[&'o'].0, 0.52, 0.52, 0.0, 0.0), 0.0, h - 270.0);
        cs.push(rect(0.0, h - 325.0, 225.0, h - 325.0 + hb * 0.52, false));
        out.insert(0x00BA, normalize_glyph(cs, 40.0 * sb, 40.0 * sb));
    }
    out.insert(0x00BB, normalize_glyph(guillemet(true, false), 48.0 * sb, 48.0 * sb));
    let frac = |num: char, den: char| -> GlyphDef {
        let mut nc = shift_contours(&scale_contours(&digits[&num].0, 0.50, 0.50, 0.0, 0.0), 0.0, h - 350.0);
        nc.push(stroke_diag_hcut((420.0, h), (140.0, 0.0), dg * 0.62));
        nc.extend(shift_contours(&scale_contours(&digits[&den].0, 0.50, 0.50, 0.0, 0.0), 360.0, 0.0));
        normalize_glyph(nc, 38.0 * sb, 38.0 * sb)
    };
    out.insert(0x00BC, frac('1', '4'));
    out.insert(0x00BD, frac('1', '2'));
    out.insert(0x00BE, frac('3', '4'));
    {
        let r = 160.0 + st * 0.25;
        let cx = r;
        let bot_cy = r - ov - 120.0;
        let arc = arc_stroke(cx, bot_cy, r, r, st * 0.92, hb * 0.92, 118.0, 355.0);
        let stem = rect(cx - st * 0.46, bot_cy + r * 0.65, cx + st * 0.46, xh - dot_r * 2.0 - 40.0, false);
        let d = dot(cx, xh - dot_r, dot_r);
        out.insert(0x00BF, normalize_glyph(vec![arc, stem, d], 40.0 * sb, 44.0 * sb));
    }
    out.insert(
        0x00D7,
        normalize_glyph(
            vec![
                stroke_line((0.0, lt_cy - 135.0), (270.0, lt_cy + 135.0), hb * 0.82, 0.0),
                stroke_line((0.0, lt_cy + 135.0), (270.0, lt_cy - 135.0), hb * 0.82, 0.0),
            ],
            58.0 * sb,
            58.0 * sb,
        ),
    );
    out.insert(
        0x00F7,
        normalize_glyph(
            vec![
                rect(0.0, lt_cy - hb * 0.42, 340.0, lt_cy + hb * 0.42, false),
                dot(170.0, lt_cy + 135.0, dot_r * 0.86),
                dot(170.0, lt_cy - 135.0, dot_r * 0.86),
            ],
            56.0 * sb,
            56.0 * sb,
        ),
    );

    // --- Spacing modifier letters & florin ---
    // ƒ (U+0192)
    {
        let r = 98.0 + spec.l_stem * 0.22;
        let top_join = asc - r - 10.0;
        let bot_join = desc + r + 10.0;
        let stem_c = rect(r, bot_join - 4.0, r + spec.l_stem, top_join + 4.0, false);
        let top_h = arc_stroke(r * 2.0, top_join, r, r, spec.l_stem, spec.l_hbar, 70.0, 180.0);
        let bot_h = arc_stroke(spec.l_stem, bot_join, r, r, spec.l_stem, spec.l_hbar, 250.0, 360.0);
        let bar = rect(r - 68.0, xh - spec.l_hbar, r + spec.l_stem + 74.0, xh, false);
        out.insert(0x0192, normalize_glyph(vec![stem_c, top_h, bot_h, bar], 26.0 * sb, 24.0 * sb));
    }
    // ˆ (U+02C6) modifier circumflex
    out.insert(
        0x02C6,
        normalize_glyph(
            vec![
                stroke_line((0.0, h + 56.0), (112.0, h + 190.0), hb * 0.78, 0.0),
                stroke_line((112.0, h + 190.0), (224.0, h + 56.0), hb * 0.78, 0.0),
            ],
            56.0 * sb,
            56.0 * sb,
        ),
    );
    // ˜ (U+02DC) small tilde
    out.insert(
        0x02DC,
        normalize_glyph(vec![tilde_wave(124.0, h + 115.0, 120.0, 42.0, hb * 0.72)], 54.0 * sb, 54.0 * sb),
    );

    // --- General punctuation U+2010..U+2027 (every codepoint distinct!) ---
    let hy_y0 = h * 0.40 - hb * 0.44;
    let hy_y1 = h * 0.40 + hb * 0.44;
    out.insert(0x2010, normalize_glyph(vec![rect(0.0, hy_y0, 224.0, hy_y1, false)], 46.0 * sb, 46.0 * sb)); // ‐ hyphen
    out.insert(0x2011, normalize_glyph(vec![rect(0.0, hy_y0, 232.0, hy_y1, false)], 46.0 * sb, 46.0 * sb)); // ‑ nb-hyphen
    out.insert(0x2012, normalize_glyph(vec![rect(0.0, hy_y0, 380.0, hy_y1, false)], 42.0 * sb, 42.0 * sb)); // ‒ figure dash
    out.insert(0x2013, normalize_glyph(vec![rect(0.0, hy_y0, 440.0, hy_y1, false)], 36.0 * sb, 36.0 * sb)); // – en dash
    out.insert(0x2014, normalize_glyph(vec![rect(0.0, hy_y0, 820.0, hy_y1, false)], 24.0 * sb, 24.0 * sb)); // — em dash
    out.insert(0x2015, normalize_glyph(vec![rect(0.0, hy_y0, 880.0, hy_y1, false)], 18.0 * sb, 18.0 * sb)); // ― horiz bar
    out.insert(
        0x2016,
        normalize_glyph(
            vec![
                rect(0.0, -140.0, st * 0.72, h + 90.0, false),
                rect(st * 0.72 + 78.0, -140.0, st * 1.44 + 78.0, h + 90.0, false),
            ],
            70.0 * sb,
            70.0 * sb,
        ),
    );
    out.insert(
        0x2017,
        normalize_glyph(
            vec![
                rect(0.0, -90.0, 440.0, -90.0 + hb * 0.65, false),
                rect(0.0, -175.0, 440.0, -175.0 + hb * 0.65, false),
            ],
            12.0 * sb,
            12.0 * sb,
        ),
    );
    out.insert(0x2018, normalize_glyph(quote_mark(dot_r, h, 0.85, true), 52.0 * sb, 52.0 * sb));
    out.insert(0x2019, normalize_glyph(quote_mark(dot_r, h, 0.85, false), 52.0 * sb, 52.0 * sb));
    out.insert(0x201A, normalize_glyph(comma_shape(dot_r, dot_r, dot_r * 0.82), 54.0 * sb, 54.0 * sb)); // ‚ distinct low-9 scale
    out.insert(0x201B, normalize_glyph(quote_mark_reversed(dot_r, h, 0.85), 52.0 * sb, 52.0 * sb)); // ‛ distinct reversed
    {
        let mut cs = quote_mark(dot_r, h, 0.85, true);
        cs.extend(quote_mark(dot_r + 125.0, h, 0.85, true));
        out.insert(0x201C, normalize_glyph(cs, 50.0 * sb, 50.0 * sb));
    }
    {
        let mut cs = quote_mark(dot_r, h, 0.85, false);
        cs.extend(quote_mark(dot_r + 125.0, h, 0.85, false));
        out.insert(0x201D, normalize_glyph(cs, 50.0 * sb, 50.0 * sb));
    }
    {
        let mut cs = comma_shape(dot_r, dot_r, dot_r * 0.82);
        cs.extend(comma_shape(dot_r + 120.0, dot_r, dot_r * 0.82));
        out.insert(0x201E, normalize_glyph(cs, 50.0 * sb, 50.0 * sb));
    }
    {
        let mut cs = quote_mark_reversed(dot_r, h, 0.85);
        cs.extend(quote_mark_reversed(dot_r + 125.0, h, 0.85));
        out.insert(0x201F, normalize_glyph(cs, 50.0 * sb, 50.0 * sb)); // ‟ distinct double reversed
    }
    out.insert(
        0x2020,
        normalize_glyph(
            vec![
                rect(115.0 - st * 0.42, -90.0, 115.0 + st * 0.42, h, false),
                rect(0.0, h - 220.0, 230.0, h - 220.0 + hb * 0.78, false),
            ],
            58.0 * sb,
            58.0 * sb,
        ),
    );
    out.insert(
        0x2021,
        normalize_glyph(
            vec![
                rect(115.0 - st * 0.42, -90.0, 115.0 + st * 0.42, h, false),
                rect(0.0, h - 205.0, 230.0, h - 205.0 + hb * 0.74, false),
                rect(0.0, 105.0, 230.0, 105.0 + hb * 0.74, false),
            ],
            58.0 * sb,
            58.0 * sb,
        ),
    );
    out.insert(0x2022, normalize_glyph(vec![dot(118.0, lt_cy, 118.0)], 78.0 * sb, 78.0 * sb));
    out.insert(
        0x2023,
        normalize_glyph(
            vec![poly(&[(0.0, lt_cy + 120.0), (220.0, lt_cy), (0.0, lt_cy - 120.0)], false)],
            72.0 * sb,
            72.0 * sb,
        ),
    );
    out.insert(0x2024, normalize_glyph(vec![dot(dot_r * 0.86, dot_r * 0.86, dot_r * 0.86)], 62.0 * sb, 62.0 * sb)); // ․ distinct dot leader
    out.insert(
        0x2025,
        normalize_glyph(vec![dot(dot_r, dot_r, dot_r), dot(dot_r + 185.0, dot_r, dot_r)], 58.0 * sb, 58.0 * sb),
    );
    out.insert(
        0x2026,
        normalize_glyph(
            vec![
                dot(dot_r, dot_r, dot_r),
                dot(dot_r + 185.0, dot_r, dot_r),
                dot(dot_r + 370.0, dot_r, dot_r),
            ],
            58.0 * sb,
            58.0 * sb,
        ),
    );
    out.insert(0x2027, normalize_glyph(vec![dot(dot_r * 0.85, lt_cy, dot_r * 0.85)], 68.0 * sb, 68.0 * sb));

    // --- Currency symbols ---
    // € (U+20AC)
    {
        let rx_e = h * 0.5 + ov;
        let ry_e = h * 0.5 + ov;
        let e_arc = arc_stroke(rx_e, h * 0.5, rx_e, ry_e, st, hb, 46.0, 314.0);
        let bar_th = hb * 0.72;
        let e_b1 = rect(-52.0, h * 0.555, rx_e * 1.48, h * 0.555 + bar_th, false);
        let e_b2 = rect(-52.0, h * 0.445 - bar_th, rx_e * 1.38, h * 0.445, false);
        out.insert(0x20AC, normalize_glyph(vec![e_arc, e_b1, e_b2], 32.0 * sb, 36.0 * sb));
    }
    // ₩ (U+20A9 KRW) — W + two horizontal bars
    {
        let mut cs = upper[&'W'].0.clone();
        let bb = glyph_bbox(&cs).unwrap();
        let bt = hb * 0.68;
        cs.push(rect(bb.0 - 38.0, h * 0.50, bb.2 + 38.0, h * 0.50 + bt, false));
        cs.push(rect(bb.0 - 38.0, h * 0.32, bb.2 + 38.0, h * 0.32 + bt, false));
        out.insert(0x20A9, normalize_glyph(cs, 24.0 * sb, 24.0 * sb));
    }
    // ₫ (U+20AB VND) — d with crossbar + underline
    {
        let mut cs = lower[&'d'].0.clone();
        let bb = glyph_bbox(&cs).unwrap();
        let bt = spec.l_hbar * 0.76;
        cs.push(rect(bb.2 - 220.0, xh + 95.0, bb.2 + 36.0, xh + 95.0 + bt, false));
        cs.push(rect(bb.0, -108.0, bb.2, -108.0 + bt * 0.92, false));
        out.insert(0x20AB, normalize_glyph(cs, 44.0 * sb, 44.0 * sb));
    }
    // ₴ (U+20B4 UAH) — S-like glyph with two horizontal bars
    {
        let mut cs = upper[&'S'].0.clone();
        let bb = glyph_bbox(&cs).unwrap();
        let bt = hb * 0.68;
        cs.push(rect(bb.0 - 44.0, h * 0.53, bb.2 + 44.0, h * 0.53 + bt, false));
        cs.push(rect(bb.0 - 44.0, h * 0.36, bb.2 + 44.0, h * 0.36 + bt, false));
        out.insert(0x20B4, normalize_glyph(cs, 34.0 * sb, 34.0 * sb));
    }
    // ₹ (U+20B9 INR) — two top bars + curved belly + diagonal leg
    {
        let bt = hb * 0.80;
        let w = 440.0;
        let top_b = rect(0.0, h - bt, w, h, false);
        let mid_b = rect(0.0, h * 0.69 - bt * 0.5, w, h * 0.69 + bt * 0.5, false);
        let r_b = 175.0;
        let cy_b = h * 0.55;
        let arc = arc_stroke(110.0, cy_b, r_b * 1.15, r_b * 0.95, st * 0.88, hb * 0.88, -88.0, 88.0);
        let leg = stroke_diag_hcut((72.0, cy_b - r_b * 0.92), (345.0, 0.0), dg * 0.90);
        out.insert(0x20B9, normalize_glyph(vec![top_b, mid_b, arc, leg], 40.0 * sb, 36.0 * sb));
    }
    // ₺ (U+20BA TRY) — stem + base foot + two rising slashes
    {
        let bt = hb * 0.82;
        let stem_c = rect(110.0, 0.0, 110.0 + st * 0.92, h, false);
        let foot = arc_stroke(110.0 + 195.0, 260.0, 215.0, 260.0, st * 0.88, hb * 0.88, 180.0, 305.0);
        let s1 = stroke_line((0.0, h * 0.56), (345.0, h * 0.72), bt * 0.84, 0.0);
        let s2 = stroke_line((0.0, h * 0.36), (345.0, h * 0.52), bt * 0.84, 0.0);
        out.insert(0x20BA, normalize_glyph(vec![stem_c, foot, s1, s2], 38.0 * sb, 38.0 * sb));
    }
    // ₽ (U+20BD RUB) — P + horizontal bar below bowl
    {
        let mut cs = upper[&'P'].0.clone();
        let bb = glyph_bbox(&cs).unwrap();
        let bt = hb * 0.78;
        cs.push(rect(bb.0 - 52.0, h * 0.435, bb.2 - 36.0, h * 0.435 + bt, false));
        cs.push(rect(bb.0 - 52.0, h * 0.255, bb.2 - 140.0, h * 0.255 + bt, false));
        out.insert(0x20BD, normalize_glyph(cs, 36.0 * sb, 40.0 * sb));
    }

    // --- ™ (U+2122) ---
    {
        let mut t_s = shift_contours(&scale_contours(&upper[&'T'].0, 0.46, 0.46, 0.0, 0.0), 0.0, h - 322.0);
        let m_s = shift_contours(&scale_contours(&upper[&'M'].0, 0.46, 0.46, 0.0, 0.0), 270.0, h - 322.0);
        t_s.extend(m_s);
        out.insert(0x2122, normalize_glyph(t_s, 36.0 * sb, 36.0 * sb));
    }

    // --- Math operators: − (2212), ≠ (2260), ≤ (2264), ≥ (2265) ---
    out.insert(
        0x2212,
        normalize_glyph(vec![rect(0.0, lt_cy - hb * 0.43, 340.0, lt_cy + hb * 0.43, false)], 56.0 * sb, 56.0 * sb),
    );
    out.insert(
        0x2260,
        normalize_glyph(
            vec![
                rect(0.0, lt_cy + 54.0, 340.0, lt_cy + 54.0 + hb * 0.86, false),
                rect(0.0, lt_cy - 54.0 - hb * 0.86, 340.0, lt_cy - 54.0, false),
                stroke_diag_hcut((275.0, lt_cy + 195.0), (65.0, lt_cy - 195.0), dg * 0.78),
            ],
            56.0 * sb,
            56.0 * sb,
        ),
    );
    out.insert(
        0x2264,
        normalize_glyph(
            vec![
                stroke_line((290.0, lt_cy + 185.0), (0.0, lt_cy + 30.0), hb * 0.80, 0.0),
                stroke_line((0.0, lt_cy + 30.0), (290.0, lt_cy - 125.0), hb * 0.80, 0.0),
                rect(0.0, lt_cy - 215.0, 290.0, lt_cy - 215.0 + hb * 0.78, false),
            ],
            56.0 * sb,
            56.0 * sb,
        ),
    );
    out.insert(
        0x2265,
        normalize_glyph(
            vec![
                stroke_line((0.0, lt_cy + 185.0), (290.0, lt_cy + 30.0), hb * 0.80, 0.0),
                stroke_line((290.0, lt_cy + 30.0), (0.0, lt_cy - 125.0), hb * 0.80, 0.0),
                rect(0.0, lt_cy - 215.0, 290.0, lt_cy - 215.0 + hb * 0.78, false),
            ],
            56.0 * sb,
            56.0 * sb,
        ),
    );

    // --- Standard ligatures ﬁ (U+FB01) and ﬂ (U+FB02) ---
    {
        let (f_cs, f_adv) = &lower[&'f'];
        let (i_cs, i_adv) = &lower[&'i'];
        let (l_cs, l_adv) = &lower[&'l'];
        // fi: remove dot from i so it fuses cleanly with the f hook
        let dotless_i: GlyphContours = i_cs
            .iter()
            .filter(|c| glyph_bbox(std::slice::from_ref(*c)).map_or(false, |b| b.1 < xh * 0.5))
            .cloned()
            .collect();
        let mut fi_cs = f_cs.clone();
        fi_cs.extend(shift_contours(&dotless_i, (*f_adv as f64) - 8.0, 0.0));
        out.insert(0xFB01, (fi_cs, *f_adv + *i_adv - 8));

        let mut fl_cs = f_cs.clone();
        fl_cs.extend(shift_contours(l_cs, (*f_adv as f64) - 6.0, 0.0));
        out.insert(0xFB02, (fl_cs, *f_adv + *l_adv - 6));
    }

    out
}
