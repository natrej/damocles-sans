//! Standalone marks, redesigned Latin-1 specials (Þ, ß, ð, Æ, æ, Ð, Ø, ø, þ),
//! full Latin Extended-A (U+0100..U+017F), Romanian (ȘșȚț), Ÿ, ẞ, dotlessi/dotlessj,
//! and TrueType composite glyph recipes (v0.200).

use std::collections::BTreeMap;

use crate::geometry::{
    arc_stroke, ellipse, glyph_bbox, normalize_glyph, rect, ring, scale_contours, shift_contours,
    stroke_diag_hcut, stroke_line, tilde_wave, GlyphContours, GlyphDef,
};
use crate::metrics::{ASCENDER, CAP_HEIGHT, DESCENDER, OVERSHOOT, WeightSpec, X_HEIGHT};

#[derive(Debug, Clone, Copy)]
pub enum MarkKind {
    GraveCap,
    AcuteCap,
    CircumflexCap,
    TildeCap,
    DiaeresisCap,
    RingCap,
    MacronCap,
    BreveCap,
    DotAboveCap,
    CaronCap,
    HungarumlautCap,
    GraveLc,
    AcuteLc,
    CircumflexLc,
    TildeLc,
    DiaeresisLc,
    RingLc,
    MacronLc,
    BreveLc,
    DotAboveLc,
    CaronLc,
    HungarumlautLc,
    Cedilla,
    CommaBelow,
    Ogonek,
}

impl MarkKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::GraveCap => "grave.cap",
            Self::AcuteCap => "acute.cap",
            Self::CircumflexCap => "circumflex.cap",
            Self::TildeCap => "tilde.cap",
            Self::DiaeresisCap => "dieresis.cap",
            Self::RingCap => "ring.cap",
            Self::MacronCap => "macron.cap",
            Self::BreveCap => "breve.cap",
            Self::DotAboveCap => "dotaccent.cap",
            Self::CaronCap => "caron.cap",
            Self::HungarumlautCap => "hungarumlaut.cap",
            Self::GraveLc => "grave.lc",
            Self::AcuteLc => "acute.lc",
            Self::CircumflexLc => "circumflex.lc",
            Self::TildeLc => "tilde.lc",
            Self::DiaeresisLc => "dieresis.lc",
            Self::RingLc => "ring.lc",
            Self::MacronLc => "macron.lc",
            Self::BreveLc => "breve.lc",
            Self::DotAboveLc => "dotaccent.lc",
            Self::CaronLc => "caron.lc",
            Self::HungarumlautLc => "hungarumlaut.lc",
            Self::Cedilla => "cedilla.mark",
            Self::CommaBelow => "commabelow.mark",
            Self::Ogonek => "ogonek.mark",
        }
    }

    pub fn all() -> &'static [MarkKind] {
        &[
            Self::GraveCap,
            Self::AcuteCap,
            Self::CircumflexCap,
            Self::TildeCap,
            Self::DiaeresisCap,
            Self::RingCap,
            Self::MacronCap,
            Self::BreveCap,
            Self::DotAboveCap,
            Self::CaronCap,
            Self::HungarumlautCap,
            Self::GraveLc,
            Self::AcuteLc,
            Self::CircumflexLc,
            Self::TildeLc,
            Self::DiaeresisLc,
            Self::RingLc,
            Self::MacronLc,
            Self::BreveLc,
            Self::DotAboveLc,
            Self::CaronLc,
            Self::HungarumlautLc,
            Self::Cedilla,
            Self::CommaBelow,
            Self::Ogonek,
        ]
    }
}

/// Recipe for a TrueType composite glyph referencing a base codepoint and a mark glyph.
#[derive(Debug, Clone, Copy)]
pub struct CompositeRecipe {
    pub codepoint: u32,
    pub base_cp: u32,
    pub mark: MarkKind,
}

pub struct DiacriticsOutput {
    /// Standalone unencoded mark glyphs centered at x = 0 around their optical vertical anchor.
    pub marks: Vec<(MarkKind, GlyphContours)>,
    /// Standalone drawn glyphs (special letters like Æ, Œ, ß, ẞ, ð, Ð, Ø, ø, Ł, ł, Đ, đ, Ħ, ħ, Ŧ, ŧ, etc.)
    pub simples: BTreeMap<u32, GlyphDef>,
    /// TrueType composite glyphs referencing base + mark GIDs.
    pub composites: Vec<CompositeRecipe>,
}

pub fn build_diacritics_v2(
    spec: &WeightSpec,
    upper: &BTreeMap<char, GlyphDef>,
    lower: &BTreeMap<char, GlyphDef>,
) -> DiacriticsOutput {
    let h = CAP_HEIGHT as f64;
    let xh = X_HEIGHT as f64;
    let asc = ASCENDER as f64;
    let desc = DESCENDER as f64;
    let ov = OVERSHOOT;
    let st = spec.stem;
    let hb = spec.hbar;
    let dg = spec.diag;
    let l_st = spec.l_stem;
    let l_hb = spec.l_hbar;
    let l_dg = spec.l_diag;
    let sb = spec.sb_scale;

    // 1. Standalone mark outlines (horizontally centered at x = 0!)
    let build_mark = |mk: MarkKind| -> GlyphContours {
        let is_cap = matches!(
            mk,
            MarkKind::GraveCap
                | MarkKind::AcuteCap
                | MarkKind::CircumflexCap
                | MarkKind::TildeCap
                | MarkKind::DiaeresisCap
                | MarkKind::RingCap
                | MarkKind::MacronCap
                | MarkKind::BreveCap
                | MarkKind::DotAboveCap
                | MarkKind::CaronCap
                | MarkKind::HungarumlautCap
        );
        let y0 = if is_cap { h + 56.0 } else { xh + 62.0 };
        let mh = if is_cap { 128.0 } else { 118.0 };
        let mw = if is_cap { hb * 0.84 } else { l_hb * 0.86 };
        match mk {
            MarkKind::AcuteCap | MarkKind::AcuteLc => {
                vec![stroke_line((-32.0, y0), (74.0, y0 + mh), mw, 0.0)]
            }
            MarkKind::GraveCap | MarkKind::GraveLc => {
                vec![stroke_line((32.0, y0), (-74.0, y0 + mh), mw, 0.0)]
            }
            MarkKind::CircumflexCap | MarkKind::CircumflexLc => vec![
                stroke_line((-98.0, y0), (0.0, y0 + mh), mw * 0.90, 0.0),
                stroke_line((0.0, y0 + mh), (98.0, y0), mw * 0.90, 0.0),
            ],
            MarkKind::CaronCap | MarkKind::CaronLc => vec![
                stroke_line((-98.0, y0 + mh), (0.0, y0), mw * 0.90, 0.0),
                stroke_line((0.0, y0), (98.0, y0 + mh), mw * 0.90, 0.0),
            ],
            MarkKind::TildeCap | MarkKind::TildeLc => {
                vec![tilde_wave(0.0, y0 + mh * 0.45, if is_cap { 108.0 } else { 98.0 }, 38.0, mw * 0.78)]
            }
            MarkKind::DiaeresisCap | MarkKind::DiaeresisLc => {
                let r = (if is_cap { st } else { l_st }) * 0.46;
                let dx = if is_cap { 84.0 } else { 74.0 };
                vec![ellipse(-dx, y0 + r, r, r, false), ellipse(dx, y0 + r, r, r, false)]
            }
            MarkKind::RingCap | MarkKind::RingLc => {
                let r = if is_cap { 66.0 } else { 60.0 };
                ring(0.0, y0 + r - 8.0, r, r, mw * 0.62, mw * 0.62)
            }
            MarkKind::MacronCap | MarkKind::MacronLc => {
                let hw = if is_cap { 112.0 } else { 100.0 };
                vec![rect(-hw, y0 + 24.0, hw, y0 + 24.0 + mw * 0.78, false)]
            }
            MarkKind::BreveCap | MarkKind::BreveLc => {
                let rx = if is_cap { 88.0 } else { 80.0 };
                vec![arc_stroke(0.0, y0 + 82.0, rx, 74.0, mw * 0.76, mw * 0.76, 192.0, 348.0)]
            }
            MarkKind::DotAboveCap | MarkKind::DotAboveLc => {
                let r = (if is_cap { st } else { l_st }) * 0.50;
                vec![ellipse(0.0, y0 + r, r, r, false)]
            }
            MarkKind::HungarumlautCap | MarkKind::HungarumlautLc => vec![
                stroke_line((-74.0, y0), (-2.0, y0 + mh), mw * 0.78, 0.0),
                stroke_line((2.0, y0), (74.0, y0 + mh), mw * 0.78, 0.0),
            ],
            MarkKind::Cedilla => vec![
                stroke_line((0.0, 2.0), (-22.0, -76.0), l_hb * 0.68, 0.0),
                arc_stroke(-10.0, -108.0, 56.0, 52.0, l_hb * 0.60, l_hb * 0.60, -135.0, 68.0),
            ],
            MarkKind::CommaBelow => vec![
                ellipse(4.0, -72.0, l_hb * 0.42, l_hb * 0.42, false),
                stroke_line((10.0, -76.0), (-18.0, -158.0), l_hb * 0.58, 0.0),
            ],
            MarkKind::Ogonek => vec![
                arc_stroke(24.0, -68.0, 58.0, 72.0, l_hb * 0.66, l_hb * 0.66, 128.0, 285.0),
            ],
        }
    };

    let marks: Vec<(MarkKind, GlyphContours)> =
        MarkKind::all().iter().map(|&mk| (mk, build_mark(mk))).collect();

    // 2. Drawn simple glyphs (special letters & base dotless forms)
    let mut simples = BTreeMap::new();

    // Dotless i (ı U+0131) & Dotless j (ȷ U+0237)
    let dotless_i: GlyphContours = lower[&'i']
        .0
        .iter()
        .filter(|c| glyph_bbox(std::slice::from_ref(*c)).map_or(false, |b| b.1 < xh * 0.5))
        .cloned()
        .collect();
    simples.insert(0x0131, (dotless_i.clone(), lower[&'i'].1));
    let dotless_j: GlyphContours = lower[&'j']
        .0
        .iter()
        .filter(|c| glyph_bbox(std::slice::from_ref(*c)).map_or(false, |b| b.1 < xh * 0.5))
        .cloned()
        .collect();
    simples.insert(0x0237, (dotless_j, lower[&'j'].1));

    // Æ (U+00C6) — fused geometric AE ligature
    {
        let mut cs = scale_contours(&upper[&'A'].0, 0.80, 1.0, 0.0, 0.0);
        let a_bb = glyph_bbox(&cs).unwrap();
        let e_cs = shift_contours(&upper[&'E'].0, a_bb.2 - st * 1.15, 0.0);
        cs.extend(e_cs);
        simples.insert(0x00C6, normalize_glyph(cs, 22.0 * sb, 46.0 * sb));
    }
    // æ (U+00E6) — fused geometric ae ligature
    {
        let mut cs = lower[&'a'].0.clone();
        let a_bb = glyph_bbox(&cs).unwrap();
        let e_cs = shift_contours(&lower[&'e'].0, a_bb.2 - l_st * 1.45, 0.0);
        cs.extend(e_cs);
        simples.insert(0x00E6, normalize_glyph(cs, 46.0 * sb, 44.0 * sb));
    }
    // Œ (U+0152) — fused geometric OE ligature
    {
        let mut cs = upper[&'O'].0.clone();
        let o_bb = glyph_bbox(&cs).unwrap();
        let e_cs = shift_contours(&upper[&'E'].0, o_bb.2 - st * 1.95, 0.0);
        cs.extend(e_cs);
        simples.insert(0x0152, normalize_glyph(cs, 48.0 * sb, 46.0 * sb));
    }
    // œ (U+0153) — fused geometric oe ligature
    {
        let mut cs = lower[&'o'].0.clone();
        let o_bb = glyph_bbox(&cs).unwrap();
        let e_cs = shift_contours(&lower[&'e'].0, o_bb.2 - l_st * 1.65, 0.0);
        cs.extend(e_cs);
        simples.insert(0x0153, normalize_glyph(cs, 46.0 * sb, 44.0 * sb));
    }
    // Ð (U+00D0 Eth) & Đ (U+0110 D with stroke)
    {
        let (mut cs, adv) = upper[&'D'].clone();
        cs.push(rect(-22.0, h * 0.46, 290.0, h * 0.46 + hb * 0.84, false));
        simples.insert(0x00D0, (cs.clone(), adv));
        simples.insert(0x0110, (cs, adv));
    }
    // đ (U+0111 d with stroke)
    {
        let (mut cs, adv) = lower[&'d'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        cs.push(rect(bb.2 - 220.0, xh + 95.0, bb.2 + 34.0, xh + 95.0 + l_hb * 0.78, false));
        simples.insert(0x0111, (cs, adv));
    }
    // Ø (U+00D8)
    {
        let (mut cs, adv) = upper[&'O'].clone();
        let obb = glyph_bbox(&cs).unwrap();
        cs.push(stroke_diag_hcut((obb.2 - 25.0, h + 55.0), (obb.0 + 25.0, -55.0), dg * 0.72));
        simples.insert(0x00D8, (cs, adv));
    }
    // ø (U+00F8)
    {
        let (mut cs, adv) = lower[&'o'].clone();
        let obb = glyph_bbox(&cs).unwrap();
        cs.push(stroke_diag_hcut((obb.2 - 12.0, xh + 52.0), (obb.0 + 12.0, -52.0), l_dg * 0.72));
        simples.insert(0x00F8, (cs, adv));
    }
    // Þ (U+00DE Thorn) — unmistakably Thorn: full-height stem + LOWERED centered bowl (not P!)
    {
        let stem_c = rect(0.0, 0.0, st, h, false);
        let bowl_y0 = h * 0.21;
        let bowl_y1 = h * 0.77;
        let ry = (bowl_y1 - bowl_y0) * 0.5;
        let rx = ry * 1.02;
        let x_str = 165.0 + st * 0.5;
        let bowl = crate::geometry::rounded_bowl_right(0.0, bowl_y0, bowl_y1, x_str, rx, st, hb);
        simples.insert(
            0x00DE,
            normalize_glyph(vec![stem_c, bowl[0].clone(), bowl[1].clone()], 74.0 * sb, 44.0 * sb),
        );
    }
    // þ (U+00FE thorn)
    {
        let (mut cs, adv) = lower[&'p'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        cs.push(rect(bb.0, xh, bb.0 + l_st, asc, false));
        simples.insert(0x00FE, (cs, adv));
    }
    // ß (U+00DF germandbls) — clean connected geometric sharp s
    {
        let s_w = l_st * 1.02;
        let h_w = l_hb * 1.02;
        let r_top = 132.0 + s_w * 0.16;
        let r_bot = 168.0 + s_w * 0.20;
        let stem_c = rect(0.0, 0.0, s_w, asc - r_top, false);
        let top_cy = asc - r_top;
        let top_arc = arc_stroke(r_top + s_w * 0.12, top_cy, r_top + s_w * 0.12, r_top + 6.0, s_w, h_w, -72.0, 180.0);
        let neck_y = xh * 0.62;
        let neck = stroke_line((r_top * 1.25, top_cy - r_top * 0.72), (r_bot * 0.88, neck_y), h_w * 0.96, 22.0);
        let bot_cy = r_bot - 6.0;
        let bot_arc = arc_stroke(r_bot * 0.88, bot_cy, r_bot * 1.06, r_bot + 4.0, s_w, h_w, -108.0, 108.0);
        simples.insert(
            0x00DF,
            normalize_glyph(vec![stem_c, top_arc, neck, bot_arc], 64.0 * sb, 44.0 * sb),
        );
    }
    // ẞ (U+1E9E Capital Sharp S)
    {
        let r_top = 152.0 + st * 0.16;
        let r_bot = 186.0 + st * 0.20;
        let stem_c = rect(0.0, 0.0, st, h - hb * 0.5, false);
        let top_bar = rect(0.0, h - hb, 235.0, h, false);
        let diag = stroke_diag_hcut((235.0, h), (395.0, h * 0.52), dg * 0.94);
        let bot_arc = arc_stroke(r_bot + 52.0, r_bot - ov * 0.4, r_bot + 30.0, r_bot, st, hb, -100.0, 96.0);
        let _ = r_top;
        simples.insert(
            0x1E9E,
            normalize_glyph(vec![stem_c, top_bar, diag, bot_arc], 68.0 * sb, 44.0 * sb),
        );
    }
    // ð (U+00F0 eth) — circular bowl + smooth swept ascender + clean crossbar
    {
        let mut cs = lower[&'o'].0.clone();
        let bb = glyph_bbox(&cs).unwrap();
        let rx_o = (bb.2 - bb.0) * 0.5;
        let cx_o = (bb.0 + bb.2) * 0.5;
        let sweep = arc_stroke(
            cx_o - rx_o * 0.12,
            xh * 0.54,
            rx_o * 1.12,
            (asc - xh * 0.54) + 6.0,
            l_st * 0.96,
            l_hb * 0.96,
            -8.0,
            106.0,
        );
        let bar = stroke_line(
            (cx_o - rx_o * 0.28, asc - 148.0),
            (bb.2 + 24.0, asc - 46.0),
            l_hb * 0.80,
            0.0,
        );
        cs.push(sweep);
        cs.push(bar);
        simples.insert(0x00F0, normalize_glyph(cs, 48.0 * sb, 44.0 * sb));
    }
    // Ħ (U+0126) & ħ (U+0127)
    {
        let (mut cs, adv) = upper[&'H'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        cs.push(rect(bb.0 - 38.0, h * 0.72, bb.2 + 38.0, h * 0.72 + hb * 0.76, false));
        simples.insert(0x0126, (cs, adv));
    }
    {
        let (mut cs, adv) = lower[&'h'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        cs.push(rect(bb.0 - 38.0, xh + 95.0, bb.0 + l_st + 98.0, xh + 95.0 + l_hb * 0.78, false));
        simples.insert(0x0127, (cs, adv));
    }
    // Ĳ (U+0132) & ĳ (U+0133)
    {
        let (mut cs, i_adv) = upper[&'I'].clone();
        cs.extend(shift_contours(&upper[&'J'].0, i_adv as f64 - 16.0, 0.0));
        simples.insert(0x0132, (cs, i_adv + upper[&'J'].1 - 16));
    }
    {
        let (mut cs, i_adv) = lower[&'i'].clone();
        cs.extend(shift_contours(&lower[&'j'].0, i_adv as f64 - 14.0, 0.0));
        simples.insert(0x0133, (cs, i_adv + lower[&'j'].1 - 14));
    }
    // ĸ (U+0138 kra — small cap K)
    {
        let k_s = scale_contours(&upper[&'K'].0, 0.72, xh / h, 0.0, 0.0);
        simples.insert(0x0138, normalize_glyph(k_s, 60.0 * sb, 30.0 * sb));
    }
    // Ŀ (U+013F) & ŀ (U+0140)
    {
        let (mut cs, adv) = upper[&'L'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        let r = st * 0.44;
        cs.push(ellipse((bb.0 + bb.2) * 0.56, h * 0.44, r, r, false));
        simples.insert(0x013F, (cs, adv));
    }
    {
        let (mut cs, adv) = lower[&'l'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        let r = l_st * 0.44;
        cs.push(ellipse(bb.2 + r + 32.0, xh * 0.56, r, r, false));
        simples.insert(0x0140, (cs, adv + (r * 2.0 + 48.0) as i32));
    }
    // Ł (U+0141) & ł (U+0142)
    {
        let (mut cs, adv) = upper[&'L'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        cs.push(stroke_line((bb.0 - 44.0, h * 0.34), (bb.0 + st + 132.0, h * 0.52), hb * 0.78, 0.0));
        simples.insert(0x0141, normalize_glyph(cs, 38.0 * sb, adv as f64 - 460.0));
    }
    {
        let (mut cs, adv) = lower[&'l'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        cs.push(stroke_line((bb.0 - 64.0, xh * 0.56), (bb.2 + 64.0, xh * 0.80), l_hb * 0.78, 0.0));
        simples.insert(0x0142, normalize_glyph(cs, 28.0 * sb, 28.0 * sb));
        let _ = adv;
    }
    // Ŋ (U+014A Eng) & ŋ (U+014B eng)
    {
        let (mut cs, adv) = upper[&'N'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        let r = 98.0;
        cs.push(arc_stroke(bb.2 - r, 2.0, r, 118.0, st * 0.92, hb * 0.92, 230.0, 360.0));
        simples.insert(0x014A, (cs, adv));
    }
    {
        let (mut cs, adv) = lower[&'n'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        let r = 88.0;
        cs.push(rect(bb.2 - l_st, desc + r - 4.0, bb.2, 6.0, false));
        cs.push(arc_stroke(bb.2 - r, desc + r, r, r + 6.0, l_st, l_hb, 210.0, 360.0));
        simples.insert(0x014B, (cs, adv));
    }
    // Ŧ (U+0166) & ŧ (U+0167)
    {
        let (mut cs, adv) = upper[&'T'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        let cx = (bb.0 + bb.2) * 0.5;
        cs.push(rect(cx - 180.0, h * 0.50, cx + 180.0, h * 0.50 + hb * 0.80, false));
        simples.insert(0x0166, (cs, adv));
    }
    {
        let (mut cs, adv) = lower[&'t'].clone();
        let bb = glyph_bbox(&cs).unwrap();
        cs.push(rect(bb.0, xh + 88.0, bb.2, xh + 88.0 + l_hb * 0.78, false));
        simples.insert(0x0167, (cs, adv));
    }
    // ŉ (U+0149 n preceded by apostrophe)
    {
        let mut cs = vec![rect(0.0, h - 185.0, l_st * 0.72, h, false)];
        let shift = l_st * 0.72 + 48.0;
        cs.extend(shift_contours(&lower[&'n'].0, shift, 0.0));
        simples.insert(0x0149, (cs, lower[&'n'].1 + shift as i32));
    }
    // ſ (U+017F long s)
    {
        let r = 104.0 + l_st * 0.25;
        let y_join = asc - r - 6.0;
        let stem_c = rect(0.0, 0.0, l_st, y_join + 4.0, false);
        let hook = arc_stroke(r, y_join, r, r + ov * 0.5, l_st, l_hb, 76.0, 180.0);
        let tick = rect(-48.0, xh - l_hb, l_st, xh, false);
        simples.insert(0x017F, normalize_glyph(vec![stem_c, hook, tick], 34.0 * sb, 28.0 * sb));
    }

    // 3. Composite glyph recipes (all Latin-1 + ALL remaining Latin Extended-A + Romanian!)
    use MarkKind::*;
    let composites = vec![
        // Latin-1 Uppercase (0x00C0..0x00DD)
        CompositeRecipe { codepoint: 0x00C0, base_cp: 'A' as u32, mark: GraveCap },
        CompositeRecipe { codepoint: 0x00C1, base_cp: 'A' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x00C2, base_cp: 'A' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x00C3, base_cp: 'A' as u32, mark: TildeCap },
        CompositeRecipe { codepoint: 0x00C4, base_cp: 'A' as u32, mark: DiaeresisCap },
        CompositeRecipe { codepoint: 0x00C5, base_cp: 'A' as u32, mark: RingCap },
        CompositeRecipe { codepoint: 0x00C7, base_cp: 'C' as u32, mark: Cedilla },
        CompositeRecipe { codepoint: 0x00C8, base_cp: 'E' as u32, mark: GraveCap },
        CompositeRecipe { codepoint: 0x00C9, base_cp: 'E' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x00CA, base_cp: 'E' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x00CB, base_cp: 'E' as u32, mark: DiaeresisCap },
        CompositeRecipe { codepoint: 0x00CC, base_cp: 'I' as u32, mark: GraveCap },
        CompositeRecipe { codepoint: 0x00CD, base_cp: 'I' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x00CE, base_cp: 'I' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x00CF, base_cp: 'I' as u32, mark: DiaeresisCap },
        CompositeRecipe { codepoint: 0x00D1, base_cp: 'N' as u32, mark: TildeCap },
        CompositeRecipe { codepoint: 0x00D2, base_cp: 'O' as u32, mark: GraveCap },
        CompositeRecipe { codepoint: 0x00D3, base_cp: 'O' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x00D4, base_cp: 'O' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x00D5, base_cp: 'O' as u32, mark: TildeCap },
        CompositeRecipe { codepoint: 0x00D6, base_cp: 'O' as u32, mark: DiaeresisCap },
        CompositeRecipe { codepoint: 0x00D9, base_cp: 'U' as u32, mark: GraveCap },
        CompositeRecipe { codepoint: 0x00DA, base_cp: 'U' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x00DB, base_cp: 'U' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x00DC, base_cp: 'U' as u32, mark: DiaeresisCap },
        CompositeRecipe { codepoint: 0x00DD, base_cp: 'Y' as u32, mark: AcuteCap },
        // Latin-1 Lowercase (0x00E0..0x00FF)
        CompositeRecipe { codepoint: 0x00E0, base_cp: 'a' as u32, mark: GraveLc },
        CompositeRecipe { codepoint: 0x00E1, base_cp: 'a' as u32, mark: AcuteLc },
        CompositeRecipe { codepoint: 0x00E2, base_cp: 'a' as u32, mark: CircumflexLc },
        CompositeRecipe { codepoint: 0x00E3, base_cp: 'a' as u32, mark: TildeLc },
        CompositeRecipe { codepoint: 0x00E4, base_cp: 'a' as u32, mark: DiaeresisLc },
        CompositeRecipe { codepoint: 0x00E5, base_cp: 'a' as u32, mark: RingLc },
        CompositeRecipe { codepoint: 0x00E7, base_cp: 'c' as u32, mark: Cedilla },
        CompositeRecipe { codepoint: 0x00E8, base_cp: 'e' as u32, mark: GraveLc },
        CompositeRecipe { codepoint: 0x00E9, base_cp: 'e' as u32, mark: AcuteLc },
        CompositeRecipe { codepoint: 0x00EA, base_cp: 'e' as u32, mark: CircumflexLc },
        CompositeRecipe { codepoint: 0x00EB, base_cp: 'e' as u32, mark: DiaeresisLc },
        CompositeRecipe { codepoint: 0x00EC, base_cp: 0x0131, mark: GraveLc },
        CompositeRecipe { codepoint: 0x00ED, base_cp: 0x0131, mark: AcuteLc },
        CompositeRecipe { codepoint: 0x00EE, base_cp: 0x0131, mark: CircumflexLc },
        CompositeRecipe { codepoint: 0x00EF, base_cp: 0x0131, mark: DiaeresisLc },
        CompositeRecipe { codepoint: 0x00F1, base_cp: 'n' as u32, mark: TildeLc },
        CompositeRecipe { codepoint: 0x00F2, base_cp: 'o' as u32, mark: GraveLc },
        CompositeRecipe { codepoint: 0x00F3, base_cp: 'o' as u32, mark: AcuteLc },
        CompositeRecipe { codepoint: 0x00F4, base_cp: 'o' as u32, mark: CircumflexLc },
        CompositeRecipe { codepoint: 0x00F5, base_cp: 'o' as u32, mark: TildeLc },
        CompositeRecipe { codepoint: 0x00F6, base_cp: 'o' as u32, mark: DiaeresisLc },
        CompositeRecipe { codepoint: 0x00F9, base_cp: 'u' as u32, mark: GraveLc },
        CompositeRecipe { codepoint: 0x00FA, base_cp: 'u' as u32, mark: AcuteLc },
        CompositeRecipe { codepoint: 0x00FB, base_cp: 'u' as u32, mark: CircumflexLc },
        CompositeRecipe { codepoint: 0x00FC, base_cp: 'u' as u32, mark: DiaeresisLc },
        CompositeRecipe { codepoint: 0x00FD, base_cp: 'y' as u32, mark: AcuteLc },
        CompositeRecipe { codepoint: 0x00FF, base_cp: 'y' as u32, mark: DiaeresisLc },
        // Latin Extended-A (U+0100..U+017F)
        CompositeRecipe { codepoint: 0x0100, base_cp: 'A' as u32, mark: MacronCap },
        CompositeRecipe { codepoint: 0x0101, base_cp: 'a' as u32, mark: MacronLc },
        CompositeRecipe { codepoint: 0x0102, base_cp: 'A' as u32, mark: BreveCap },
        CompositeRecipe { codepoint: 0x0103, base_cp: 'a' as u32, mark: BreveLc },
        CompositeRecipe { codepoint: 0x0104, base_cp: 'A' as u32, mark: Ogonek },
        CompositeRecipe { codepoint: 0x0105, base_cp: 'a' as u32, mark: Ogonek },
        CompositeRecipe { codepoint: 0x0106, base_cp: 'C' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x0107, base_cp: 'c' as u32, mark: AcuteLc },
        CompositeRecipe { codepoint: 0x0108, base_cp: 'C' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x0109, base_cp: 'c' as u32, mark: CircumflexLc },
        CompositeRecipe { codepoint: 0x010A, base_cp: 'C' as u32, mark: DotAboveCap },
        CompositeRecipe { codepoint: 0x010B, base_cp: 'c' as u32, mark: DotAboveLc },
        CompositeRecipe { codepoint: 0x010C, base_cp: 'C' as u32, mark: CaronCap },
        CompositeRecipe { codepoint: 0x010D, base_cp: 'c' as u32, mark: CaronLc },
        CompositeRecipe { codepoint: 0x010E, base_cp: 'D' as u32, mark: CaronCap },
        CompositeRecipe { codepoint: 0x010F, base_cp: 'd' as u32, mark: CaronCap }, // taller above ascender
        // 0110/0111 in simples
        CompositeRecipe { codepoint: 0x0112, base_cp: 'E' as u32, mark: MacronCap },
        CompositeRecipe { codepoint: 0x0113, base_cp: 'e' as u32, mark: MacronLc },
        CompositeRecipe { codepoint: 0x0114, base_cp: 'E' as u32, mark: BreveCap },
        CompositeRecipe { codepoint: 0x0115, base_cp: 'e' as u32, mark: BreveLc },
        CompositeRecipe { codepoint: 0x0116, base_cp: 'E' as u32, mark: DotAboveCap },
        CompositeRecipe { codepoint: 0x0117, base_cp: 'e' as u32, mark: DotAboveLc },
        CompositeRecipe { codepoint: 0x0118, base_cp: 'E' as u32, mark: Ogonek },
        CompositeRecipe { codepoint: 0x0119, base_cp: 'e' as u32, mark: Ogonek },
        CompositeRecipe { codepoint: 0x011A, base_cp: 'E' as u32, mark: CaronCap },
        CompositeRecipe { codepoint: 0x011B, base_cp: 'e' as u32, mark: CaronLc },
        CompositeRecipe { codepoint: 0x011C, base_cp: 'G' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x011D, base_cp: 'g' as u32, mark: CircumflexLc },
        CompositeRecipe { codepoint: 0x011E, base_cp: 'G' as u32, mark: BreveCap },
        CompositeRecipe { codepoint: 0x011F, base_cp: 'g' as u32, mark: BreveLc },
        CompositeRecipe { codepoint: 0x0120, base_cp: 'G' as u32, mark: DotAboveCap },
        CompositeRecipe { codepoint: 0x0121, base_cp: 'g' as u32, mark: DotAboveLc },
        CompositeRecipe { codepoint: 0x0122, base_cp: 'G' as u32, mark: CommaBelow },
        CompositeRecipe { codepoint: 0x0123, base_cp: 'g' as u32, mark: AcuteCap }, // g comma-above substitute placed cleanly above
        CompositeRecipe { codepoint: 0x0124, base_cp: 'H' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x0125, base_cp: 'h' as u32, mark: CircumflexCap },
        // 0126/0127 in simples
        CompositeRecipe { codepoint: 0x0128, base_cp: 'I' as u32, mark: TildeCap },
        CompositeRecipe { codepoint: 0x0129, base_cp: 0x0131, mark: TildeLc },
        CompositeRecipe { codepoint: 0x012A, base_cp: 'I' as u32, mark: MacronCap },
        CompositeRecipe { codepoint: 0x012B, base_cp: 0x0131, mark: MacronLc },
        CompositeRecipe { codepoint: 0x012C, base_cp: 'I' as u32, mark: BreveCap },
        CompositeRecipe { codepoint: 0x012D, base_cp: 0x0131, mark: BreveLc },
        CompositeRecipe { codepoint: 0x012E, base_cp: 'I' as u32, mark: Ogonek },
        CompositeRecipe { codepoint: 0x012F, base_cp: 'i' as u32, mark: Ogonek },
        CompositeRecipe { codepoint: 0x0130, base_cp: 'I' as u32, mark: DotAboveCap },
        // 0131/0132/0133 in simples
        CompositeRecipe { codepoint: 0x0134, base_cp: 'J' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x0135, base_cp: 0x0237, mark: CircumflexLc },
        CompositeRecipe { codepoint: 0x0136, base_cp: 'K' as u32, mark: CommaBelow },
        CompositeRecipe { codepoint: 0x0137, base_cp: 'k' as u32, mark: CommaBelow },
        // 0138 in simples
        CompositeRecipe { codepoint: 0x0139, base_cp: 'L' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x013A, base_cp: 'l' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x013B, base_cp: 'L' as u32, mark: CommaBelow },
        CompositeRecipe { codepoint: 0x013C, base_cp: 'l' as u32, mark: CommaBelow },
        CompositeRecipe { codepoint: 0x013D, base_cp: 'L' as u32, mark: CaronCap },
        CompositeRecipe { codepoint: 0x013E, base_cp: 'l' as u32, mark: CaronCap },
        // 013F/0140/0141/0142 in simples
        CompositeRecipe { codepoint: 0x0143, base_cp: 'N' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x0144, base_cp: 'n' as u32, mark: AcuteLc },
        CompositeRecipe { codepoint: 0x0145, base_cp: 'N' as u32, mark: CommaBelow },
        CompositeRecipe { codepoint: 0x0146, base_cp: 'n' as u32, mark: CommaBelow },
        CompositeRecipe { codepoint: 0x0147, base_cp: 'N' as u32, mark: CaronCap },
        CompositeRecipe { codepoint: 0x0148, base_cp: 'n' as u32, mark: CaronLc },
        // 0149/014A/014B in simples
        CompositeRecipe { codepoint: 0x014C, base_cp: 'O' as u32, mark: MacronCap },
        CompositeRecipe { codepoint: 0x014D, base_cp: 'o' as u32, mark: MacronLc },
        CompositeRecipe { codepoint: 0x014E, base_cp: 'O' as u32, mark: BreveCap },
        CompositeRecipe { codepoint: 0x014F, base_cp: 'o' as u32, mark: BreveLc },
        CompositeRecipe { codepoint: 0x0150, base_cp: 'O' as u32, mark: HungarumlautCap },
        CompositeRecipe { codepoint: 0x0151, base_cp: 'o' as u32, mark: HungarumlautLc },
        // 0152/0153 in simples
        CompositeRecipe { codepoint: 0x0154, base_cp: 'R' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x0155, base_cp: 'r' as u32, mark: AcuteLc },
        CompositeRecipe { codepoint: 0x0156, base_cp: 'R' as u32, mark: CommaBelow },
        CompositeRecipe { codepoint: 0x0157, base_cp: 'r' as u32, mark: CommaBelow },
        CompositeRecipe { codepoint: 0x0158, base_cp: 'R' as u32, mark: CaronCap },
        CompositeRecipe { codepoint: 0x0159, base_cp: 'r' as u32, mark: CaronLc },
        CompositeRecipe { codepoint: 0x015A, base_cp: 'S' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x015B, base_cp: 's' as u32, mark: AcuteLc },
        CompositeRecipe { codepoint: 0x015C, base_cp: 'S' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x015D, base_cp: 's' as u32, mark: CircumflexLc },
        CompositeRecipe { codepoint: 0x015E, base_cp: 'S' as u32, mark: Cedilla },
        CompositeRecipe { codepoint: 0x015F, base_cp: 's' as u32, mark: Cedilla },
        CompositeRecipe { codepoint: 0x0160, base_cp: 'S' as u32, mark: CaronCap },
        CompositeRecipe { codepoint: 0x0161, base_cp: 's' as u32, mark: CaronLc },
        CompositeRecipe { codepoint: 0x0162, base_cp: 'T' as u32, mark: Cedilla },
        CompositeRecipe { codepoint: 0x0163, base_cp: 't' as u32, mark: Cedilla },
        CompositeRecipe { codepoint: 0x0164, base_cp: 'T' as u32, mark: CaronCap },
        CompositeRecipe { codepoint: 0x0165, base_cp: 't' as u32, mark: CaronCap },
        // 0166/0167 in simples
        CompositeRecipe { codepoint: 0x0168, base_cp: 'U' as u32, mark: TildeCap },
        CompositeRecipe { codepoint: 0x0169, base_cp: 'u' as u32, mark: TildeLc },
        CompositeRecipe { codepoint: 0x016A, base_cp: 'U' as u32, mark: MacronCap },
        CompositeRecipe { codepoint: 0x016B, base_cp: 'u' as u32, mark: MacronLc },
        CompositeRecipe { codepoint: 0x016C, base_cp: 'U' as u32, mark: BreveCap },
        CompositeRecipe { codepoint: 0x016D, base_cp: 'u' as u32, mark: BreveLc },
        CompositeRecipe { codepoint: 0x016E, base_cp: 'U' as u32, mark: RingCap },
        CompositeRecipe { codepoint: 0x016F, base_cp: 'u' as u32, mark: RingLc },
        CompositeRecipe { codepoint: 0x0170, base_cp: 'U' as u32, mark: HungarumlautCap },
        CompositeRecipe { codepoint: 0x0171, base_cp: 'u' as u32, mark: HungarumlautLc },
        CompositeRecipe { codepoint: 0x0172, base_cp: 'U' as u32, mark: Ogonek },
        CompositeRecipe { codepoint: 0x0173, base_cp: 'u' as u32, mark: Ogonek },
        CompositeRecipe { codepoint: 0x0174, base_cp: 'W' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x0175, base_cp: 'w' as u32, mark: CircumflexLc },
        CompositeRecipe { codepoint: 0x0176, base_cp: 'Y' as u32, mark: CircumflexCap },
        CompositeRecipe { codepoint: 0x0177, base_cp: 'y' as u32, mark: CircumflexLc },
        CompositeRecipe { codepoint: 0x0178, base_cp: 'Y' as u32, mark: DiaeresisCap },
        CompositeRecipe { codepoint: 0x0179, base_cp: 'Z' as u32, mark: AcuteCap },
        CompositeRecipe { codepoint: 0x017A, base_cp: 'z' as u32, mark: AcuteLc },
        CompositeRecipe { codepoint: 0x017B, base_cp: 'Z' as u32, mark: DotAboveCap },
        CompositeRecipe { codepoint: 0x017C, base_cp: 'z' as u32, mark: DotAboveLc },
        CompositeRecipe { codepoint: 0x017D, base_cp: 'Z' as u32, mark: CaronCap },
        CompositeRecipe { codepoint: 0x017E, base_cp: 'z' as u32, mark: CaronLc },
        // Romanian comma-below (U+0218..U+021B)
        CompositeRecipe { codepoint: 0x0218, base_cp: 'S' as u32, mark: CommaBelow },
        CompositeRecipe { codepoint: 0x0219, base_cp: 's' as u32, mark: CommaBelow },
        CompositeRecipe { codepoint: 0x021A, base_cp: 'T' as u32, mark: CommaBelow },
        CompositeRecipe { codepoint: 0x021B, base_cp: 't' as u32, mark: CommaBelow },
    ];

    DiacriticsOutput { marks, simples, composites }
}
