mod agl;
mod geometry;
mod glyphs_arrows;
mod glyphs_diacritics;
mod glyphs_digits;
mod glyphs_lower;
mod glyphs_punct;
mod glyphs_scripts;
mod glyphs_upper;
mod hinting;
mod metrics;
mod opentype;
mod ttf_writer;
mod variable;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use agl::glyph_name_for_cp;
use geometry::{
    contours_to_tt_glyph, contours_to_tt_glyphs_compatible, py_round, rect, shift_contours,
    transform_contour, GlyphContours, GlyphDef, TtComponent, TtGlyph,
};
use glyphs_arrows::build_arrows;
use glyphs_diacritics::{build_diacritics_v2, MarkKind};
use glyphs_digits::build_digits;
use glyphs_lower::build_lower;
use glyphs_punct::build_punct;
use glyphs_scripts::build_scripts;
use glyphs_upper::build_upper;
use hinting::{build_hinting_tables, hint_simple_glyph};
use metrics::{CAP_HEIGHT, FAMILY_NAME, WEIGHTS, WeightSpec, X_HEIGHT};
use opentype::{build_gdef, build_gpos, build_gsub, BaseAnchor, GsubInput, MarkAnchor};
use ttf_writer::{serialize_ttf, BuiltGlyph, ExtraTables, ITALIC_ANGLE_DEG};
use variable::{build_fvar, build_gvar, build_stat};

fn shear_contours(contours: &[geometry::Contour], tan_deg: f64) -> GlyphContours {
    contours
        .iter()
        .map(|c| transform_contour(c, &|p| (p.0 + p.1 * tan_deg, p.1)))
        .collect()
}

fn build_kerning(
    spec: &WeightSpec,
    cmap: &BTreeMap<u32, u16>,
    gname_to_gid: &HashMap<String, u16>,
) -> (Vec<Vec<u16>>, Vec<Vec<u16>>, BTreeMap<(u16, u16), i16>, Vec<(u16, u16, i16)>) {
    let factor = match spec.us_weight_class {
        400 => 1.0,
        500 => 0.96,
        600 => 0.92,
        700 => 0.86,
        _ => 1.0,
    };
    let s = |v: i16| (v as f64 * factor).round_ties_even() as i16;

    let collect_cps = |chars: &str| -> Vec<u16> {
        let mut out = Vec::new();
        for ch in chars.chars() {
            if let Some(&gid) = cmap.get(&(ch as u32)) {
                out.push(gid);
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    };

    let left_defs: &[(&str, &str)] = &[
        ("A", "AÀÁÂÃÄÅĀĂĄΑА"),
        ("C", "CÇĆĈĊČС"),
        ("D", "DÐĎĐ"),
        ("F", "F"),
        ("K", "KĶΚК"),
        ("L", "LĹĻĽĿŁ"),
        ("M", "MΜМ"),
        ("O", "OÒÓÔÕÖØŌŎŐŒQΟО"),
        ("P", "PΡР"),
        ("R", "RŔŖŘ"),
        ("T", "TŢŤŦȚΤТ"),
        ("V", "V"),
        ("W", "WŴ"),
        ("X", "XΧХ"),
        ("Y", "YÝŸŶΥ"),
        ("a", "aàáâãäåāăąа"),
        ("c", "cçćĉċčс"),
        ("e", "eèéêëēĕėęěе"),
        ("f", "f"),
        ("k", "kķ"),
        ("o", "oòóôõöøōŏőœοо"),
        ("r", "rŕŗř"),
        ("t", "tţťŧț"),
        ("v", "vν"),
        ("w", "wŵ"),
        ("y", "yýÿŷу"),
        ("1", "1"),
        ("4", "4"),
        ("7", "7"),
        (".", ".,"),
        ("qopen", "\"'‘’“‛‟"),
        ("dash", "-‐‑–—"),
        ("popen", "([{"),
    ];

    let right_defs: &[(&str, &str)] = &[
        ("A", "AÀÁÂÃÄÅĀĂĄΑА"),
        ("C", "CÇĆĈĊČС"),
        ("G", "GĜĞĠĢ"),
        ("J", "JĴ"),
        ("O", "OÒÓÔÕÖØŌŎŐŒQΟО"),
        ("T", "TŢŤŦȚΤТ"),
        ("U", "UÙÚÛÜŨŪŬŮŰŲ"),
        ("V", "V"),
        ("W", "WŴ"),
        ("X", "XΧХ"),
        ("Y", "YÝŸŶΥ"),
        ("a", "aàáâãäåāăąа"),
        ("c", "cçćĉċčс"),
        ("e", "eèéêëēĕėęěе"),
        ("i", "iìíîïĩīĭįıі"),
        ("o", "oòóôõöøōŏőœοо"),
        ("r", "rŕŗř"),
        ("s", "sśŝşšș"),
        ("t", "tţťŧț"),
        ("u", "uùúûüũūŭůűųυ"),
        ("v", "vν"),
        ("w", "wŵ"),
        ("x", "xх"),
        ("y", "yýÿŷу"),
        ("1", "1"),
        ("4", "4"),
        ("7", "7"),
        (".", ".,"),
        ("colon", ":;"),
        ("qclose", "\"'’”"),
        ("dash", "-‐‑–—"),
        ("pclose", ")]}"),
    ];

    let mut left_classes: Vec<Vec<u16>> = Vec::with_capacity(left_defs.len());
    let mut left_idx: HashMap<&str, u16> = HashMap::new();
    for (i, &(name, chars)) in left_defs.iter().enumerate() {
        let mut gids = collect_cps(chars);
        if name == "dash" {
            for gn in ["hyphen.case", "endash.case", "emdash.case"] {
                if let Some(&g) = gname_to_gid.get(gn) { gids.push(g); }
            }
        } else if name == "popen" {
            for gn in ["parenleft.case", "bracketleft.case", "braceleft.case"] {
                if let Some(&g) = gname_to_gid.get(gn) { gids.push(g); }
            }
        }
        gids.sort_unstable();
        gids.dedup();
        left_classes.push(gids);
        left_idx.insert(name, (i + 1) as u16);
    }

    let mut right_classes: Vec<Vec<u16>> = Vec::with_capacity(right_defs.len());
    let mut right_idx: HashMap<&str, u16> = HashMap::new();
    for (i, &(name, chars)) in right_defs.iter().enumerate() {
        let mut gids = collect_cps(chars);
        if name == "dash" {
            for gn in ["hyphen.case", "endash.case", "emdash.case"] {
                if let Some(&g) = gname_to_gid.get(gn) { gids.push(g); }
            }
        } else if name == "pclose" {
            for gn in ["parenright.case", "bracketright.case", "braceright.case"] {
                if let Some(&g) = gname_to_gid.get(gn) { gids.push(g); }
            }
        }
        gids.sort_unstable();
        gids.dedup();
        right_classes.push(gids);
        right_idx.insert(name, (i + 1) as u16);
    }

    let raw_pairs: &[(&str, &str, i16)] = &[
        ("A", "V", -62), ("A", "W", -46), ("A", "T", -62), ("A", "Y", -66),
        ("A", "O", -18), ("A", "C", -18), ("A", "G", -18), ("A", "U", -14),
        ("A", "J", -12), ("A", "v", -24), ("A", "w", -18), ("A", "y", -22),
        ("A", "t", -10), ("A", "o", -10), ("A", "qclose", -52), ("A", "dash", -24),
        ("C", "O", -10), ("C", "G", -10),
        ("D", "A", -18), ("D", "V", -22), ("D", "W", -16), ("D", "Y", -26),
        ("D", "T", -18), ("D", ".", -42),
        ("F", "A", -58), ("F", "O", -16), ("F", "a", -24), ("F", "e", -20),
        ("F", "o", -22), ("F", "r", -14), ("F", "u", -14), ("F", ".", -75),
        ("K", "O", -24), ("K", "C", -22), ("K", "G", -22), ("K", "o", -18),
        ("K", "e", -16), ("K", "u", -14), ("K", "y", -20),
        ("L", "T", -68), ("L", "V", -66), ("L", "W", -52), ("L", "Y", -74),
        ("L", "O", -20), ("L", "C", -20), ("L", "G", -18), ("L", "v", -26),
        ("L", "w", -20), ("L", "y", -26), ("L", "qclose", -65),
        ("M", "O", -8),
        ("O", "A", -18), ("O", "T", -20), ("O", "V", -26), ("O", "W", -18),
        ("O", "X", -18), ("O", "Y", -26), ("O", ".", -42), ("O", "U", -12),
        ("O", "C", -10),
        ("P", "A", -62), ("P", "O", -12), ("P", ".", -80), ("P", "a", -16),
        ("P", "e", -14), ("P", "o", -14),
        ("R", "O", -10), ("R", "T", -18), ("R", "V", -20), ("R", "W", -14),
        ("R", "Y", -24), ("R", "A", -8),
        ("T", "A", -62), ("T", "O", -22), ("T", "C", -20), ("T", "G", -18),
        ("T", "a", -54), ("T", "c", -48), ("T", "e", -50), ("T", "o", -52),
        ("T", "r", -44), ("T", "s", -44), ("T", "u", -42), ("T", "w", -38),
        ("T", "y", -38), ("T", ".", -68), ("T", "dash", -48), ("T", "colon", -36),
        ("V", "A", -64), ("V", "O", -28), ("V", "C", -26), ("V", "G", -24),
        ("V", "a", -46), ("V", "e", -42), ("V", "o", -44), ("V", "u", -34),
        ("V", "r", -36), ("V", "i", -16), ("V", ".", -68), ("V", "dash", -36),
        ("V", "qclose", 14),
        ("W", "A", -48), ("W", "O", -18), ("W", "C", -16), ("W", "G", -16),
        ("W", "a", -34), ("W", "e", -30), ("W", "o", -32), ("W", "u", -24),
        ("W", "r", -26), ("W", ".", -52), ("W", "dash", -28),
        ("X", "O", -18), ("X", "C", -16), ("X", "e", -14), ("X", "o", -16),
        ("Y", "A", -68), ("Y", "O", -28), ("Y", "C", -26), ("Y", "G", -26),
        ("Y", "a", -54), ("Y", "e", -52), ("Y", "o", -54), ("Y", "u", -46),
        ("Y", "r", -42), ("Y", ".", -74), ("Y", "dash", -44),
        ("a", "v", -12), ("a", "w", -8), ("a", "y", -10),
        ("c", "o", -8), ("c", "e", -8),
        ("e", "v", -14), ("e", "w", -10), ("e", "y", -12), ("e", "x", -12), ("e", ".", -8),
        ("f", "o", -14), ("f", "e", -12), ("f", "a", -12), ("f", ".", -34),
        ("f", "pclose", 22), ("f", "qclose", 18),
        ("k", "o", -14), ("k", "e", -12),
        ("o", "v", -16), ("o", "w", -12), ("o", "y", -14), ("o", "x", -14),
        ("r", "a", -18), ("r", "c", -14), ("r", "e", -14), ("r", "o", -16), ("r", ".", -52),
        ("t", "o", -10), ("t", "e", -10), ("t", "a", -8),
        ("v", "a", -20), ("v", "e", -16), ("v", "o", -18), ("v", ".", -48),
        ("w", "a", -14), ("w", "e", -12), ("w", "o", -14), ("w", ".", -36),
        ("y", "a", -18), ("y", "e", -14), ("y", "o", -16), ("y", ".", -48),
        ("1", "1", -22), ("7", "4", -32), ("7", ".", -52), ("4", "7", -12),
        (".", "T", -62), (".", "V", -62), (".", "W", -46), (".", "Y", -68),
        ("qopen", "A", -58), ("qopen", "T", 12), ("qopen", "V", 12), ("qopen", "Y", 12),
        ("dash", "T", -44), ("dash", "V", -34), ("dash", "Y", -42), ("dash", "A", -24),
        ("popen", "T", 10), ("popen", "V", 10), ("popen", "Y", 10),
    ];

    let mut matrix: BTreeMap<(u16, u16), i16> = BTreeMap::new();
    for &(l_name, r_name, val) in raw_pairs {
        if let (Some(&lc), Some(&rc)) = (left_idx.get(l_name), right_idx.get(r_name)) {
            matrix.insert((lc, rc), s(val));
        }
    }

    let mut legacy_pairs: Vec<(u16, u16, i16)> = Vec::new();
    for (&(lc, rc), &val) in &matrix {
        if val == 0 { continue; }
        for &lg in &left_classes[(lc - 1) as usize] {
            for &rg in &right_classes[(rc - 1) as usize] {
                legacy_pairs.push((lg, rg, val));
            }
        }
    }
    legacy_pairs.sort_unstable_by_key(|&(l, r, _)| (l, r));
    legacy_pairs.dedup_by_key(|p| (p.0, p.1));
    (left_classes, right_classes, matrix, legacy_pairs)
}

struct MasterData {
    glyphs: Vec<BuiltGlyph>,
    raw_contours: Vec<GlyphContours>,
    cmap: BTreeMap<u32, u16>,
    gname_to_gid: HashMap<String, u16>,
    base_gids: Vec<u16>,
    lig_gids: Vec<u16>,
    mark_class_gids: Vec<u16>,
    mark_anchors: Vec<MarkAnchor>,
    base_anchors: Vec<BaseAnchor>,
    composites_count: usize,
    max_instr_len: u16,
}

fn assemble_master(spec: &WeightSpec, is_italic: bool) -> MasterData {
    let tan_slant = if is_italic { (-ITALIC_ANGLE_DEG).to_radians().tan() } else { 0.0 };
    let maybe_shear = |cs: &GlyphContours| -> GlyphContours {
        if is_italic { shear_contours(cs, tan_slant) } else { cs.clone() }
    };

    let upper = build_upper(spec);
    let lower = build_lower(spec);
    let digits = build_digits(spec);
    let punct = build_punct(spec, &upper, &lower, &digits);
    let diac = build_diacritics_v2(spec, &upper, &lower);
    let scripts = build_scripts(spec, &upper, &lower);
    let arrows = build_arrows(spec);

    let mut cp_map: BTreeMap<u32, GlyphDef> = BTreeMap::new();
    for (&ch, gd) in &upper { cp_map.insert(ch as u32, gd.clone()); }
    for (&ch, gd) in &lower { cp_map.insert(ch as u32, gd.clone()); }
    for (&ch, gd) in &digits { cp_map.insert(ch as u32, gd.clone()); }
    cp_map.extend(punct);
    cp_map.extend(diac.simples);
    cp_map.extend(scripts.glyphs);
    cp_map.extend(arrows);

    let mut glyphs: Vec<BuiltGlyph> = Vec::with_capacity(cp_map.len() + diac.marks.len() + diac.composites.len() + 64);
    let mut raw_contours: Vec<GlyphContours> = Vec::with_capacity(cp_map.len() + diac.marks.len() + diac.composites.len() + 64);
    let mut cmap: BTreeMap<u32, u16> = BTreeMap::new();
    let mut gname_to_gid: HashMap<String, u16> = HashMap::new();
    let mut seen_names: HashSet<String> = HashSet::new();
    let mut base_gids: Vec<u16> = Vec::new();
    let mut lig_gids: Vec<u16> = Vec::new();
    let mut mark_class_gids: Vec<u16> = Vec::new();
    let mut mark_anchors: Vec<MarkAnchor> = Vec::new();
    let mut base_anchors: Vec<BaseAnchor> = Vec::new();
    let mut max_instr_len = 0u16;

    // 1. .notdef (GID 0)
    let nd_w = 500.0;
    let nd_t = 52.0;
    let nd_contours = maybe_shear(&vec![
        rect(60.0, 0.0, nd_w - 60.0, CAP_HEIGHT as f64, false),
        rect(60.0 + nd_t, nd_t, nd_w - 60.0 - nd_t, CAP_HEIGHT as f64 - nd_t, true),
    ]);
    let nd_tt = contours_to_tt_glyph(&nd_contours, 0.8);
    let nd_instr = hint_simple_glyph(&nd_tt);
    max_instr_len = max_instr_len.max(nd_instr.len() as u16);
    let nd_lsb = nd_tt.x_min;
    raw_contours.push(nd_contours);
    glyphs.push(BuiltGlyph { name: ".notdef".into(), glyph: nd_tt, advance: nd_w as u16, lsb: nd_lsb, instructions: nd_instr });
    seen_names.insert(".notdef".into());
    gname_to_gid.insert(".notdef".into(), 0);

    // 2. Simple Unicode-mapped glyphs
    for (&cp, (contours, adv)) in &cp_map {
        let mut gname = glyph_name_for_cp(cp);
        if seen_names.contains(&gname) { gname = format!("uni{cp:04X}"); }
        seen_names.insert(gname.clone());

        let sheared = maybe_shear(contours);
        let tt_glyph = contours_to_tt_glyph(&sheared, 0.8);
        raw_contours.push(sheared);
        let instr = hint_simple_glyph(&tt_glyph);
        max_instr_len = max_instr_len.max(instr.len() as u16);
        let lsb = if tt_glyph.is_empty() { 0 } else { tt_glyph.x_min };
        let gid = glyphs.len() as u16;
        cmap.insert(cp, gid);
        gname_to_gid.insert(gname.clone(), gid);
        if matches!(cp, 0x00C6 | 0x00E6 | 0x0152 | 0x0153 | 0x0132 | 0x0133 | 0xFB01 | 0xFB02) {
            lig_gids.push(gid);
        } else {
            base_gids.push(gid);
        }

        // Expose top/bottom anchors for GPOS `mark` on letters
        let is_latin_upper = (0x0041..=0x005A).contains(&cp) || matches!(cp, 0x01A0 | 0x01AF | 0x0391..=0x03A9 | 0x0410..=0x042F);
        let is_latin_lower = (0x0061..=0x007A).contains(&cp) || matches!(cp, 0x0131 | 0x0237 | 0x01A1 | 0x01B0 | 0x03B1..=0x03C9 | 0x0430..=0x044F);
        if is_latin_upper || is_latin_lower {
            let cx = py_round((tt_glyph.x_min as f64 + tt_glyph.x_max as f64) * 0.5) as i16;
            let top_y = if is_latin_upper { CAP_HEIGHT } else { X_HEIGHT };
            let slant_dx = if is_italic { (top_y as f64 * tan_slant).round() as i16 } else { 0 };
            base_anchors.push(BaseAnchor {
                gid,
                top: Some((cx + slant_dx / 2, top_y + 56)),
                bottom: Some((cx - slant_dx / 2, 0)),
            });
        }

        glyphs.push(BuiltGlyph { name: gname, glyph: tt_glyph, advance: (*adv).max(1) as u16, lsb, instructions: instr });
    }

    // 3. Combining Diacritical Marks (U+0300..U+0328, advance = 0, GDEF class 3)
    for (cp, contours, is_top) in &scripts.combining_marks {
        let gname = format!("uni{cp:04X}");
        let sheared = maybe_shear(contours);
        let tt_glyph = contours_to_tt_glyph(&sheared, 0.8);
        raw_contours.push(sheared);
        let lsb = if tt_glyph.is_empty() { 0 } else { tt_glyph.x_min };
        let gid = glyphs.len() as u16;
        cmap.insert(*cp, gid);
        gname_to_gid.insert(gname.clone(), gid);
        mark_class_gids.push(gid);
        let anchor_y = if *is_top { X_HEIGHT + 62 } else { 0 };
        let stack_y = if *is_top { tt_glyph.y_max + 36 } else { tt_glyph.y_min - 36 };
        mark_anchors.push(MarkAnchor {
            gid,
            class: if *is_top { 0 } else { 1 },
            x: 0,
            y: anchor_y,
            stack_x: 0,
            stack_y,
        });
        glyphs.push(BuiltGlyph { name: gname, glyph: tt_glyph, advance: 0, lsb, instructions: Vec::new() });
    }

    // 4. Unencoded standalone marks for composite diacritics
    let mut mark_gids: HashMap<&'static str, (u16, (i16, i16, i16, i16))> = HashMap::new();
    for (mk, contours) in &diac.marks {
        let name = mk.name();
        let sheared = maybe_shear(contours);
        let tt_glyph = contours_to_tt_glyph(&sheared, 0.8);
        raw_contours.push(sheared);
        let bbox = (tt_glyph.x_min, tt_glyph.y_min, tt_glyph.x_max, tt_glyph.y_max);
        let lsb = tt_glyph.x_min;
        let gid = glyphs.len() as u16;
        mark_gids.insert(name, (gid, bbox));
        gname_to_gid.insert(name.to_string(), gid);
        glyphs.push(BuiltGlyph { name: name.to_string(), glyph: tt_glyph, advance: 0, lsb, instructions: Vec::new() });
    }

    // 5. Composite precomposed diacritic glyphs
    for rec in &diac.composites {
        let Some(&base_gid) = cmap.get(&rec.base_cp) else { continue };
        let Some(&(mark_gid, mbb)) = mark_gids.get(rec.mark.name()) else { continue };

        let base_bg = &glyphs[base_gid as usize];
        let base_adv = base_bg.advance;
        let (bx0, by0, bx1, by1) = (base_bg.glyph.x_min, base_bg.glyph.y_min, base_bg.glyph.x_max, base_bg.glyph.y_max);
        let base_cx = (bx0 as f64 + bx1 as f64) * 0.5;
        let mut dx = if matches!(rec.mark, MarkKind::Ogonek) {
            match rec.base_cp {
                0x0041 => py_round(bx1 as f64 - 92.0) as i16,
                0x0061 => py_round(bx1 as f64 - 58.0) as i16,
                0x0045 | 0x0065 => py_round(bx1 as f64 - 72.0) as i16,
                0x0049 | 0x0069 => py_round(base_cx) as i16,
                _ => py_round(base_cx + 38.0) as i16,
            }
        } else if matches!(rec.base_cp, 0x0064 | 0x006C) && matches!(rec.mark, MarkKind::CaronCap | MarkKind::AcuteCap) {
            py_round(bx1 as f64 - 16.0) as i16
        } else {
            py_round(base_cx) as i16
        };
        let dy: i16 = if matches!(rec.mark, MarkKind::AcuteCap | MarkKind::CircumflexCap)
            && matches!(rec.base_cp, 0x0068 | 0x006B)
        {
            120
        } else if matches!(rec.base_cp, 0x0064 | 0x006C) && matches!(rec.mark, MarkKind::CaronCap | MarkKind::AcuteCap) {
            80
        } else if matches!(rec.base_cp, 0x0067) && matches!(rec.mark, MarkKind::AcuteCap) {
            -(CAP_HEIGHT - X_HEIGHT)
        } else {
            0
        };
        if is_italic {
            // Adjust horizontal placement for sheared mark anchor
            dx = dx.saturating_add((dy as f64 * tan_slant).round() as i16);
        }

        let x_min = bx0.min(mbb.0.saturating_add(dx));
        let y_min = by0.min(mbb.1.saturating_add(dy));
        let x_max = bx1.max(mbb.2.saturating_add(dx));
        let y_max = by1.max(mbb.3.saturating_add(dy));

        let mut gname = glyph_name_for_cp(rec.codepoint);
        if seen_names.contains(&gname) { gname = format!("uni{:04X}", rec.codepoint); }
        seen_names.insert(gname.clone());

        let comp_glyph = TtGlyph {
            contours: Vec::new(),
            components: vec![
                TtComponent { glyph_id: base_gid, dx: 0, dy: 0 },
                TtComponent { glyph_id: mark_gid, dx, dy },
            ],
            x_min, y_min, x_max, y_max,
            has_overlap: false,
        };
        let gid = glyphs.len() as u16;
        cmap.insert(rec.codepoint, gid);
        gname_to_gid.insert(gname.clone(), gid);
        base_gids.push(gid);
        raw_contours.push(Vec::new());
        glyphs.push(BuiltGlyph { name: gname, glyph: comp_glyph, advance: base_adv, lsb: x_min, instructions: Vec::new() });
    }

    // 6. Tabular numerals (`zero.tf..nine.tf`) for GSUB `tnum`
    let max_digit_adv = ('0'..='9').map(|d| digits[&d].1).max().unwrap_or(620);
    let tf_adv = ((max_digit_adv as f64 / 10.0).ceil() * 10.0) as u16;
    let tf_names = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
    for (i, d) in ('0'..='9').enumerate() {
        let (contours, orig_adv) = &digits[&d];
        let shift_x = (tf_adv as f64 - *orig_adv as f64) * 0.5;
        let shifted = maybe_shear(&shift_contours(contours, shift_x, 0.0));
        let tt_glyph = contours_to_tt_glyph(&shifted, 0.8);
        raw_contours.push(shifted);
        let instr = hint_simple_glyph(&tt_glyph);
        max_instr_len = max_instr_len.max(instr.len() as u16);
        let lsb = if tt_glyph.is_empty() { 0 } else { tt_glyph.x_min };
        let gname = format!("{}.tf", tf_names[i]);
        let tf_gid = glyphs.len() as u16;
        gname_to_gid.insert(gname.clone(), tf_gid);
        base_gids.push(tf_gid);
        glyphs.push(BuiltGlyph { name: gname, glyph: tt_glyph, advance: tf_adv, lsb, instructions: instr });
    }

    // 7. Case-sensitive punctuation alternates (`*.case`) for GSUB `case`
    let case_specs: &[(u32, &str, f64)] = &[
        (0x002D, "hyphen.case", 56.0),
        (0x2013, "endash.case", 56.0),
        (0x2014, "emdash.case", 56.0),
        (0x0028, "parenleft.case", 42.0),
        (0x0029, "parenright.case", 42.0),
        (0x005B, "bracketleft.case", 42.0),
        (0x005D, "bracketright.case", 42.0),
        (0x007B, "braceleft.case", 42.0),
        (0x007D, "braceright.case", 42.0),
        (0x0040, "at.case", 36.0),
    ];
    for &(cp, name, dy) in case_specs {
        if let Some((contours, adv)) = cp_map.get(&cp) {
            let shifted = maybe_shear(&shift_contours(contours, 0.0, dy));
            let tt_glyph = contours_to_tt_glyph(&shifted, 0.8);
            raw_contours.push(shifted);
            let instr = hint_simple_glyph(&tt_glyph);
            max_instr_len = max_instr_len.max(instr.len() as u16);
            let lsb = if tt_glyph.is_empty() { 0 } else { tt_glyph.x_min };
            let case_gid = glyphs.len() as u16;
            gname_to_gid.insert(name.to_string(), case_gid);
            base_gids.push(case_gid);
            glyphs.push(BuiltGlyph { name: name.to_string(), glyph: tt_glyph, advance: (*adv).max(1) as u16, lsb, instructions: instr });
        }
    }

    MasterData {
        glyphs,
        raw_contours,
        cmap,
        gname_to_gid,
        base_gids,
        lig_gids,
        mark_class_gids,
        mark_anchors,
        base_anchors,
        composites_count: diac.composites.len(),
        max_instr_len,
    }
}

fn build_otl_for_master(spec: &WeightSpec, m: &MasterData) -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<(u16, u16, i16)>) {
    let tf_names = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
    let mut tnum_pairs = Vec::new();
    for (i, d) in ('0'..='9').enumerate() {
        let tf_name = format!("{}.tf", tf_names[i]);
        if let (Some(&src), Some(&dst)) = (m.cmap.get(&(d as u32)), m.gname_to_gid.get(&tf_name)) {
            tnum_pairs.push((src, dst));
        }
    }
    let case_cps = [
        (0x002Du32, "hyphen.case"), (0x2013, "endash.case"), (0x2014, "emdash.case"),
        (0x0028, "parenleft.case"), (0x0029, "parenright.case"),
        (0x005B, "bracketleft.case"), (0x005D, "bracketright.case"),
        (0x007B, "braceleft.case"), (0x007D, "braceright.case"),
        (0x0040, "at.case"),
    ];
    let mut case_pairs = Vec::new();
    for (cp, gn) in case_cps {
        if let (Some(&src), Some(&dst)) = (m.cmap.get(&cp), m.gname_to_gid.get(gn)) {
            case_pairs.push((src, dst));
        }
    }
    let mut frac_ligs = Vec::new();
    for (num, den, out_cp) in [('1', '4', 0x00BCu32), ('1', '2', 0x00BD), ('3', '4', 0x00BE)] {
        if let (Some(&ng), Some(&sg), Some(&dg), Some(&fg)) = (
            m.cmap.get(&(num as u32)),
            m.cmap.get(&('/' as u32)),
            m.cmap.get(&(den as u32)),
            m.cmap.get(&out_cp),
        ) {
            frac_ligs.push((vec![ng, sg, dg], fg));
        }
    }
    let mut liga_ligs = Vec::new();
    if let (Some(&fg), Some(&ig), Some(&fig)) = (m.cmap.get(&('f' as u32)), m.cmap.get(&('i' as u32)), m.cmap.get(&0xFB01)) {
        liga_ligs.push((vec![fg, ig], fig));
    }
    if let (Some(&fg), Some(&lg), Some(&flg)) = (m.cmap.get(&('f' as u32)), m.cmap.get(&('l' as u32)), m.cmap.get(&0xFB02)) {
        liga_ligs.push((vec![fg, lg], flg));
    }

    let gdef = build_gdef(&m.base_gids, &m.lig_gids, &m.mark_class_gids);
    let gsub = build_gsub(&GsubInput { case_pairs, frac_ligs, liga_ligs, tnum_pairs });
    let (left_classes, right_classes, matrix, legacy_pairs) = build_kerning(spec, &m.cmap, &m.gname_to_gid);
    let gpos = build_gpos(&left_classes, &right_classes, &matrix, &m.mark_anchors, &m.base_anchors);
    (gdef, gsub, gpos, legacy_pairs)
}

fn write_font_file(out_dir: &Path, file_name: &str, bytes: &[u8]) -> Result<(), String> {
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    fs::write(out_dir.join(file_name), bytes).map_err(|e| e.to_string())
}

fn sync_compatible_masters(masters: &mut [MasterData], max_err: f64) {
    if masters.len() != 4 {
        return;
    }
    let ng = masters[0].glyphs.len();
    for gid in 0..ng {
        if masters.iter().any(|m| m.glyphs[gid].glyph.is_empty() || m.glyphs[gid].glyph.is_composite()) {
            continue;
        }
        let raw_refs: [&[geometry::Contour]; 4] = [
            &masters[0].raw_contours[gid],
            &masters[1].raw_contours[gid],
            &masters[2].raw_contours[gid],
            &masters[3].raw_contours[gid],
        ];
        if let Some([g0, g1, g2, g3]) = contours_to_tt_glyphs_compatible(&raw_refs, max_err) {
            let new_gs = [g0, g1, g2, g3];
            for (k, tt) in new_gs.into_iter().enumerate() {
                let instr = if masters[k].glyphs[gid].instructions.is_empty() {
                    Vec::new()
                } else {
                    hint_simple_glyph(&tt)
                };
                masters[k].max_instr_len = masters[k].max_instr_len.max(instr.len() as u16);
                let lsb = if tt.is_empty() { 0 } else { tt.x_min };
                masters[k].glyphs[gid].glyph = tt;
                masters[k].glyphs[gid].lsb = lsb;
                masters[k].glyphs[gid].instructions = instr;
            }
        }
    }
    // Recompute composite glyph bboxes and lsb strictly from synchronized component bboxes
    for m in masters.iter_mut() {
        for gid in 0..ng {
            if !m.glyphs[gid].glyph.is_composite() {
                continue;
            }
            let comps = m.glyphs[gid].glyph.components.clone();
            let mut x_min = i16::MAX;
            let mut y_min = i16::MAX;
            let mut x_max = i16::MIN;
            let mut y_max = i16::MIN;
            for c in comps {
                let cg = &m.glyphs[c.glyph_id as usize].glyph;
                x_min = x_min.min(cg.x_min.saturating_add(c.dx));
                y_min = y_min.min(cg.y_min.saturating_add(c.dy));
                x_max = x_max.max(cg.x_max.saturating_add(c.dx));
                y_max = y_max.max(cg.y_max.saturating_add(c.dy));
            }
            m.glyphs[gid].glyph.x_min = x_min;
            m.glyphs[gid].glyph.y_min = y_min;
            m.glyphs[gid].glyph.x_max = x_max;
            m.glyphs[gid].glyph.y_max = y_max;
            m.glyphs[gid].lsb = x_min;
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let mut out_dir = PathBuf::from("dist");
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--out" && i + 1 < args.len() {
            out_dir = PathBuf::from(&args[i + 1]);
            i += 2;
        } else {
            eprintln!("Usage: damocles-builder [--out <dir>]");
            return ExitCode::FAILURE;
        }
    }

    let ps_family = FAMILY_NAME.replace(' ', "");
    let mut roman_masters: Vec<MasterData> = WEIGHTS.iter().map(|spec| assemble_master(spec, false)).collect();
    sync_compatible_masters(&mut roman_masters, 0.8);

    // 1. Build 4 static Roman weights (hinted, point-compatible with VF!)
    for (idx, spec) in WEIGHTS.iter().enumerate() {
        let m = &roman_masters[idx];
        let (gdef, gsub, gpos, legacy_pairs) = build_otl_for_master(spec, m);
        let hinting = build_hinting_tables(spec, m.max_instr_len);
        let bytes = serialize_ttf(
            spec,
            &m.glyphs,
            &m.cmap,
            &legacy_pairs,
            ExtraTables {
                gdef: Some(gdef),
                gsub: Some(gsub),
                gpos: Some(gpos),
                hinting: Some(hinting),
                fvar: None,
                stat: None,
                gvar: None,
                extra_names: Vec::new(),
                is_italic: false,
                is_variable: false,
            },
        );
        let fname = format!("{ps_family}-{}.ttf", spec.style);
        if let Err(e) = write_font_file(&out_dir, &fname, &bytes) {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
        println!(
            "Built {:<30} ({} glyphs, {} comp, {} cmap, {} kern, {:.1} KB)",
            fname, m.glyphs.len(), m.composites_count, m.cmap.len(), legacy_pairs.len(), bytes.len() as f64 / 1024.0
        );
    }

    // 2. Build 4 static Geometric Oblique/Italic weights (hinted!)
    for spec in WEIGHTS {
        let m = assemble_master(spec, true);
        let (gdef, gsub, gpos, legacy_pairs) = build_otl_for_master(spec, &m);
        let hinting = build_hinting_tables(spec, m.max_instr_len);
        let bytes = serialize_ttf(
            spec,
            &m.glyphs,
            &m.cmap,
            &legacy_pairs,
            ExtraTables {
                gdef: Some(gdef),
                gsub: Some(gsub),
                gpos: Some(gpos),
                hinting: Some(hinting),
                fvar: None,
                stat: None,
                gvar: None,
                extra_names: Vec::new(),
                is_italic: true,
                is_variable: false,
            },
        );
        let fname = if spec.style == "Regular" {
            format!("{ps_family}-Italic.ttf")
        } else {
            format!("{ps_family}-{}Italic.ttf", spec.style)
        };
        if let Err(e) = write_font_file(&out_dir, &fname, &bytes) {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
        println!(
            "Built {:<30} ({} glyphs, {} comp, {} cmap, {} kern, {:.1} KB)",
            fname, m.glyphs.len(), m.composites_count, m.cmap.len(), legacy_pairs.len(), bytes.len() as f64 / 1024.0
        );
    }

    // 3. Build Variable Font: DamoclesSans[wght].ttf (fvar + STAT + gvar)
    {
        let base_spec = &WEIGHTS[0];
        let base_m = &roman_masters[0];
        let (gdef, gsub, gpos, legacy_pairs) = build_otl_for_master(base_spec, base_m);
        let (gvar, compat, nonempty) = build_gvar(&[
            &roman_masters[0].glyphs,
            &roman_masters[1].glyphs,
            &roman_masters[2].glyphs,
            &roman_masters[3].glyphs,
        ]);
        let extra_names = vec![
            (256u16, "Weight".to_string()),
            (257, "Regular".to_string()),
            (258, "Medium".to_string()),
            (259, "SemiBold".to_string()),
            (260, "Bold".to_string()),
        ];
        let bytes = serialize_ttf(
            base_spec,
            &base_m.glyphs,
            &base_m.cmap,
            &legacy_pairs,
            ExtraTables {
                gdef: Some(gdef),
                gsub: Some(gsub),
                gpos: Some(gpos),
                hinting: None, // Variable fonts render cleanly via grayscale/gasp
                fvar: Some(build_fvar()),
                stat: Some(build_stat()),
                gvar: Some(gvar),
                extra_names,
                is_italic: false,
                is_variable: true,
            },
        );
        let fname = format!("{ps_family}[wght].ttf");
        if let Err(e) = write_font_file(&out_dir, &fname, &bytes) {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
        println!(
            "Built {:<30} ({} glyphs, gvar compat {compat}/{nonempty}, {:.1} KB)",
            fname, base_m.glyphs.len(), bytes.len() as f64 / 1024.0
        );
    }

    ExitCode::SUCCESS
}
