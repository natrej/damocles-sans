//! Zero-dependency TrueType/OpenType SFNT binary serializer (v0.400).
//! Supports static Roman, Italic/Oblique, Variable Fonts (fvar/STAT/gvar),
//! TrueType hinting (cvt/fpgm/prep + glyph instructions), composite glyphs,
//! OVERLAP_SIMPLE, gasp, GDEF, GSUB, GPOS (kern/mark/mkmk), and legacy kern.

use std::collections::{BTreeMap, HashMap};

use crate::geometry::TtGlyph;
use crate::hinting::HintingTables;
use crate::metrics::{
    COPYRIGHT, CAP_HEIGHT, DESIGNER, FAMILY_NAME, LICENSE_URL, REPO_URL,
    TYPO_ASCENDER, TYPO_DESCENDER, TYPO_LINE_GAP, UPM, VENDOR_ID, VERSION, WeightSpec, X_HEIGHT,
};
use crate::opentype::build_gasp;

pub const ITALIC_ANGLE_DEG: f64 = -10.0;

pub struct BuiltGlyph {
    pub name: String,
    pub glyph: TtGlyph,
    pub advance: u16,
    pub lsb: i16,
    pub instructions: Vec<u8>,
}

pub struct ExtraTables {
    pub gdef: Option<Vec<u8>>,
    pub gsub: Option<Vec<u8>>,
    pub gpos: Option<Vec<u8>>,
    pub hinting: Option<HintingTables>,
    pub fvar: Option<Vec<u8>>,
    pub stat: Option<Vec<u8>>,
    pub gvar: Option<Vec<u8>>,
    pub extra_names: Vec<(u16, String)>,
    pub is_italic: bool,
    pub is_variable: bool,
}

#[derive(Default)]
struct Buf(Vec<u8>);

impl Buf {
    #[inline] fn new() -> Self { Self(Vec::new()) }
    #[inline] fn u8(&mut self, v: u8) { self.0.push(v); }
    #[inline] fn u16(&mut self, v: u16) { self.0.extend_from_slice(&v.to_be_bytes()); }
    #[inline] fn i16(&mut self, v: i16) { self.0.extend_from_slice(&v.to_be_bytes()); }
    #[inline] fn u32(&mut self, v: u32) { self.0.extend_from_slice(&v.to_be_bytes()); }
    #[inline] fn i32(&mut self, v: i32) { self.0.extend_from_slice(&v.to_be_bytes()); }
    #[inline] fn i64(&mut self, v: i64) { self.0.extend_from_slice(&v.to_be_bytes()); }
    #[inline] fn bytes(&mut self, s: &[u8]) { self.0.extend_from_slice(s); }
    fn pad4(&mut self) { while self.0.len() % 4 != 0 { self.0.push(0); } }
}

fn table_checksum(data: &[u8]) -> u32 {
    let mut sum = 0u32;
    let mut chunks = data.chunks_exact(4);
    for c in &mut chunks {
        sum = sum.wrapping_add(u32::from_be_bytes([c[0], c[1], c[2], c[3]]));
    }
    let rem = chunks.remainder();
    if !rem.is_empty() {
        let mut last = [0u8; 4];
        last[..rem.len()].copy_from_slice(rem);
        sum = sum.wrapping_add(u32::from_be_bytes(last));
    }
    sum
}

pub fn serialize_ttf(
    spec: &WeightSpec,
    glyphs: &[BuiltGlyph],
    cmap: &BTreeMap<u32, u16>,
    kern_pairs: &[(u16, u16, i16)],
    extra: ExtraTables,
) -> Vec<u8> {
    let num_glyphs = glyphs.len() as u16;
    let is_bold = spec.us_weight_class >= 700;
    let is_italic = extra.is_italic;
    let is_hinted = extra.hinting.is_some();

    let simple_pts: Vec<u16> = glyphs
        .iter()
        .map(|bg| bg.glyph.contours.iter().map(|c| c.len() as u16).sum())
        .collect();
    let simple_cnts: Vec<u16> = glyphs
        .iter()
        .map(|bg| bg.glyph.contours.len() as u16)
        .collect();

    // 1. glyf + loca
    let mut glyf = Buf::new();
    let mut raw_offsets: Vec<usize> = Vec::with_capacity(glyphs.len() + 1);
    let mut max_points = 0u16;
    let mut max_contours = 0u16;
    let mut max_comp_pts = 0u16;
    let mut max_comp_cnts = 0u16;
    let mut max_comp_elems = 0u16;
    let mut max_comp_depth = 0u16;
    let mut g_xmin = i16::MAX;
    let mut g_ymin = i16::MAX;
    let mut g_xmax = i16::MIN;
    let mut g_ymax = i16::MIN;
    let mut win_asc = TYPO_ASCENDER as i32;
    let mut win_desc = (-TYPO_DESCENDER) as i32;

    for bg in glyphs {
        raw_offsets.push(glyf.0.len());
        let g = &bg.glyph;
        if g.is_empty() {
            continue;
        }
        g_xmin = g_xmin.min(g.x_min);
        g_ymin = g_ymin.min(g.y_min);
        g_xmax = g_xmax.max(g.x_max);
        g_ymax = g_ymax.max(g.y_max);
        win_asc = win_asc.max(g.y_max as i32);
        win_desc = win_desc.max(-(g.y_min as i32));

        if g.is_composite() {
            glyf.i16(-1);
            glyf.i16(g.x_min);
            glyf.i16(g.y_min);
            glyf.i16(g.x_max);
            glyf.i16(g.y_max);

            let mut c_pts = 0u16;
            let mut c_cnts = 0u16;
            for (ci, comp) in g.components.iter().enumerate() {
                let is_last = ci + 1 == g.components.len();
                let mut flags: u16 = 0x0001 | 0x0002 | 0x0004;
                if !is_last {
                    flags |= 0x0020;
                }
                if ci == 0 {
                    flags |= 0x0200;
                }
                glyf.u16(flags);
                glyf.u16(comp.glyph_id);
                glyf.i16(comp.dx);
                glyf.i16(comp.dy);

                c_pts = c_pts.saturating_add(simple_pts.get(comp.glyph_id as usize).copied().unwrap_or(0));
                c_cnts = c_cnts.saturating_add(simple_cnts.get(comp.glyph_id as usize).copied().unwrap_or(0));
            }
            max_comp_pts = max_comp_pts.max(c_pts);
            max_comp_cnts = max_comp_cnts.max(c_cnts);
            max_comp_elems = max_comp_elems.max(g.components.len() as u16);
            max_comp_depth = max_comp_depth.max(1);
        } else {
            let n_contours = g.contours.len() as u16;
            max_contours = max_contours.max(n_contours);
            glyf.i16(n_contours as i16);
            glyf.i16(g.x_min);
            glyf.i16(g.y_min);
            glyf.i16(g.x_max);
            glyf.i16(g.y_max);

            let mut flat_pts = Vec::new();
            for c in &g.contours {
                flat_pts.extend_from_slice(c);
                glyf.u16((flat_pts.len() - 1) as u16);
            }
            max_points = max_points.max(flat_pts.len() as u16);

            // Glyph TrueType instructions (when hinting enabled)
            if is_hinted && !bg.instructions.is_empty() {
                glyf.u16(bg.instructions.len() as u16);
                glyf.bytes(&bg.instructions);
            } else {
                glyf.u16(0);
            }

            let mut flags = Vec::with_capacity(flat_pts.len());
            let mut x_bytes = Vec::new();
            let mut y_bytes = Vec::new();
            let mut prev_x = 0i16;
            let mut prev_y = 0i16;
            for (pi, p) in flat_pts.iter().enumerate() {
                let mut f = if p.on_curve { 0x01u8 } else { 0x00u8 };
                if pi == 0 && g.has_overlap {
                    f |= 0x40;
                }
                let dx = p.x.wrapping_sub(prev_x);
                let dy = p.y.wrapping_sub(prev_y);
                prev_x = p.x;
                prev_y = p.y;

                if dx == 0 {
                    f |= 0x10;
                } else if (-255..=255).contains(&dx) {
                    f |= 0x02;
                    if dx > 0 {
                        f |= 0x10;
                        x_bytes.push(dx as u8);
                    } else {
                        x_bytes.push((-dx) as u8);
                    }
                } else {
                    x_bytes.extend_from_slice(&dx.to_be_bytes());
                }

                if dy == 0 {
                    f |= 0x20;
                } else if (-255..=255).contains(&dy) {
                    f |= 0x04;
                    if dy > 0 {
                        f |= 0x20;
                        y_bytes.push(dy as u8);
                    } else {
                        y_bytes.push((-dy) as u8);
                    }
                } else {
                    y_bytes.extend_from_slice(&dy.to_be_bytes());
                }
                flags.push(f);
            }

            let mut i = 0;
            while i < flags.len() {
                let f = flags[i];
                let mut run = 1usize;
                while i + run < flags.len() && flags[i + run] == f && run < 256 {
                    run += 1;
                }
                if run > 2 {
                    glyf.u8(f | 0x08);
                    glyf.u8((run - 1) as u8);
                    i += run;
                } else {
                    glyf.u8(f);
                    i += 1;
                }
            }
            glyf.bytes(&x_bytes);
            glyf.bytes(&y_bytes);
        }

        if glyf.0.len() % 2 != 0 {
            glyf.u8(0);
        }
    }
    raw_offsets.push(glyf.0.len());
    if g_xmin > g_xmax {
        g_xmin = 0;
        g_ymin = 0;
        g_xmax = 0;
        g_ymax = 0;
    }

    let use_short_loca = raw_offsets.last().copied().unwrap_or(0) <= (u16::MAX as usize) * 2;
    let mut loca = Buf::new();
    for &off in &raw_offsets {
        if use_short_loca {
            loca.u16((off / 2) as u16);
        } else {
            loca.u32(off as u32);
        }
    }

    // 2. hmtx + hhea
    let mut hmtx = Buf::new();
    let mut advance_width_max = 0u16;
    let mut min_lsb = i16::MAX;
    let mut min_rsb = i16::MAX;
    let mut x_max_extent = i16::MIN;
    let mut sum_adv = 0u64;
    let mut adv_count = 0u64;

    for bg in glyphs {
        hmtx.u16(bg.advance);
        hmtx.i16(bg.lsb);
        advance_width_max = advance_width_max.max(bg.advance);
        if bg.advance > 0 {
            sum_adv += bg.advance as u64;
            adv_count += 1;
        }
        if !bg.glyph.is_empty() {
            let gw = bg.glyph.x_max as i32 - bg.glyph.x_min as i32;
            let rsb = bg.advance as i32 - bg.lsb as i32 - gw;
            let ext = bg.lsb as i32 + gw;
            min_lsb = min_lsb.min(bg.lsb);
            min_rsb = min_rsb.min(rsb as i16);
            x_max_extent = x_max_extent.max(ext as i16);
        }
    }
    if min_lsb == i16::MAX {
        min_lsb = 0;
        min_rsb = 0;
        x_max_extent = 0;
    }
    let avg_char_width = if adv_count > 0 {
        (sum_adv as f64 / adv_count as f64).round() as i16
    } else {
        500
    };

    let caret_slope_rise = if is_italic { 1000i16 } else { 1i16 };
    let caret_slope_run = if is_italic {
        ((-ITALIC_ANGLE_DEG).to_radians().tan() * 1000.0).round() as i16
    } else {
        0i16
    };

    let mut hhea = Buf::new();
    hhea.u32(0x0001_0000);
    hhea.i16(TYPO_ASCENDER);
    hhea.i16(TYPO_DESCENDER);
    hhea.i16(TYPO_LINE_GAP);
    hhea.u16(advance_width_max);
    hhea.i16(min_lsb);
    hhea.i16(min_rsb);
    hhea.i16(x_max_extent);
    hhea.i16(caret_slope_rise);
    hhea.i16(caret_slope_run);
    hhea.i16(0);
    hhea.i16(0);
    hhea.i16(0);
    hhea.i16(0);
    hhea.i16(0);
    hhea.i16(0);
    hhea.u16(num_glyphs);

    // 3. maxp v1.0
    let (max_zones, max_twilight, max_fdef, max_stack, max_instr) = match &extra.hinting {
        Some(h) => (2u16, h.max_twilight_points, h.max_function_defs, h.max_stack_elements, h.max_size_of_instructions),
        None => (1u16, 0, 0, 0, 0),
    };
    let mut maxp = Buf::new();
    maxp.u32(0x0001_0000);
    maxp.u16(num_glyphs);
    maxp.u16(max_points);
    maxp.u16(max_contours);
    maxp.u16(max_comp_pts);
    maxp.u16(max_comp_cnts);
    maxp.u16(max_zones);
    maxp.u16(max_twilight);
    maxp.u16(0);
    maxp.u16(max_fdef);
    maxp.u16(0);
    maxp.u16(max_stack);
    maxp.u16(max_instr);
    maxp.u16(max_comp_elems);
    maxp.u16(max_comp_depth);

    // 4. OS/2 v4
    let mut fs_selection: u16 = 0x0080; // USE_TYPO_METRICS
    if is_italic {
        fs_selection |= 0x0001; // ITALIC
    }
    if is_bold {
        fs_selection |= 0x0020; // BOLD
    }
    if !is_italic && !is_bold {
        fs_selection |= 0x0040; // REGULAR
    }

    let panose_weight = (5 + (spec.us_weight_class as i32 - 400) / 100) as u8;
    let panose_letterform = if is_italic { 9u8 } else { 2u8 }; // Oblique/Contact vs Normal/Contact
    let first_cp = cmap.keys().next().copied().unwrap_or(0).min(0xFFFF) as u16;
    let last_cp = cmap.keys().next_back().copied().unwrap_or(0).min(0xFFFF) as u16;

    let mut ur = [0u32; 4];
    let set_bit = |ur: &mut [u32; 4], bit: usize| {
        ur[bit / 32] |= 1 << (bit % 32);
    };
    if cmap.keys().any(|&c| (0x0000..=0x007F).contains(&c)) { set_bit(&mut ur, 0); }
    if cmap.keys().any(|&c| (0x0080..=0x00FF).contains(&c)) { set_bit(&mut ur, 1); }
    if cmap.keys().any(|&c| (0x0100..=0x017F).contains(&c)) { set_bit(&mut ur, 2); }
    if cmap.keys().any(|&c| (0x0180..=0x024F).contains(&c)) { set_bit(&mut ur, 3); }
    if cmap.keys().any(|&c| (0x02B0..=0x02FF).contains(&c)) { set_bit(&mut ur, 5); }
    if cmap.keys().any(|&c| (0x0300..=0x036F).contains(&c)) { set_bit(&mut ur, 6); }
    if cmap.keys().any(|&c| (0x0370..=0x03FF).contains(&c)) { set_bit(&mut ur, 7); }
    if cmap.keys().any(|&c| (0x0400..=0x04FF).contains(&c)) { set_bit(&mut ur, 9); }
    if cmap.keys().any(|&c| (0x1E00..=0x1EFF).contains(&c)) { set_bit(&mut ur, 29); }
    if cmap.keys().any(|&c| (0x2000..=0x206F).contains(&c)) { set_bit(&mut ur, 31); }
    if cmap.keys().any(|&c| (0x20A0..=0x20CF).contains(&c)) { set_bit(&mut ur, 33); }
    if cmap.keys().any(|&c| (0x2100..=0x214F).contains(&c)) { set_bit(&mut ur, 35); }
    if cmap.keys().any(|&c| (0x2190..=0x21FF).contains(&c)) { set_bit(&mut ur, 37); }
    if cmap.keys().any(|&c| (0x2200..=0x22FF).contains(&c)) { set_bit(&mut ur, 38); }
    if cmap.keys().any(|&c| (0xFB00..=0xFB06).contains(&c)) { set_bit(&mut ur, 62); }

    let mut cp_range1: u32 = 0x0000_0003; // 1252 + 1250
    if cmap.keys().any(|&c| (0x0410..=0x044F).contains(&c)) { cp_range1 |= 1 << 2; } // Cyrillic 1251
    if cmap.keys().any(|&c| (0x0391..=0x03C9).contains(&c)) { cp_range1 |= 1 << 3; } // Greek 1253
    if cmap.keys().any(|&c| (0x1EA0..=0x1EF9).contains(&c)) { cp_range1 |= 1 << 8; } // Vietnamese 1258

    let mut os2 = Buf::new();
    os2.u16(4);
    os2.i16(avg_char_width);
    os2.u16(spec.us_weight_class);
    os2.u16(5);
    os2.u16(0);
    os2.i16(650);
    os2.i16(600);
    os2.i16(0);
    os2.i16(75);
    os2.i16(650);
    os2.i16(600);
    os2.i16(0);
    os2.i16(350);
    os2.i16(50);
    os2.i16(300);
    os2.i16(0x0805);
    os2.bytes(&[2, 11, panose_weight, 3, 2, 2, 5, panose_letterform, 2, 3]);
    os2.u32(ur[0]);
    os2.u32(ur[1]);
    os2.u32(ur[2]);
    os2.u32(ur[3]);
    os2.bytes(VENDOR_ID.as_bytes());
    os2.u16(fs_selection);
    os2.u16(first_cp);
    os2.u16(last_cp);
    os2.i16(TYPO_ASCENDER);
    os2.i16(TYPO_DESCENDER);
    os2.i16(TYPO_LINE_GAP);
    os2.u16(win_asc as u16);
    os2.u16(win_desc as u16);
    os2.u32(cp_range1);
    os2.u32(0);
    os2.i16(X_HEIGHT);
    os2.i16(CAP_HEIGHT);
    os2.u16(0);
    os2.u16(0x0020);
    os2.u16(2);

    // 5. cmap format 4
    let fmt4 = build_cmap_format4(cmap);
    let mut cmap_tbl = Buf::new();
    cmap_tbl.u16(0);
    cmap_tbl.u16(2);
    let sub_off = 4 + 2 * 8;
    cmap_tbl.u16(0);
    cmap_tbl.u16(3);
    cmap_tbl.u32(sub_off as u32);
    cmap_tbl.u16(3);
    cmap_tbl.u16(1);
    cmap_tbl.u32(sub_off as u32);
    cmap_tbl.bytes(&fmt4);

    // 6. name table — STRICT RIBBI naming (+ VF extra names!)
    let ps_family = FAMILY_NAME.replace(' ', "");
    let style_label = if extra.is_variable {
        "Regular".to_string()
    } else if is_italic && spec.style == "Regular" {
        "Italic".to_string()
    } else if is_italic {
        format!("{} Italic", spec.style)
    } else {
        spec.style.to_string()
    };
    let ps_style = style_label.replace(' ', "");
    let ps_name = format!("{ps_family}-{ps_style}");
    let full_name = if extra.is_variable {
        format!("{FAMILY_NAME} Variable")
    } else {
        format!("{FAMILY_NAME} {style_label}")
    };
    let unique_id = format!("{VERSION};{VENDOR_ID};{ps_name}");
    let version_str = format!("Version {VERSION}");

    let (legacy_family, legacy_subfamily) = if extra.is_variable {
        (FAMILY_NAME.to_string(), "Regular")
    } else {
        match (spec.style, is_italic) {
            ("Regular", false) => (FAMILY_NAME.to_string(), "Regular"),
            ("Bold", false) => (FAMILY_NAME.to_string(), "Bold"),
            ("Regular", true) => (FAMILY_NAME.to_string(), "Italic"),
            ("Bold", true) => (FAMILY_NAME.to_string(), "Bold Italic"),
            (w, false) => (format!("{FAMILY_NAME} {w}"), "Regular"),
            (w, true) => (format!("{FAMILY_NAME} {w}"), "Italic"),
        }
    };

    let mut name_entries: Vec<(u16, String)> = vec![
        (0, COPYRIGHT.into()),
        (1, legacy_family),
        (2, legacy_subfamily.into()),
        (3, unique_id),
        (4, full_name),
        (5, version_str),
        (6, ps_name),
        (8, DESIGNER.into()),
        (9, DESIGNER.into()),
        (11, REPO_URL.into()),
        (12, REPO_URL.into()),
        (13, "SIL Open Font License, Version 1.1".into()),
        (14, LICENSE_URL.into()),
        (16, FAMILY_NAME.into()),
        (17, style_label),
    ];
    if extra.is_variable {
        name_entries.push((25, ps_family));
    }
    name_entries.extend(extra.extra_names);
    let name_tbl = build_name_table(&name_entries);

    // 7. post v2.0
    let ul_thick = (42.0_f64).max((spec.hbar * 0.72).round()) as i16;
    let italic_angle = if is_italic { ITALIC_ANGLE_DEG } else { 0.0 };
    let post_tbl = build_post_v2(glyphs, italic_angle, -110, ul_thick);

    // 8. kern format 0
    let mut sorted_kern = kern_pairs.to_vec();
    sorted_kern.sort_unstable_by_key(|&(l, r, _)| (l, r));
    sorted_kern.dedup_by_key(|p| (p.0, p.1));
    if sorted_kern.len() > 10_000 {
        sorted_kern.truncate(10_000);
    }
    let n_pairs = sorted_kern.len() as u16;
    let entry_selector = if n_pairs == 0 { 0 } else { (n_pairs as f64).log2().floor() as u16 };
    let search_range = if n_pairs == 0 { 0 } else { (1u16 << entry_selector) * 6 };
    let range_shift = n_pairs.saturating_mul(6).saturating_sub(search_range);
    let st_len = 14 + sorted_kern.len() * 6;
    let mut kern = Buf::new();
    kern.u16(0);
    kern.u16(1);
    kern.u16(0);
    kern.u16(st_len as u16);
    kern.u16(1);
    kern.u16(n_pairs);
    kern.u16(search_range);
    kern.u16(entry_selector);
    kern.u16(range_shift);
    for (l, r, v) in sorted_kern {
        kern.u16(l);
        kern.u16(r);
        kern.i16(v);
    }

    // 9. head
    let font_rev_fixed = (VERSION.parse::<f64>().unwrap_or(0.3) * 65536.0).round() as i32;
    let mac_style = (if is_bold { 1u16 } else { 0 }) | (if is_italic { 2u16 } else { 0 });
    let mut head = Buf::new();
    head.u16(1);
    head.u16(0);
    head.i32(font_rev_fixed);
    head.u32(0);
    head.u32(0x5F0F_3CF5);
    head.u16(0x0003);
    head.u16(UPM);
    // Reproducible Mac-1904 epoch timestamp (2026-12-25T00:00:00Z)
    head.i64(3_881_030_400);
    head.i64(3_881_030_400);
    head.i16(g_xmin);
    head.i16(g_ymin);
    head.i16(g_xmax);
    head.i16(g_ymax);
    head.u16(mac_style);
    head.u16(8);
    head.i16(2);
    head.i16(if use_short_loca { 0 } else { 1 });
    head.i16(0);

    // 10. Assemble SFNT
    let mut table_map: BTreeMap<[u8; 4], Vec<u8>> = BTreeMap::new();
    if let Some(t) = extra.gdef { table_map.insert(*b"GDEF", t); }
    if let Some(t) = extra.gpos { table_map.insert(*b"GPOS", t); }
    if let Some(t) = extra.gsub { table_map.insert(*b"GSUB", t); }
    if let Some(t) = extra.stat { table_map.insert(*b"STAT", t); }
    if let Some(t) = extra.fvar { table_map.insert(*b"fvar", t); }
    if let Some(t) = extra.gvar { table_map.insert(*b"gvar", t); }
    if let Some(h) = extra.hinting {
        table_map.insert(*b"cvt ", h.cvt);
        table_map.insert(*b"fpgm", h.fpgm);
        table_map.insert(*b"prep", h.prep);
    }
    table_map.insert(*b"OS/2", os2.0);
    table_map.insert(*b"cmap", cmap_tbl.0);
    table_map.insert(*b"gasp", build_gasp(is_hinted));
    table_map.insert(*b"glyf", glyf.0);
    table_map.insert(*b"head", head.0);
    table_map.insert(*b"hhea", hhea.0);
    table_map.insert(*b"hmtx", hmtx.0);
    table_map.insert(*b"kern", kern.0);
    table_map.insert(*b"loca", loca.0);
    table_map.insert(*b"maxp", maxp.0);
    table_map.insert(*b"name", name_tbl);
    table_map.insert(*b"post", post_tbl);

    let n_tables = table_map.len() as u16;
    let t_entry_sel = (n_tables as f64).log2().floor() as u16;
    let t_search_range = (1u16 << t_entry_sel) * 16;
    let t_range_shift = n_tables * 16 - t_search_range;

    let mut sfnt = Buf::new();
    sfnt.u32(0x0001_0000);
    sfnt.u16(n_tables);
    sfnt.u16(t_search_range);
    sfnt.u16(t_entry_sel);
    sfnt.u16(t_range_shift);

    let mut data_offset = 12 + n_tables as usize * 16;
    let mut head_file_offset = 0usize;
    let mut ordered_payloads = Vec::with_capacity(table_map.len());
    for (tag, payload) in table_map {
        let len = payload.len();
        let cs = table_checksum(&payload);
        if &tag == b"head" {
            head_file_offset = data_offset;
        }
        sfnt.bytes(&tag);
        sfnt.u32(cs);
        sfnt.u32(data_offset as u32);
        sfnt.u32(len as u32);
        let pad = (4 - (len % 4)) % 4;
        data_offset += len + pad;
        ordered_payloads.push((payload, pad));
    }
    for (payload, pad) in ordered_payloads {
        sfnt.bytes(&payload);
        for _ in 0..pad {
            sfnt.u8(0);
        }
    }
    sfnt.pad4();

    let whole_sum = table_checksum(&sfnt.0);
    let adj = 0xB1B0_AFBAu32.wrapping_sub(whole_sum);
    sfnt.0[head_file_offset + 8..head_file_offset + 12].copy_from_slice(&adj.to_be_bytes());

    sfnt.0
}

fn build_cmap_format4(cmap: &BTreeMap<u32, u16>) -> Vec<u8> {
    let mut segs: Vec<(u16, u16, i16)> = Vec::new();
    for (&cp_u32, &gid) in cmap {
        if cp_u32 > 0xFFFF {
            continue;
        }
        let cp = cp_u32 as u16;
        let delta = gid.wrapping_sub(cp) as i16;
        if let Some(last) = segs.last_mut() {
            if cp == last.1 + 1 && delta == last.2 {
                last.1 = cp;
                continue;
            }
        }
        segs.push((cp, cp, delta));
    }
    segs.push((0xFFFF, 0xFFFF, 1));

    let seg_count = segs.len() as u16;
    let seg_count_x2 = seg_count * 2;
    let entry_sel = (seg_count as f64).log2().floor() as u16;
    let search_range = (1u16 << entry_sel) * 2;
    let range_shift = seg_count_x2 - search_range;
    let length = 16 + seg_count as usize * 8;

    let mut b = Buf::new();
    b.u16(4);
    b.u16(length as u16);
    b.u16(0);
    b.u16(seg_count_x2);
    b.u16(search_range);
    b.u16(entry_sel);
    b.u16(range_shift);
    for &(_, end, _) in &segs { b.u16(end); }
    b.u16(0);
    for &(start, _, _) in &segs { b.u16(start); }
    for &(_, _, delta) in &segs { b.i16(delta); }
    for _ in &segs { b.u16(0); }
    b.0
}

fn build_name_table(entries: &[(u16, String)]) -> Vec<u8> {
    struct Rec {
        platform: u16,
        encoding: u16,
        language: u16,
        name_id: u16,
        data: Vec<u8>,
    }
    let mut recs = Vec::with_capacity(entries.len() * 2);
    for (id, s) in entries {
        recs.push(Rec {
            platform: 1,
            encoding: 0,
            language: 0,
            name_id: *id,
            data: s.bytes().map(|c| if c < 128 { c } else { b'?' }).collect(),
        });
        let mut utf16 = Vec::with_capacity(s.len() * 2);
        for u in s.encode_utf16() {
            utf16.extend_from_slice(&u.to_be_bytes());
        }
        recs.push(Rec {
            platform: 3,
            encoding: 1,
            language: 0x0409,
            name_id: *id,
            data: utf16,
        });
    }
    recs.sort_by_key(|r| (r.platform, r.encoding, r.language, r.name_id));

    let str_offset = 6 + recs.len() * 12;
    let mut b = Buf::new();
    let mut strings = Vec::new();
    b.u16(0);
    b.u16(recs.len() as u16);
    b.u16(str_offset as u16);
    for r in recs {
        b.u16(r.platform);
        b.u16(r.encoding);
        b.u16(r.language);
        b.u16(r.name_id);
        b.u16(r.data.len() as u16);
        b.u16(strings.len() as u16);
        strings.extend_from_slice(&r.data);
    }
    b.bytes(&strings);
    b.0
}

fn build_post_v2(glyphs: &[BuiltGlyph], italic_angle: f64, underline_pos: i16, underline_thick: i16) -> Vec<u8> {
    let std_names: &[&str] = &[
        ".notdef", ".null", "nonmarkingreturn", "space", "exclam", "quotedbl", "numbersign",
        "dollar", "percent", "ampersand", "quotesingle", "parenleft", "parenright", "asterisk",
        "plus", "comma", "hyphen", "period", "slash", "zero", "one", "two", "three", "four",
        "five", "six", "seven", "eight", "nine", "colon", "semicolon", "less", "equal", "greater",
        "question", "at", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N",
        "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z", "bracketleft", "backslash",
        "bracketright", "asciicircum", "underscore", "grave", "a", "b", "c", "d", "e", "f", "g",
        "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v", "w", "x", "y",
        "z", "braceleft", "bar", "braceright", "asciitilde", "Adieresis", "Aring", "Ccedilla",
        "Eacute", "Ntilde", "Odieresis", "Udieresis", "aacute", "agrave", "acircumflex",
        "adieresis", "atilde", "aring", "ccedilla", "eacute", "egrave", "ecircumflex", "edieresis",
        "iacute", "igrave", "icircumflex", "idieresis", "ntilde", "oacute", "ograve",
        "ocircumflex", "odieresis", "otilde", "uacute", "ugrave", "ucircumflex", "udieresis",
        "dagger", "degree", "cent", "sterling", "section", "bullet", "paragraph", "germandbls",
        "registered", "copyright", "trademark", "acute", "dieresis", "notequal", "AE", "Oslash",
        "infinity", "plusminus", "lessequal", "greaterequal", "yen", "mu", "partialdiff",
        "summation", "product", "pi", "integral", "ordfeminine", "ordmasculine", "Omega", "ae",
        "oslash", "questiondown", "exclamdown", "logicalnot", "radical", "florin", "approxequal",
        "Delta", "guillemotleft", "guillemotright", "ellipsis", "nonbreakingspace", "Agrave",
        "Atilde", "Otilde", "OE", "oe", "endash", "emdash", "quotedblleft", "quotedblright",
        "quoteleft", "quoteright", "divide", "lozenge", "ydieresis", "Ydieresis", "fraction",
        "currency", "guilsinglleft", "guilsinglright", "fi", "fl", "daggerdbl", "periodcentered",
        "quotesinglbase", "quotedblbase", "perthousand", "Acircumflex", "Ecircumflex", "Aacute",
        "Edieresis", "Egrave", "Iacute", "Icircumflex", "Idieresis", "Igrave", "Oacute",
        "Ocircumflex", "apple", "Ograve", "Uacute", "Ucircumflex", "Ugrave", "dotlessi",
        "circumflex", "tilde", "macron", "breve", "dotaccent", "ring", "cedilla", "hungarumlaut",
        "ogonek", "caron", "Lslash", "lslash", "Scaron", "scaron", "Zcaron", "zcaron", "brokenbar",
        "Eth", "eth", "Yacute", "yacute", "Thorn", "thorn", "minus", "multiply", "onesuperior",
        "twosuperior", "threesuperior", "onehalf", "onequarter", "threequarters", "franc",
        "Gbreve", "gbreve", "Idotaccent", "Scedilla", "scedilla", "Cacute", "cacute", "Ccaron",
        "ccaron", "dcroat",
    ];
    let std_map: HashMap<&str, u16> = std_names
        .iter()
        .enumerate()
        .map(|(i, &n)| (n, i as u16))
        .collect();

    let mut b = Buf::new();
    b.u32(0x0002_0000);
    b.i32((italic_angle * 65536.0).round() as i32);
    b.i16(underline_pos);
    b.i16(underline_thick);
    b.u32(0);
    b.u32(0);
    b.u32(0);
    b.u32(0);
    b.u32(0);
    b.u16(glyphs.len() as u16);

    let mut extra = Vec::new();
    let mut extra_idx = 258u16;
    for bg in glyphs {
        if let Some(&idx) = std_map.get(bg.name.as_str()) {
            b.u16(idx);
        } else {
            b.u16(extra_idx);
            extra_idx += 1;
            let raw = bg.name.as_bytes();
            extra.push(raw.len().min(255) as u8);
            extra.extend_from_slice(&raw[..raw.len().min(255)]);
        }
    }
    b.bytes(&extra);
    b.0
}
