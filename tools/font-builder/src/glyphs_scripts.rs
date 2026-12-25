//! Combining diacritical marks (U+0300..U+0328), Greek (U+0391..U+03C9),
//! Cyrillic (U+0401..U+045F), and Vietnamese (Ơơ, Ưư, U+1EA0..U+1EF9).

use std::collections::BTreeMap;

use crate::geometry::{
    arc_stroke, ellipse, glyph_bbox, normalize_glyph, poly, rect, ring, scale_contours,
    stroke_diag_hcut, stroke_line, tilde_wave, GlyphContours, GlyphDef,
};
use crate::metrics::{ASCENDER, CAP_HEIGHT, DESCENDER, OVERSHOOT, SMALL_OVERSHOOT, WeightSpec, X_HEIGHT};

pub struct ScriptsOutput {
    /// Zero-advance combining marks (U+0300..U+0328), `(cp, contours, is_top)`.
    pub combining_marks: Vec<(u32, GlyphContours, bool)>,
    /// Greek, Cyrillic, and Vietnamese drawn glyphs.
    pub glyphs: BTreeMap<u32, GlyphDef>,
}

pub fn build_scripts(
    spec: &WeightSpec,
    upper: &BTreeMap<char, GlyphDef>,
    lower: &BTreeMap<char, GlyphDef>,
) -> ScriptsOutput {
    let h = CAP_HEIGHT as f64;
    let xh = X_HEIGHT as f64;
    let asc = ASCENDER as f64;
    let desc = DESCENDER as f64;
    let ov = OVERSHOOT;
    let sov = SMALL_OVERSHOOT;
    let st = spec.stem;
    let hb = spec.hbar;
    let dg = spec.diag;
    let ls = spec.l_stem;
    let lh = spec.l_hbar;
    let ld = spec.l_diag;
    let sb = spec.sb_scale;

    // -----------------------------------------------------------------------
    // 1. Combining marks (centered at x = 0; top marks sit at y = xh + 62, bottom at y = -72)
    // -----------------------------------------------------------------------
    let yt = xh + 62.0;
    let mh = 112.0;
    let mw = lh * 0.84;
    let dot_r = (ls * 0.44).max(24.0);
    let hook_above = |cx: f64, y0: f64, scale: f64| -> GlyphContours {
        let r = 44.0 * scale;
        let t = mw * 0.68 * scale;
        vec![
            arc_stroke(cx + 8.0 * scale, y0 + r + 32.0 * scale, r, r, t, t, -90.0, 125.0),
            rect(cx - t * 0.45, y0, cx + t * 0.45, y0 + 44.0 * scale, false),
        ]
    };
    let combining_marks: Vec<(u32, GlyphContours, bool)> = vec![
        (0x0300, vec![stroke_line((32.0, yt), (-68.0, yt + mh), mw, 0.0)], true), // grave
        (0x0301, vec![stroke_line((-32.0, yt), (68.0, yt + mh), mw, 0.0)], true), // acute
        (0x0302, vec![stroke_line((-92.0, yt), (0.0, yt + mh), mw * 0.88, 0.0), stroke_line((0.0, yt + mh), (92.0, yt), mw * 0.88, 0.0)], true), // circumflex
        (0x0303, vec![tilde_wave(0.0, yt + mh * 0.45, 96.0, 34.0, mw * 0.76)], true), // tilde
        (0x0304, vec![rect(-96.0, yt + 24.0, 96.0, yt + 24.0 + mw * 0.76, false)], true), // macron
        (0x0306, vec![arc_stroke(0.0, yt + 78.0, 78.0, 68.0, mw * 0.74, mw * 0.74, 192.0, 348.0)], true), // breve
        (0x0307, vec![ellipse(0.0, yt + dot_r, dot_r, dot_r, false)], true), // dot above
        (0x0308, vec![ellipse(-70.0, yt + dot_r, dot_r, dot_r, false), ellipse(70.0, yt + dot_r, dot_r, dot_r, false)], true), // diaeresis
        (0x0309, hook_above(0.0, yt, 1.0), true), // hook above
        (0x030A, ring(0.0, yt + 52.0, 56.0, 56.0, mw * 0.60, mw * 0.60), true), // ring above
        (0x030B, vec![stroke_line((-70.0, yt), (-2.0, yt + mh), mw * 0.76, 0.0), stroke_line((2.0, yt), (70.0, yt + mh), mw * 0.76, 0.0)], true), // double acute
        (0x030C, vec![stroke_line((-92.0, yt + mh), (0.0, yt), mw * 0.88, 0.0), stroke_line((0.0, yt), (92.0, yt + mh), mw * 0.88, 0.0)], true), // caron
        (0x031B, vec![arc_stroke(24.0, yt + 16.0, 54.0, 60.0, mw * 0.62, mw * 0.62, -62.0, 68.0)], true), // combining horn (Vietnamese)
        (0x0323, vec![ellipse(0.0, -76.0, dot_r * 0.96, dot_r * 0.96, false)], false), // dot below
        (0x0326, vec![ellipse(4.0, -72.0, lh * 0.42, lh * 0.42, false), stroke_line((10.0, -76.0), (-18.0, -158.0), lh * 0.58, 0.0)], false), // comma below
        (0x0327, vec![stroke_line((0.0, 2.0), (-20.0, -74.0), lh * 0.66, 0.0), arc_stroke(-10.0, -106.0, 54.0, 50.0, lh * 0.58, lh * 0.58, -135.0, 68.0)], false), // cedilla
        (0x0328, vec![arc_stroke(20.0, -68.0, 56.0, 70.0, lh * 0.64, lh * 0.64, 128.0, 285.0)], false), // ogonek
    ];

    let mut glyphs: BTreeMap<u32, GlyphDef> = BTreeMap::new();
    let clone_u = |ch: char| upper[&ch].clone();
    let clone_l = |ch: char| lower[&ch].clone();

    // -----------------------------------------------------------------------
    // 2. Greek (U+0391..U+03C9 + monotonic tones)
    // -----------------------------------------------------------------------
    // Uppercase homoglyphs
    glyphs.insert(0x0391, clone_u('A')); // Α
    glyphs.insert(0x0392, clone_u('B')); // Β
    glyphs.insert(0x0395, clone_u('E')); // Ε
    glyphs.insert(0x0396, clone_u('Z')); // Ζ
    glyphs.insert(0x0397, clone_u('H')); // Η
    glyphs.insert(0x0399, clone_u('I')); // Ι
    glyphs.insert(0x039A, clone_u('K')); // Κ
    glyphs.insert(0x039C, clone_u('M')); // Μ
    glyphs.insert(0x039D, clone_u('N')); // Ν
    glyphs.insert(0x039F, clone_u('O')); // Ο
    glyphs.insert(0x03A1, clone_u('P')); // Ρ
    glyphs.insert(0x03A4, clone_u('T')); // Τ
    glyphs.insert(0x03A5, clone_u('Y')); // Υ
    glyphs.insert(0x03A7, clone_u('X')); // Χ

    // Γ (Gamma)
    {
        let w = 408.0 + st * 0.35;
        let outer = poly(&[(0.0, 0.0), (0.0, h), (w, h), (w, h - hb), (st, h - hb), (st, 0.0)], false);
        glyphs.insert(0x0393, normalize_glyph(vec![outer], 74.0 * sb, 34.0 * sb));
    }
    // Δ (Delta)
    {
        let w = 620.0 + st * 0.45;
        let cx = w * 0.5;
        let l = stroke_diag_hcut((dg * 0.54, 0.0), (cx, h + ov), dg);
        let r = stroke_diag_hcut((w - dg * 0.54, 0.0), (cx, h + ov), dg);
        let b = rect(dg * 0.25, 0.0, w - dg * 0.25, hb, false);
        glyphs.insert(0x0394, normalize_glyph(vec![l, r, b], 26.0 * sb, 26.0 * sb));
    }
    // Θ (Theta)
    {
        let (mut cs, adv) = clone_u('O');
        let bb = glyph_bbox(&cs).unwrap();
        cs.push(rect(bb.0 + st * 1.4, h * 0.5 - hb * 0.45, bb.2 - st * 1.4, h * 0.5 + hb * 0.45, false));
        glyphs.insert(0x0398, (cs, adv));
    }
    // Λ (Lambda)
    {
        let w = 620.0 + st * 0.45;
        let cx = w * 0.5;
        let l = stroke_diag_hcut((dg * 0.54, 0.0), (cx, h + ov), dg);
        let r = stroke_diag_hcut((w - dg * 0.54, 0.0), (cx, h + ov), dg);
        glyphs.insert(0x039B, normalize_glyph(vec![l, r], 22.0 * sb, 22.0 * sb));
    }
    // Ξ (Xi)
    {
        let w = 445.0 + st * 0.35;
        let mid_y = h * 0.50 - hb * 0.46;
        let cs = vec![
            rect(0.0, h - hb, w, h, false),
            rect(w * 0.12, mid_y, w * 0.88, mid_y + hb * 0.92, false),
            rect(0.0, 0.0, w, hb, false),
        ];
        glyphs.insert(0x039E, normalize_glyph(cs, 52.0 * sb, 52.0 * sb));
    }
    // Π (Pi)
    {
        let w = 490.0 + st * 1.1;
        let cs = vec![rect(0.0, 0.0, st, h, false), rect(w - st, 0.0, w, h, false), rect(0.0, h - hb, w, h, false)];
        glyphs.insert(0x03A0, normalize_glyph(cs, 74.0 * sb, 74.0 * sb));
    }
    // Σ (Sigma)
    {
        let w = 478.0 + st * 0.40;
        let cs = vec![
            rect(0.0, h - hb, w, h, false),
            rect(0.0, 0.0, w, hb, false),
            stroke_diag_hcut((dg * 0.55, h - hb * 0.2), (w * 0.58, h * 0.5), dg * 0.94),
            stroke_diag_hcut((w * 0.58, h * 0.5), (dg * 0.55, hb * 0.2), dg * 0.94),
        ];
        glyphs.insert(0x03A3, normalize_glyph(cs, 48.0 * sb, 44.0 * sb));
    }
    // Φ (Phi)
    {
        let ry = h * 0.33;
        let rx = h * 0.37;
        let cx = rx;
        let mut cs = ring(cx, h * 0.5, rx, ry, st * 0.94, hb * 0.94);
        cs.push(rect(cx - st * 0.5, 0.0, cx + st * 0.5, h, false));
        glyphs.insert(0x03A6, normalize_glyph(cs, 50.0 * sb, 50.0 * sb));
    }
    // Ψ (Psi)
    {
        let w = 520.0 + st * 0.9;
        let cx = w * 0.5;
        let r = w * 0.5;
        let y_join = h * 0.58;
        let cs = vec![
            rect(cx - st * 0.5, 0.0, cx + st * 0.5, h, false),
            rect(0.0, y_join, st * 0.95, h * 0.92, false),
            rect(w - st * 0.95, y_join, w, h * 0.92, false),
            arc_stroke(cx, y_join, r, r * 0.72, st * 0.94, hb * 0.94, 180.0, 360.0),
        ];
        glyphs.insert(0x03A8, normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }
    // Ω (Omega)
    {
        let rx = h * 0.44;
        let ry = h * 0.42;
        let cx = rx;
        let cy = h - ry + ov * 0.6;
        let arc = arc_stroke(cx, cy, rx, ry, st, hb, -52.0, 232.0);
        let lf = rect(cx - rx * 0.96, 0.0, cx - rx * 0.28, hb * 0.94, false);
        let rf = rect(cx + rx * 0.28, 0.0, cx + rx * 0.96, hb * 0.94, false);
        let ls_leg = stroke_line((cx - rx * 0.62, cy - ry * 0.78), (cx - rx * 0.34, hb * 0.4), st * 0.85, 10.0);
        let rs_leg = stroke_line((cx + rx * 0.62, cy - ry * 0.78), (cx + rx * 0.34, hb * 0.4), st * 0.85, 10.0);
        glyphs.insert(0x03A9, normalize_glyph(vec![arc, lf, rf, ls_leg, rs_leg], 44.0 * sb, 44.0 * sb));
    }

    // Greek lowercase (0x03B1..0x03C9)
    // α (alpha)
    {
        let rx = xh * 0.44 + sov * 0.6;
        let ry = xh * 0.5 + sov;
        let mut cs = ring(rx, xh * 0.5, rx, ry, ls, lh);
        let x_cross = rx * 1.92;
        cs.push(stroke_diag_hcut((x_cross + 135.0, xh), (x_cross - 38.0, 0.0), ld * 0.90));
        cs.push(stroke_diag_hcut((x_cross - 38.0, xh), (x_cross + 135.0, 0.0), ld * 0.90));
        glyphs.insert(0x03B1, normalize_glyph(cs, 44.0 * sb, 36.0 * sb));
    }
    // β (beta)
    {
        let r_t = 148.0 + ls * 0.2;
        let r_b = 178.0 + ls * 0.22;
        let stem_c = rect(0.0, desc, ls, asc - r_t, false);
        let top_a = arc_stroke(r_t * 0.86, asc - r_t, r_t * 0.98, r_t, ls, lh, -72.0, 180.0);
        let bot_a = arc_stroke(r_b * 0.76, r_b - 6.0, r_b, r_b + 6.0, ls, lh, -108.0, 106.0);
        glyphs.insert(0x03B2, normalize_glyph(vec![stem_c, top_a, bot_a], 60.0 * sb, 44.0 * sb));
    }
    // γ (gamma)
    {
        let w = 398.0 + ls * 0.45;
        let cx = w * 0.5;
        let l = stroke_diag_hcut((ld * 0.54, xh), (cx, desc + 32.0), ld);
        let r = stroke_diag_hcut((w - ld * 0.54, xh), (cx, desc + 32.0), ld);
        let foot = rect(cx - ls * 0.5, desc, cx + ls * 0.5, desc + 64.0, false);
        glyphs.insert(0x03B3, normalize_glyph(vec![l, r, foot], 20.0 * sb, 20.0 * sb));
    }
    // δ (delta)
    {
        let rx = xh * 0.48 + sov * 0.6;
        let ry = xh * 0.5 + sov;
        let mut cs = ring(rx, xh * 0.5, rx, ry, ls, lh);
        let tail = arc_stroke(rx, asc - 140.0, rx * 0.76, 138.0, ls * 0.92, lh * 0.92, 62.0, 240.0);
        let stem = stroke_line((rx - 30.0, asc - 190.0), (rx * 1.48, xh * 0.76), ls * 0.92, 8.0);
        cs.push(tail);
        cs.push(stem);
        glyphs.insert(0x03B4, normalize_glyph(cs, 46.0 * sb, 46.0 * sb));
    }
    // ε (epsilon)
    {
        let rt = 128.0 + ls * 0.22;
        let rb = 148.0 + ls * 0.22;
        let cs = vec![
            arc_stroke(rt, xh + sov - rt, rt, rt, ls * 0.92, lh * 0.92, 36.0, 270.0),
            arc_stroke(rb, rb - sov, rb, rb, ls * 0.92, lh * 0.92, 90.0, 326.0),
        ];
        glyphs.insert(0x03B5, normalize_glyph(cs, 44.0 * sb, 36.0 * sb));
    }
    // ζ (zeta)
    {
        let ls_z = ls * 0.92;
        let lh_z = lh * 0.90;
        let top = h;
        let mid_top = top - lh_z * 0.5;
        let mid_bot = lh_z * 0.5;
        let rx = 215.0 + ls * 0.25;
        let cx = rx + ls_z * 0.5;
        let hr = 74.0;
        let cs = vec![
            rect(cx - rx * 0.92, top - lh_z, cx, top, false),
            arc_stroke(
                cx,
                (mid_top + mid_bot) * 0.5,
                rx,
                (mid_top - mid_bot) * 0.5,
                ls_z,
                lh_z,
                90.0,
                270.0,
            ),
            arc_stroke(cx, mid_bot - hr, hr, hr, ls_z * 0.96, lh_z, -85.0, 90.0),
        ];
        glyphs.insert(0x03B6, normalize_glyph(cs, 40.0 * sb, 36.0 * sb));
    }
    // η (eta)
    {
        let (mut cs, adv) = clone_l('n');
        let bb = glyph_bbox(&cs).unwrap();
        cs.push(rect(bb.2 - ls, desc, bb.2, 6.0, false));
        glyphs.insert(0x03B7, (cs, adv));
    }
    // θ (theta)
    {
        let rx = xh * 0.44;
        let ry = (h + sov) * 0.5;
        let mut cs = ring(rx, h * 0.5, rx, ry, ls * 0.94, lh * 0.94);
        cs.push(rect(ls * 0.6, h * 0.5 - lh * 0.44, rx * 2.0 - ls * 0.6, h * 0.5 + lh * 0.44, false));
        glyphs.insert(0x03B8, normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }
    // ι (iota)
    glyphs.insert(0x03B9, normalize_glyph(vec![rect(0.0, 0.0, ls, xh, false)], 64.0 * sb, 64.0 * sb));
    // κ (kappa)
    {
        let w = 330.0 + ls * 0.55;
        let cs = vec![
            rect(0.0, 0.0, ls, xh, false),
            stroke_diag_hcut((ls * 0.85, xh * 0.46), (w - ld * 0.56, xh), ld),
            stroke_diag_hcut((ls * 0.85 + 78.0, xh * 0.62), (w - ld * 0.52 + 16.0, 0.0), ld),
        ];
        glyphs.insert(0x03BA, normalize_glyph(cs, 60.0 * sb, 28.0 * sb));
    }
    // λ (lambda)
    {
        let w = 420.0 + ls * 0.45;
        let cs = vec![
            stroke_diag_hcut((ld * 0.60, h + 18.0), (w - ld * 0.54, 0.0), ld),
            stroke_diag_hcut((w * 0.48, h * 0.56), (ld * 0.54, 0.0), ld),
        ];
        glyphs.insert(0x03BB, normalize_glyph(cs, 24.0 * sb, 24.0 * sb));
    }
    // μ (mu)
    {
        let (mut cs, adv) = clone_l('u');
        cs.push(rect(60.0, desc, 60.0 + ls, 60.0, false));
        glyphs.insert(0x03BC, (cs, adv));
    }
    // ν (nu)
    glyphs.insert(0x03BD, clone_l('v'));
    // ξ (xi)
    {
        let ls_x = ls * 0.88;
        let lh_x = lh * 0.86;
        let top = h;
        let mid_top = top - lh_x * 0.5;
        let mid_bot = lh_x * 0.5;
        let mid_y = (mid_top + mid_bot) * 0.52;
        let rx1 = 150.0 + ls * 0.16;
        let rx2 = 195.0 + ls * 0.22;
        let cx = rx2 + ls_x * 0.5;
        let hr = 74.0;
        let cs = vec![
            rect(cx - rx1 * 1.12, top - lh_x, cx, top, false),
            arc_stroke(
                cx,
                (mid_top + mid_y) * 0.5,
                rx1,
                (mid_top - mid_y) * 0.5,
                ls_x,
                lh_x,
                90.0,
                270.0,
            ),
            rect(cx - 72.0, mid_y - lh_x * 0.5, cx + 2.0, mid_y + lh_x * 0.5, false),
            arc_stroke(
                cx,
                (mid_y + mid_bot) * 0.5,
                rx2,
                (mid_y - mid_bot) * 0.5,
                ls_x,
                lh_x,
                90.0,
                270.0,
            ),
            arc_stroke(cx, mid_bot - hr, hr, hr, ls_x * 0.96, lh_x, -85.0, 90.0),
        ];
        glyphs.insert(0x03BE, normalize_glyph(cs, 40.0 * sb, 36.0 * sb));
    }
    // ο (omicron)
    glyphs.insert(0x03BF, clone_l('o'));
    // π (pi)
    {
        let w = 360.0 + ls * 1.05;
        let cs = vec![rect(0.0, xh - lh, w + 88.0, xh, false), rect(44.0, 0.0, 44.0 + ls, xh, false), rect(w + 44.0 - ls, 0.0, w + 44.0, xh, false)];
        glyphs.insert(0x03C0, normalize_glyph(cs, 26.0 * sb, 26.0 * sb));
    }
    // ρ (rho)
    glyphs.insert(0x03C1, clone_l('p'));
    // ς (final sigma)
    {
        let r = xh * 0.44;
        let cs = vec![
            arc_stroke(r, xh * 0.52, r, r + 26.0, ls * 0.94, lh * 0.94, 48.0, 272.0),
            arc_stroke(r, -54.0, 88.0, 88.0, ls * 0.86, lh * 0.86, -110.0, 90.0),
        ];
        glyphs.insert(0x03C2, normalize_glyph(cs, 44.0 * sb, 36.0 * sb));
    }
    // σ (sigma)
    {
        let rx = xh * 0.5 + sov * 0.7;
        let ry = xh * 0.5 + sov;
        let mut cs = ring(rx, xh * 0.5, rx, ry, ls, lh);
        cs.push(rect(rx, xh - lh, rx * 2.0 + 78.0, xh, false));
        glyphs.insert(0x03C3, normalize_glyph(cs, 48.0 * sb, 32.0 * sb));
    }
    // τ (tau)
    {
        let w = 340.0;
        let cx = w * 0.5;
        let cs = vec![rect(0.0, xh - lh, w, xh, false), rect(cx - ls * 0.5, 0.0, cx + ls * 0.5, xh, false)];
        glyphs.insert(0x03C4, normalize_glyph(cs, 22.0 * sb, 22.0 * sb));
    }
    // υ (upsilon)
    glyphs.insert(0x03C5, clone_l('u'));
    // φ (phi)
    {
        let rx = xh * 0.48 + sov * 0.6;
        let ry = xh * 0.5 + sov;
        let mut cs = ring(rx, xh * 0.5, rx, ry, ls * 0.94, lh * 0.94);
        cs.push(rect(rx - ls * 0.5, desc, rx + ls * 0.5, xh, false));
        glyphs.insert(0x03C6, normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }
    // χ (chi)
    {
        let w = 398.0 + ls * 0.55;
        let cs = vec![
            stroke_diag_hcut((ld * 0.54, xh), (w - ld * 0.54, desc), ld),
            stroke_diag_hcut((w - ld * 0.54, xh), (ld * 0.54, desc), ld),
        ];
        glyphs.insert(0x03C7, normalize_glyph(cs, 22.0 * sb, 22.0 * sb));
    }
    // ψ (psi)
    {
        let w = 440.0 + ls * 0.85;
        let cx = w * 0.5;
        let r = w * 0.5;
        let cs = vec![
            rect(cx - ls * 0.5, desc, cx + ls * 0.5, xh, false),
            arc_stroke(cx, xh * 0.54, r, xh * 0.54 + sov, ls * 0.92, lh * 0.92, 180.0, 360.0),
        ];
        glyphs.insert(0x03C8, normalize_glyph(cs, 44.0 * sb, 44.0 * sb));
    }
    // ω (omega)
    {
        let r = 136.0 + ls * 0.25;
        let cy = r - sov;
        let cs = vec![
            arc_stroke(r, cy, r, r, ls * 0.92, lh * 0.92, 152.0, 360.0),
            arc_stroke(r * 3.0 - ls * 0.8, cy, r, r, ls * 0.92, lh * 0.92, 180.0, 388.0),
            rect(r * 2.0 - ls * 0.9, cy - 12.0, r * 2.0 + ls * 0.1, xh * 0.72, false),
        ];
        glyphs.insert(0x03C9, normalize_glyph(cs, 40.0 * sb, 40.0 * sb));
    }

    // Greek accented monotonic & dialytika forms (0x0386..0x03CE, completes 0x0391..0x03C9 56/56!)
    let gr_accent = |base_cp: u32, kind: &str, is_cap: bool, map: &BTreeMap<u32, GlyphDef>| -> GlyphDef {
        let base = &map[&base_cp];
        let mut cs = base.0.clone();
        let bb = glyph_bbox(&cs).unwrap();
        let cx = (bb.0 + bb.2) * 0.5;
        let y0 = if is_cap { h + 52.0 } else { xh + 58.0 };
        let mh_g = if is_cap { 120.0 } else { 108.0 };
        let mw_g = if is_cap { hb * 0.82 } else { lh * 0.82 };
        match kind {
            "tonos" => cs.push(stroke_line((cx - 24.0, y0), (cx + 62.0, y0 + mh_g), mw_g, 0.0)),
            "dialytika" => {
                let r = (if is_cap { st } else { ls }) * 0.44;
                let dx = if is_cap { 82.0 } else { 68.0 };
                cs.push(ellipse(cx - dx, y0 + r, r, r, false));
                cs.push(ellipse(cx + dx, y0 + r, r, r, false));
            }
            "dialytika_tonos" => {
                let r = ls * 0.38;
                cs.push(ellipse(cx - 72.0, y0 + r, r, r, false));
                cs.push(ellipse(cx + 72.0, y0 + r, r, r, false));
                cs.push(stroke_line((cx - 10.0, y0 + 28.0), (cx + 38.0, y0 + 128.0), mw_g * 0.72, 0.0));
            }
            _ => {}
        }
        (cs, base.1)
    };
    let gr_acc_list: &[(u32, u32, &str, bool)] = &[
        (0x0386, 0x0391, "tonos", true),           // Ά
        (0x0388, 0x0395, "tonos", true),           // Έ
        (0x0389, 0x0397, "tonos", true),           // Ή
        (0x038A, 0x0399, "tonos", true),           // Ί
        (0x038C, 0x039F, "tonos", true),           // Ό
        (0x038E, 0x03A5, "tonos", true),           // Ύ
        (0x038F, 0x03A9, "tonos", true),           // Ώ
        (0x0390, 0x03B9, "dialytika_tonos", false),// ΐ
        (0x03AA, 0x0399, "dialytika", true),       // Ϊ
        (0x03AB, 0x03A5, "dialytika", true),       // Ϋ
        (0x03AC, 0x03B1, "tonos", false),          // ά
        (0x03AD, 0x03B5, "tonos", false),          // έ
        (0x03AE, 0x03B7, "tonos", false),          // ή
        (0x03AF, 0x03B9, "tonos", false),          // ί
        (0x03B0, 0x03C5, "dialytika_tonos", false),// ΰ
        (0x03CA, 0x03B9, "dialytika", false),      // ϊ
        (0x03CB, 0x03C5, "dialytika", false),      // ϋ
        (0x03CC, 0x03BF, "tonos", false),          // ό
        (0x03CD, 0x03C5, "tonos", false),          // ύ
        (0x03CE, 0x03C9, "tonos", false),          // ώ
    ];
    let gr_acc_built: Vec<(u32, GlyphDef)> = gr_acc_list
        .iter()
        .map(|&(dst, src, kind, is_cap)| (dst, gr_accent(src, kind, is_cap, &glyphs)))
        .collect();
    for (dst, gd) in gr_acc_built {
        glyphs.insert(dst, gd);
    }

    // -----------------------------------------------------------------------
    // 3. Cyrillic (U+0401..U+045F + Ukrainian/Belarusian essentials)
    // -----------------------------------------------------------------------
    // Homoglyphs uppercase
    glyphs.insert(0x0406, clone_u('I')); // І
    glyphs.insert(0x0410, clone_u('A')); // А
    glyphs.insert(0x0412, clone_u('B')); // В
    glyphs.insert(0x0415, clone_u('E')); // Е
    glyphs.insert(0x041A, clone_u('K')); // К
    glyphs.insert(0x041C, clone_u('M')); // М
    glyphs.insert(0x041D, clone_u('H')); // Н
    glyphs.insert(0x041E, clone_u('O')); // О
    glyphs.insert(0x0420, clone_u('P')); // Р
    glyphs.insert(0x0421, clone_u('C')); // С
    glyphs.insert(0x0422, clone_u('T')); // Т
    glyphs.insert(0x0425, clone_u('X')); // Х

    // Helper: add acute/diaeresis/breve above a base glyph
    let with_mark_top = |base: &GlyphDef, kind: &str, is_cap: bool| -> GlyphDef {
        let mut cs = base.0.clone();
        let bb = glyph_bbox(&cs).unwrap();
        let cx = (bb.0 + bb.2) * 0.5;
        let y0 = if is_cap { h + 56.0 } else { xh + 62.0 };
        let mw = if is_cap { hb * 0.84 } else { lh * 0.84 };
        match kind {
            "diaeresis" => {
                let r = (if is_cap { st } else { ls }) * 0.44;
                let dx = if is_cap { 82.0 } else { 70.0 };
                cs.push(ellipse(cx - dx, y0 + r, r, r, false));
                cs.push(ellipse(cx + dx, y0 + r, r, r, false));
            }
            "breve" => {
                let rx = if is_cap { 86.0 } else { 76.0 };
                cs.push(arc_stroke(cx, y0 + 82.0, rx, 70.0, mw * 0.76, mw * 0.76, 192.0, 348.0));
            }
            _ => {}
        }
        (cs, base.1)
    };

    glyphs.insert(0x0401, with_mark_top(&clone_u('E'), "diaeresis", true)); // Ё
    glyphs.insert(0x0407, with_mark_top(&clone_u('I'), "diaeresis", true)); // Ї
    // Є
    {
        let (mut cs, adv) = clone_u('C');
        let bb = glyph_bbox(&cs).unwrap();
        cs.push(rect(bb.0 + st * 0.5, h * 0.5 - hb * 0.46, bb.2 - 36.0, h * 0.5 + hb * 0.46, false));
        glyphs.insert(0x0404, (cs, adv));
    }
    // Ґ
    {
        let w = 408.0 + st * 0.35;
        let cs = vec![
            rect(0.0, 0.0, st, h, false),
            rect(0.0, h - hb, w, h, false),
            rect(w - st * 0.9, h - hb, w, h + 115.0, false),
        ];
        glyphs.insert(0x0490, normalize_glyph(cs, 74.0 * sb, 34.0 * sb));
    }
    // Б (Be)
    {
        let split_y = h * 0.54;
        let bowl = crate::geometry::rounded_bowl_right(0.0, 0.0, split_y, 200.0 + st * 0.45, split_y * 0.5, st, hb);
        let cs = vec![rect(0.0, 0.0, st, h, false), rect(0.0, h - hb, 440.0 + st * 0.35, h, false), bowl[0].clone(), bowl[1].clone()];
        glyphs.insert(0x0411, normalize_glyph(cs, 74.0 * sb, 44.0 * sb));
    }
    // Г (Ghe)
    glyphs.insert(0x0413, glyphs[&0x0393].clone());
    // Д (De)
    {
        let w = 520.0 + st * 0.9;
        let cs = vec![
            rect(68.0, hb - 8.0, w - 68.0, h, false),
            rect(68.0 + st, hb - 8.0, w - 68.0 - st, h - hb, true), // counter
            rect(0.0, 0.0, w, hb, false),
            rect(0.0, -110.0, st, hb, false),
            rect(w - st, -110.0, w, hb, false),
        ];
        glyphs.insert(0x0414, normalize_glyph(cs, 42.0 * sb, 42.0 * sb));
    }
    // Ж (Zhe)
    {
        let w = 680.0 + st * 0.8;
        let cx = w * 0.5;
        let cs = vec![
            rect(cx - st * 0.5, 0.0, cx + st * 0.5, h, false),
            stroke_diag_hcut((dg * 0.55, h), (cx, h * 0.42), dg * 0.92),
            stroke_diag_hcut((cx, h * 0.58), (dg * 0.55, 0.0), dg * 0.92),
            stroke_diag_hcut((w - dg * 0.55, h), (cx, h * 0.42), dg * 0.92),
            stroke_diag_hcut((cx, h * 0.58), (w - dg * 0.55, 0.0), dg * 0.92),
        ];
        glyphs.insert(0x0416, normalize_glyph(cs, 28.0 * sb, 28.0 * sb));
    }
    // З (Ze)
    {
        let rt = 166.0 + st * 0.28;
        let rb = 190.0 + st * 0.28;
        let cx = rb;
        let cs = vec![
            arc_stroke(cx, h + ov - rt, rt, rt, st, hb, -98.0, 152.0),
            arc_stroke(cx, rb - ov, rb, rb, st, hb, -158.0, 98.0),
        ];
        glyphs.insert(0x0417, normalize_glyph(cs, 42.0 * sb, 46.0 * sb));
    }
    // И (I) & Й (Short I)
    {
        let w = 505.0 + st * 1.05;
        let cs = vec![
            rect(0.0, 0.0, st, h, false),
            rect(w - st, 0.0, w, h, false),
            stroke_diag_hcut((st * 0.52, 0.0), (w - st * 0.52, h), dg * 0.98),
        ];
        let gd = normalize_glyph(cs, 74.0 * sb, 74.0 * sb);
        glyphs.insert(0x0419, with_mark_top(&gd, "breve", true));
        glyphs.insert(0x0418, gd);
    }
    // Л (El)
    {
        let w = 480.0 + st * 0.9;
        let cs = vec![
            rect(w - st, 0.0, w, h, false),
            rect(104.0, h - hb, w, h, false),
            stroke_diag_hcut((104.0 + st * 0.4, h), (dg * 0.55, 0.0), dg * 0.94),
        ];
        glyphs.insert(0x041B, normalize_glyph(cs, 42.0 * sb, 74.0 * sb));
    }
    // П (Pe)
    glyphs.insert(0x041F, glyphs[&0x03A0].clone());
    // У (U)
    {
        let w = 490.0 + st * 0.45;
        let cs = vec![
            stroke_diag_hcut((dg * 0.55, h), (w * 0.52, h * 0.28), dg),
            stroke_diag_hcut((w - dg * 0.55, h), (dg * 1.05, 0.0), dg),
        ];
        glyphs.insert(0x0423, normalize_glyph(cs, 24.0 * sb, 22.0 * sb));
        let u_def = glyphs[&0x0423].clone();
        glyphs.insert(0x040E, with_mark_top(&u_def, "breve", true)); // Ў (Belarusian)
    }
    // Ф (Ef)
    glyphs.insert(0x0424, glyphs[&0x03A6].clone());
    // Ц (Tse)
    {
        let w = 490.0 + st * 1.1;
        let cs = vec![
            rect(0.0, 0.0, st, h, false),
            rect(w - st, 0.0, w, h, false),
            rect(0.0, 0.0, w + 64.0, hb, false),
            rect(w + 64.0 - st * 0.9, -110.0, w + 64.0, hb, false),
        ];
        glyphs.insert(0x0426, normalize_glyph(cs, 74.0 * sb, 36.0 * sb));
    }
    // Ч (Che)
    {
        let w = 468.0 + st * 0.9;
        let cs = vec![
            rect(w - st, 0.0, w, h, false),
            rect(0.0, h * 0.44, st, h, false),
            rect(0.0, h * 0.36, w, h * 0.36 + hb, false),
        ];
        glyphs.insert(0x0427, normalize_glyph(cs, 56.0 * sb, 74.0 * sb));
    }
    // Ш (Sha) & Щ (Shcha)
    {
        let w = 680.0 + st * 1.2;
        let cx = w * 0.5;
        let mut cs = vec![
            rect(0.0, 0.0, st, h, false),
            rect(cx - st * 0.5, 0.0, cx + st * 0.5, h, false),
            rect(w - st, 0.0, w, h, false),
            rect(0.0, 0.0, w, hb, false),
        ];
        glyphs.insert(0x0428, normalize_glyph(cs.clone(), 74.0 * sb, 74.0 * sb));
        cs.push(rect(0.0, 0.0, w + 64.0, hb, false));
        cs.push(rect(w + 64.0 - st * 0.9, -110.0, w + 64.0, hb, false));
        glyphs.insert(0x0429, normalize_glyph(cs, 74.0 * sb, 36.0 * sb));
    }
    // Ъ (Hard sign), Ы (Yeru), Ь (Soft sign)
    {
        let bowl = crate::geometry::rounded_bowl_right(110.0, 0.0, h * 0.56, 260.0 + st * 0.4, h * 0.28, st, hb);
        let cs_soft = vec![bowl[0].clone(), bowl[1].clone(), rect(110.0, 0.0, 110.0 + st, h, false)];
        let soft = normalize_glyph(cs_soft, 74.0 * sb, 44.0 * sb);
        let mut hard = soft.0.clone();
        hard.push(rect(-64.0, h - hb, 110.0, h, false));
        glyphs.insert(0x042A, normalize_glyph(hard, 34.0 * sb, 44.0 * sb));
        let mut yeru = soft.0.clone();
        let bb = glyph_bbox(&yeru).unwrap();
        yeru.push(rect(bb.2 + 78.0, 0.0, bb.2 + 78.0 + st, h, false));
        glyphs.insert(0x042B, normalize_glyph(yeru, 74.0 * sb, 74.0 * sb));
        glyphs.insert(0x042C, soft);
    }
    // Э (E)
    {
        let rx = h * 0.5 + ov;
        let ry = h * 0.5 + ov;
        let mut cs = vec![arc_stroke(rx, h * 0.5, rx, ry, st, hb, -134.0, 134.0)];
        cs.push(rect(rx * 0.26, h * 0.5 - hb * 0.46, rx * 1.92, h * 0.5 + hb * 0.46, false));
        glyphs.insert(0x042D, normalize_glyph(cs, 38.0 * sb, 50.0 * sb));
    }
    // Ю (Yu)
    {
        let rx = h * 0.36;
        let ry = h * 0.5 + ov;
        let mut cs = ring(220.0 + rx, h * 0.5, rx, ry, st * 0.96, hb * 0.96);
        cs.push(rect(0.0, 0.0, st, h, false));
        cs.push(rect(0.0, h * 0.5 - hb * 0.45, 220.0 + st, h * 0.5 + hb * 0.45, false));
        glyphs.insert(0x042E, normalize_glyph(cs, 74.0 * sb, 50.0 * sb));
    }
    // Я (Ya)
    {
        let w = 480.0 + st * 0.55;
        let bowl_y0 = h * 0.435;
        let ry = (h - bowl_y0) * 0.5;
        let rx = ry * 0.94;
        let right_x = w;
        // Mirrored right-stem R
        let b_out = arc_stroke(right_x - 190.0, bowl_y0 + ry, rx, ry, st, hb, 90.0, 270.0);
        let top_bar = rect(right_x - 190.0, h - hb, right_x, h, false);
        let mid_bar = rect(right_x - 190.0, bowl_y0, right_x, bowl_y0 + hb, false);
        let stem_c = rect(right_x - st, 0.0, right_x, h, false);
        let leg = stroke_diag_hcut((right_x - 180.0, bowl_y0 + hb * 0.45), (dg * 0.56, 0.0), dg * 0.96);
        glyphs.insert(0x042F, normalize_glyph(vec![b_out, top_bar, mid_bar, stem_c, leg], 34.0 * sb, 74.0 * sb));
    }

    // Cyrillic lowercase homoglyphs
    glyphs.insert(0x0430, clone_l('a')); // а
    glyphs.insert(0x0435, clone_l('e')); // е
    glyphs.insert(0x043E, clone_l('o')); // о
    glyphs.insert(0x0440, clone_l('p')); // р
    glyphs.insert(0x0441, clone_l('c')); // с
    glyphs.insert(0x0443, clone_l('y')); // у
    glyphs.insert(0x0445, clone_l('x')); // х
    glyphs.insert(0x0456, clone_l('i')); // і
    glyphs.insert(0x0451, with_mark_top(&clone_l('e'), "diaeresis", false)); // ё
    glyphs.insert(0x0457, with_mark_top(&clone_l('i'), "diaeresis", false)); // ї
    glyphs.insert(0x045E, with_mark_top(&clone_l('y'), "breve", false)); // ў (Belarusian)
    // є
    {
        let (mut cs, adv) = clone_l('c');
        let bb = glyph_bbox(&cs).unwrap();
        cs.push(rect(bb.0 + ls * 0.5, xh * 0.5 - lh * 0.45, bb.2 - 22.0, xh * 0.5 + lh * 0.45, false));
        glyphs.insert(0x0454, (cs, adv));
    }
    // ґ
    {
        let w = 310.0 + ls * 0.35;
        let cs = vec![
            rect(0.0, 0.0, ls, xh, false),
            rect(0.0, xh - lh, w, xh, false),
            rect(w - ls * 0.9, xh - lh, w, xh + 88.0, false),
        ];
        glyphs.insert(0x0491, normalize_glyph(cs, 62.0 * sb, 30.0 * sb));
    }
    // Cyrillic lowercase scaled small-cap/x-height forms matching geometric sans tradition
    let lc_defs: &[(u32, u32, f64)] = &[
        (0x0432, 0x0412, 0.78), // в
        (0x0433, 0x0413, 0.78), // г
        (0x0434, 0x0414, 0.78), // д
        (0x0436, 0x0416, 0.78), // ж
        (0x0437, 0x0417, 0.78), // з
        (0x0438, 0x0418, 0.80), // и
        (0x043A, 0x041A, 0.78), // к
        (0x043B, 0x041B, 0.78), // л
        (0x043C, 0x041C, 0.80), // м
        (0x043D, 0x041D, 0.80), // н
        (0x043F, 0x041F, 0.80), // п
        (0x0442, 0x0422, 0.82), // т
        (0x0444, 0x0424, 0.80), // ф
        (0x0446, 0x0426, 0.80), // ц
        (0x0447, 0x0427, 0.80), // ч
        (0x0448, 0x0428, 0.80), // ш
        (0x0449, 0x0429, 0.80), // щ
        (0x044A, 0x042A, 0.80), // ъ
        (0x044B, 0x042B, 0.80), // ы
        (0x044C, 0x042C, 0.80), // ь
        (0x044D, 0x042D, 0.80), // э
        (0x044E, 0x042E, 0.80), // ю
        (0x044F, 0x042F, 0.80), // я
    ];
    let lc_built: Vec<(u32, GlyphDef)> = lc_defs
        .iter()
        .map(|&(dst, src, sx)| {
            let sc = scale_contours(&glyphs[&src].0, sx, xh / h, 0.0, 0.0);
            (dst, normalize_glyph(sc, 48.0 * sb, 48.0 * sb))
        })
        .collect();
    for (dst, gd) in lc_built {
        if dst == 0x0438 {
            glyphs.insert(0x0439, with_mark_top(&gd, "breve", false)); // й
        }
        glyphs.insert(dst, gd);
    }
    // True taller ascender for lowercase б (0x0431)
    {
        let rx = xh * 0.48 + sov * 0.6;
        let ry = xh * 0.5 + sov;
        let mut cs = ring(rx, xh * 0.5, rx, ry, ls, lh);
        cs.push(arc_stroke(rx * 1.05, xh * 0.90, rx * 1.05, asc - xh * 0.90, ls * 0.94, lh * 0.94, 88.0, 210.0));
        cs.push(rect(rx * 1.02, asc - lh, rx * 1.88, asc, false));
        glyphs.insert(0x0431, normalize_glyph(cs, 48.0 * sb, 48.0 * sb));
    }

    // -----------------------------------------------------------------------
    // 4. Vietnamese (Ơơ, Ưư + U+1EA0..U+1EF9)
    // -----------------------------------------------------------------------
    let add_horn = |base: &GlyphDef, is_cap: bool| -> GlyphDef {
        let mut cs = base.0.clone();
        let bb = glyph_bbox(&cs).unwrap();
        let top = if is_cap { h } else { xh };
        let r = if is_cap { 72.0 } else { 60.0 };
        let t = if is_cap { hb * 0.78 } else { lh * 0.80 };
        cs.push(arc_stroke(bb.2 - r * 0.25, top - r * 0.35, r, r * 1.05, t, t, -40.0, 88.0));
        (cs, base.1 + (r * 0.65) as i32)
    };
    let o_horn = add_horn(&clone_u('O'), true);
    let o_horn_l = add_horn(&clone_l('o'), false);
    let u_horn = add_horn(&clone_u('U'), true);
    let u_horn_l = add_horn(&clone_l('u'), false);
    glyphs.insert(0x01A0, o_horn.clone());
    glyphs.insert(0x01A1, o_horn_l.clone());
    glyphs.insert(0x01AF, u_horn.clone());
    glyphs.insert(0x01B0, u_horn_l.clone());

    let add_vn = |base: &GlyphDef, is_cap: bool, top_kind: &str, dot_below: bool| -> GlyphDef {
        let mut cs = base.0.clone();
        let bb = glyph_bbox(&cs).unwrap();
        let cx = (bb.0 + bb.2) * 0.5;
        let top = if is_cap { h } else { xh };
        let mw_l = if is_cap { hb * 0.80 } else { lh * 0.80 };
        let r_d = (if is_cap { st } else { ls }) * 0.44;
        if dot_below {
            cs.push(ellipse(cx, -76.0, r_d, r_d, false));
        }
        let y0 = top + if is_cap { 52.0 } else { 58.0 };
        let mh_v = if is_cap { 118.0 } else { 108.0 };
        match top_kind {
            "" => {}
            "grave" => cs.push(stroke_line((cx + 28.0, y0), (cx - 64.0, y0 + mh_v), mw_l, 0.0)),
            "acute" => cs.push(stroke_line((cx - 28.0, y0), (cx + 64.0, y0 + mh_v), mw_l, 0.0)),
            "hook" => cs.extend(hook_above(cx, y0, if is_cap { 1.0 } else { 0.90 })),
            "tilde" => cs.push(tilde_wave(cx, y0 + mh_v * 0.45, if is_cap { 98.0 } else { 88.0 }, 32.0, mw_l * 0.78)),
            "circ" => {
                cs.push(stroke_line((cx - 90.0, y0), (cx, y0 + mh_v), mw_l * 0.88, 0.0));
                cs.push(stroke_line((cx, y0 + mh_v), (cx + 90.0, y0), mw_l * 0.88, 0.0));
            }
            "circ_acute" => {
                cs.push(stroke_line((cx - 82.0, y0), (cx, y0 + 82.0), mw_l * 0.82, 0.0));
                cs.push(stroke_line((cx, y0 + 82.0), (cx + 82.0, y0), mw_l * 0.82, 0.0));
                cs.push(stroke_line((cx + 28.0, y0 + 54.0), (cx + 96.0, y0 + 132.0), mw_l * 0.76, 0.0));
            }
            "circ_grave" => {
                cs.push(stroke_line((cx - 82.0, y0), (cx, y0 + 82.0), mw_l * 0.82, 0.0));
                cs.push(stroke_line((cx, y0 + 82.0), (cx + 82.0, y0), mw_l * 0.82, 0.0));
                cs.push(stroke_line((cx - 28.0, y0 + 54.0), (cx - 96.0, y0 + 132.0), mw_l * 0.76, 0.0));
            }
            "circ_hook" => {
                cs.push(stroke_line((cx - 82.0, y0), (cx, y0 + 82.0), mw_l * 0.82, 0.0));
                cs.push(stroke_line((cx, y0 + 82.0), (cx + 82.0, y0), mw_l * 0.82, 0.0));
                cs.extend(hook_above(cx + 40.0, y0 + 68.0, 0.72));
            }
            "circ_tilde" => {
                cs.push(stroke_line((cx - 82.0, y0), (cx, y0 + 82.0), mw_l * 0.82, 0.0));
                cs.push(stroke_line((cx, y0 + 82.0), (cx + 82.0, y0), mw_l * 0.82, 0.0));
                cs.push(tilde_wave(cx, y0 + 128.0, 82.0, 26.0, mw_l * 0.68));
            }
            "breve_acute" => {
                cs.push(arc_stroke(cx, y0 + 70.0, 74.0, 62.0, mw_l * 0.72, mw_l * 0.72, 192.0, 348.0));
                cs.push(stroke_line((cx - 18.0, y0 + 62.0), (cx + 48.0, y0 + 138.0), mw_l * 0.74, 0.0));
            }
            "breve_grave" => {
                cs.push(arc_stroke(cx, y0 + 70.0, 74.0, 62.0, mw_l * 0.72, mw_l * 0.72, 192.0, 348.0));
                cs.push(stroke_line((cx + 18.0, y0 + 62.0), (cx - 48.0, y0 + 138.0), mw_l * 0.74, 0.0));
            }
            "breve_hook" => {
                cs.push(arc_stroke(cx, y0 + 70.0, 74.0, 62.0, mw_l * 0.72, mw_l * 0.72, 192.0, 348.0));
                cs.extend(hook_above(cx, y0 + 72.0, 0.72));
            }
            "breve_tilde" => {
                cs.push(arc_stroke(cx, y0 + 70.0, 74.0, 62.0, mw_l * 0.72, mw_l * 0.72, 192.0, 348.0));
                cs.push(tilde_wave(cx, y0 + 126.0, 80.0, 26.0, mw_l * 0.68));
            }
            "breve_dot" => {
                cs.push(arc_stroke(cx, y0 + 70.0, 74.0, 62.0, mw_l * 0.72, mw_l * 0.72, 192.0, 348.0));
            }
            _ => {}
        }
        (cs, base.1)
    };

    // Full Vietnamese block U+1EA0..U+1EF9 (all 90 codepoints!)
    let vn_a_u = clone_u('A'); let vn_a_l = clone_l('a');
    let vn_e_u = clone_u('E'); let vn_e_l = clone_l('e');
    let vn_i_u = clone_u('I');
    let vn_i_l: GlyphDef = (
        lower[&'i'].0.iter().filter(|c| glyph_bbox(std::slice::from_ref(*c)).map_or(false, |b| b.1 < xh * 0.5)).cloned().collect(),
        lower[&'i'].1,
    );
    let vn_o_u = clone_u('O'); let vn_o_l = clone_l('o');
    let vn_u_u = clone_u('U'); let vn_u_l = clone_l('u');
    let vn_y_u = clone_u('Y'); let vn_y_l = clone_l('y');

    let vn_table: &[(u32, &GlyphDef, bool, &str, bool)] = &[
        (0x1EA0, &vn_a_u, true, "", true), (0x1EA1, &vn_a_l, false, "", true),
        (0x1EA2, &vn_a_u, true, "hook", false), (0x1EA3, &vn_a_l, false, "hook", false),
        (0x1EA4, &vn_a_u, true, "circ_acute", false), (0x1EA5, &vn_a_l, false, "circ_acute", false),
        (0x1EA6, &vn_a_u, true, "circ_grave", false), (0x1EA7, &vn_a_l, false, "circ_grave", false),
        (0x1EA8, &vn_a_u, true, "circ_hook", false), (0x1EA9, &vn_a_l, false, "circ_hook", false),
        (0x1EAA, &vn_a_u, true, "circ_tilde", false), (0x1EAB, &vn_a_l, false, "circ_tilde", false),
        (0x1EAC, &vn_a_u, true, "circ", true), (0x1EAD, &vn_a_l, false, "circ", true),
        (0x1EAE, &vn_a_u, true, "breve_acute", false), (0x1EAF, &vn_a_l, false, "breve_acute", false),
        (0x1EB0, &vn_a_u, true, "breve_grave", false), (0x1EB1, &vn_a_l, false, "breve_grave", false),
        (0x1EB2, &vn_a_u, true, "breve_hook", false), (0x1EB3, &vn_a_l, false, "breve_hook", false),
        (0x1EB4, &vn_a_u, true, "breve_tilde", false), (0x1EB5, &vn_a_l, false, "breve_tilde", false),
        (0x1EB6, &vn_a_u, true, "breve_dot", true), (0x1EB7, &vn_a_l, false, "breve_dot", true),
        (0x1EB8, &vn_e_u, true, "", true), (0x1EB9, &vn_e_l, false, "", true),
        (0x1EBA, &vn_e_u, true, "hook", false), (0x1EBB, &vn_e_l, false, "hook", false),
        (0x1EBC, &vn_e_u, true, "tilde", false), (0x1EBD, &vn_e_l, false, "tilde", false),
        (0x1EBE, &vn_e_u, true, "circ_acute", false), (0x1EBF, &vn_e_l, false, "circ_acute", false),
        (0x1EC0, &vn_e_u, true, "circ_grave", false), (0x1EC1, &vn_e_l, false, "circ_grave", false),
        (0x1EC2, &vn_e_u, true, "circ_hook", false), (0x1EC3, &vn_e_l, false, "circ_hook", false),
        (0x1EC4, &vn_e_u, true, "circ_tilde", false), (0x1EC5, &vn_e_l, false, "circ_tilde", false),
        (0x1EC6, &vn_e_u, true, "circ", true), (0x1EC7, &vn_e_l, false, "circ", true),
        (0x1EC8, &vn_i_u, true, "hook", false), (0x1EC9, &vn_i_l, false, "hook", false),
        (0x1ECA, &vn_i_u, true, "", true), (0x1ECB, &vn_i_l, false, "", true),
        (0x1ECC, &vn_o_u, true, "", true), (0x1ECD, &vn_o_l, false, "", true),
        (0x1ECE, &vn_o_u, true, "hook", false), (0x1ECF, &vn_o_l, false, "hook", false),
        (0x1ED0, &vn_o_u, true, "circ_acute", false), (0x1ED1, &vn_o_l, false, "circ_acute", false),
        (0x1ED2, &vn_o_u, true, "circ_grave", false), (0x1ED3, &vn_o_l, false, "circ_grave", false),
        (0x1ED4, &vn_o_u, true, "circ_hook", false), (0x1ED5, &vn_o_l, false, "circ_hook", false),
        (0x1ED6, &vn_o_u, true, "circ_tilde", false), (0x1ED7, &vn_o_l, false, "circ_tilde", false),
        (0x1ED8, &vn_o_u, true, "circ", true), (0x1ED9, &vn_o_l, false, "circ", true),
        (0x1EDA, &o_horn, true, "acute", false), (0x1EDB, &o_horn_l, false, "acute", false),
        (0x1EDC, &o_horn, true, "grave", false), (0x1EDD, &o_horn_l, false, "grave", false),
        (0x1EDE, &o_horn, true, "hook", false), (0x1EDF, &o_horn_l, false, "hook", false),
        (0x1EE0, &o_horn, true, "tilde", false), (0x1EE1, &o_horn_l, false, "tilde", false),
        (0x1EE2, &o_horn, true, "", true), (0x1EE3, &o_horn_l, false, "", true),
        (0x1EE4, &vn_u_u, true, "", true), (0x1EE5, &vn_u_l, false, "", true),
        (0x1EE6, &vn_u_u, true, "hook", false), (0x1EE7, &vn_u_l, false, "hook", false),
        (0x1EE8, &u_horn, true, "acute", false), (0x1EE9, &u_horn_l, false, "acute", false),
        (0x1EEA, &u_horn, true, "grave", false), (0x1EEB, &u_horn_l, false, "grave", false),
        (0x1EEC, &u_horn, true, "hook", false), (0x1EED, &u_horn_l, false, "hook", false),
        (0x1EEE, &u_horn, true, "tilde", false), (0x1EEF, &u_horn_l, false, "tilde", false),
        (0x1EF0, &u_horn, true, "", true), (0x1EF1, &u_horn_l, false, "", true),
        (0x1EF2, &vn_y_u, true, "grave", false), (0x1EF3, &vn_y_l, false, "grave", false),
        (0x1EF4, &vn_y_u, true, "", true), (0x1EF5, &vn_y_l, false, "", true),
        (0x1EF6, &vn_y_u, true, "hook", false), (0x1EF7, &vn_y_l, false, "hook", false),
        (0x1EF8, &vn_y_u, true, "tilde", false), (0x1EF9, &vn_y_l, false, "tilde", false),
    ];
    for &(cp, base, is_cap, top_kind, dot_below) in vn_table {
        glyphs.insert(cp, add_vn(base, is_cap, top_kind, dot_below));
    }

    ScriptsOutput { combining_marks, glyphs }
}
