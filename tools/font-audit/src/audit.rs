//! Pro-grade OpenType/TrueType audit checks inspired by FontBakery.

use std::collections::{BTreeMap, BTreeSet};

use crate::ttf::{tag_str, Font, GlyphData, Point};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Pass,
    Info,
    Warn,
    Fail,
}

impl Severity {
    pub fn label(self) -> &'static str {
        match self {
            Severity::Pass => "PASS",
            Severity::Info => "INFO",
            Severity::Warn => "WARN",
            Severity::Fail => "FAIL",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Finding {
    pub severity: Severity,
    pub category: &'static str,
    pub message: String,
}

pub struct AuditReport {
    pub file_name: String,
    #[allow(dead_code)]
    pub style: String,
    pub findings: Vec<Finding>,
    pub stats: FontStats,
}

#[derive(Debug, Clone, Default)]
pub struct FontStats {
    pub file_bytes: usize,
    pub num_glyphs: usize,
    pub composite_glyphs: usize,
    pub empty_glyphs: usize,
    pub cmap_count: usize,
    pub kern_pairs: usize,
    pub has_gpos: bool,
    pub has_gsub: bool,
    pub has_gdef: bool,
    pub has_gasp: bool,
    pub has_hinting: bool,
    pub total_points: usize,
    pub max_points_glyph: (String, usize),
    pub overlapping_glyphs: usize,
    pub duplicate_shape_groups: usize,
    pub polygonized_glyphs: usize,
    pub weight_class: u16,
    pub digit_widths: Vec<(char, u16)>,
}

impl AuditReport {
    fn push(&mut self, severity: Severity, category: &'static str, message: impl Into<String>) {
        self.findings.push(Finding {
            severity,
            category,
            message: message.into(),
        });
    }
}

fn glyph_name(font: &Font, gid: u16) -> String {
    font.glyph_names
        .get(gid as usize)
        .cloned()
        .unwrap_or_else(|| format!("gid{gid}"))
}

fn get_name(font: &Font, name_id: u16) -> Option<String> {
    font.names
        .iter()
        .find(|n| n.platform_id == 3 && n.encoding_id == 1 && n.language_id == 0x0409 && n.name_id == name_id)
        .or_else(|| font.names.iter().find(|n| n.name_id == name_id))
        .map(|n| n.value.clone())
}

pub fn audit_font(file_name: &str, font: &Font) -> AuditReport {
    let style = get_name(font, 17)
        .or_else(|| get_name(font, 2))
        .unwrap_or_else(|| "Unknown".into());
    let mut r = AuditReport {
        file_name: file_name.to_string(),
        style,
        findings: Vec::new(),
        stats: FontStats {
            file_bytes: font.data.len(),
            num_glyphs: font.maxp.num_glyphs as usize,
            cmap_count: font.cmap.len(),
            kern_pairs: font.kern_pairs.len(),
            has_gpos: font.tables.contains_key(b"GPOS"),
            has_gsub: font.tables.contains_key(b"GSUB"),
            has_gdef: font.tables.contains_key(b"GDEF"),
            has_gasp: font.tables.contains_key(b"gasp"),
            has_hinting: font.tables.contains_key(b"fpgm")
                || font.tables.contains_key(b"prep")
                || font.tables.contains_key(b"cvt "),
            weight_class: font.os2.as_ref().map_or(0, |o| o.us_weight_class),
            ..Default::default()
        },
    };

    check_tables(font, &mut r);
    check_metrics_and_os2(font, &mut r);
    check_names_and_post(font, &mut r);
    check_coverage_and_cmap(font, &mut r);
    check_outlines(font, &mut r);
    check_duplicates(font, &mut r);
    check_spacing_and_kerning(font, &mut r);
    check_hinting(font, &mut r);

    r
}

fn check_tables(font: &Font, r: &mut AuditReport) {
    if font.sfnt_version == 0x0001_0000 {
        r.push(Severity::Pass, "SFNT", "Valid TrueType SFNT header (0x00010000)");
    } else {
        r.push(Severity::Warn, "SFNT", format!("Unexpected sfnt_version: 0x{:08X}", font.sfnt_version));
    }

    if font.head.magic_number != 0x5F0F_3CF5 {
        r.push(Severity::Fail, "SFNT", format!("Invalid head.magicNumber: 0x{:08X}", font.head.magic_number));
    }
    if font.bad_checksums.is_empty() && font.head_checksum_adj_ok {
        r.push(Severity::Pass, "SFNT", "All table checksums and head.checkSumAdjustment are valid");
    } else {
        if !font.bad_checksums.is_empty() {
            r.push(Severity::Fail, "SFNT", format!("Bad table checksums: {}", font.bad_checksums.join(", ")));
        }
        if !font.head_checksum_adj_ok {
            r.push(Severity::Fail, "SFNT", "head.checkSumAdjustment mismatch");
        }
    }

    let core: &[&[u8; 4]] = &[b"head", b"hhea", b"maxp", b"OS/2", b"hmtx", b"cmap", b"loca", b"glyf", b"name", b"post"];
    let missing_core: Vec<String> = core
        .iter()
        .filter(|t| !font.tables.contains_key(**t))
        .map(|t| tag_str(t))
        .collect();
    if missing_core.is_empty() {
        r.push(Severity::Pass, "Tables", "All 10 core TrueType tables present");
    } else {
        r.push(Severity::Fail, "Tables", format!("Missing core tables: {}", missing_core.join(", ")));
    }

    let ot_layout: &[(&[u8; 4], &str)] = &[
        (b"GPOS", "modern kerning, mark/mkmk anchoring"),
        (b"GSUB", "ligatures, small caps, stylistic sets, locl, frac, tabular/oldstyle figures"),
        (b"GDEF", "glyph classes & mark attachment defs"),
    ];
    let missing_ot: Vec<String> = ot_layout
        .iter()
        .filter(|(t, _)| !font.tables.contains_key(*t))
        .map(|(t, why)| format!("{} ({})", tag_str(t), why))
        .collect();
    if !missing_ot.is_empty() {
        r.push(
            Severity::Fail,
            "OpenType",
            format!("Missing OpenType Layout tables: {}", missing_ot.join("; ")),
        );
    }

    if !font.tables.contains_key(b"gasp") {
        r.push(Severity::Warn, "Rendering", "Missing gasp table (controls antialiasing/grid-fitting per PPEM on Windows)");
    }
    if font.tables.contains_key(b"fvar") {
        let has_stat = font.tables.contains_key(b"STAT");
        let has_gvar = font.tables.contains_key(b"gvar");
        if has_stat && has_gvar {
            r.push(Severity::Pass, "Family", "Variable font tables present: fvar, STAT, gvar");
        } else {
            r.push(Severity::Warn, "Family", format!("Incomplete variable font tables (STAT={has_stat}, gvar={has_gvar})"));
        }
    } else {
        r.push(Severity::Info, "Family", "Static TTF");
    }

    let mut otl_info = Vec::new();
    for (tag, label) in [(b"GDEF", "GDEF"), (b"GSUB", "GSUB"), (b"GPOS", "GPOS")] {
        if let Some(rec) = font.tables.get(tag) {
            let start = rec.offset as usize;
            let len = rec.length as usize;
            if let Some(tbl) = font.data.get(start..start.saturating_add(len)) {
                if tbl.len() >= 10 {
                    let maj = u16::from_be_bytes([tbl[0], tbl[1]]);
                    let min = u16::from_be_bytes([tbl[2], tbl[3]]);
                    if tag == b"GDEF" {
                        otl_info.push(format!("{label} v{maj}.{min} ({len} B)"));
                    } else {
                        let feat_off = u16::from_be_bytes([tbl[6], tbl[7]]) as usize;
                        let mut tags = Vec::new();
                        if feat_off + 2 <= tbl.len() {
                            let fcnt = u16::from_be_bytes([tbl[feat_off], tbl[feat_off + 1]]) as usize;
                            for i in 0..fcnt {
                                let o = feat_off + 2 + i * 6;
                                if o + 4 <= tbl.len() {
                                    tags.push(String::from_utf8_lossy(&tbl[o..o + 4]).into_owned());
                                }
                            }
                        }
                        otl_info.push(format!("{label} v{maj}.{min} [{}] ({len} B)", tags.join(",")));
                    }
                }
            }
        }
    }
    if !otl_info.is_empty() {
        r.push(Severity::Pass, "OpenType", format!("Valid OpenType Layout tables: {}", otl_info.join(" | ")));
    }

    let present: Vec<String> = font.tables.keys().map(tag_str).collect();
    r.push(Severity::Info, "Tables", format!("Tables ({}): {}", present.len(), present.join(", ")));
}

fn check_metrics_and_os2(font: &Font, r: &mut AuditReport) {
    let h = &font.head;
    if h.units_per_em == 1000 || h.units_per_em == 2048 {
        r.push(Severity::Pass, "Metrics", format!("Standard unitsPerEm = {}", h.units_per_em));
    } else {
        r.push(Severity::Warn, "Metrics", format!("Unusual unitsPerEm = {}", h.units_per_em));
    }

    // Actual glyph bounds across non-empty glyphs
    let mut g_ymin = i16::MAX;
    let mut g_ymax = i16::MIN;
    let mut g_xmin = i16::MAX;
    let mut g_xmax = i16::MIN;
    for g in &font.glyphs {
        if g.number_of_contours != 0 {
            g_ymin = g_ymin.min(g.y_min);
            g_ymax = g_ymax.max(g.y_max);
            g_xmin = g_xmin.min(g.x_min);
            g_xmax = g_xmax.max(g.x_max);
        }
    }
    if g_ymin <= g_ymax {
        if h.y_min != g_ymin || h.y_max != g_ymax || h.x_min != g_xmin || h.x_max != g_xmax {
            r.push(
                Severity::Warn,
                "Metrics",
                format!(
                    "head bbox ({},{})..({},{}) differs from glyf extremes ({},{})..({},{})",
                    h.x_min, h.y_min, h.x_max, h.y_max, g_xmin, g_ymin, g_xmax, g_ymax
                ),
            );
        } else {
            r.push(
                Severity::Pass,
                "Metrics",
                format!("head bbox matches glyf extremes: x=[{g_xmin}..{g_xmax}] y=[{g_ymin}..{g_ymax}]"),
            );
        }
    }

    if let Some(os2) = &font.os2 {
        let hhea = &font.hhea;
        // Cross-platform line height check
        let hhea_total = (hhea.ascender as i32 - hhea.descender as i32 + hhea.line_gap as i32) as i32;
        let typo_total = os2.s_typo_ascender as i32 - os2.s_typo_descender as i32 + os2.s_typo_line_gap as i32;
        let win_total = os2.us_win_ascent as i32 + os2.us_win_descent as i32;
        let use_typo = (os2.fs_selection & 0x0080) != 0;

        if hhea.ascender == os2.s_typo_ascender
            && hhea.descender == os2.s_typo_descender
            && hhea.line_gap == os2.s_typo_line_gap
        {
            r.push(
                Severity::Pass,
                "Metrics",
                format!("hhea matches sTypo metrics ({}/{}/{}, total {hhea_total} = {:.2}em)", hhea.ascender, hhea.descender, hhea.line_gap, hhea_total as f64 / h.units_per_em as f64),
            );
        } else {
            r.push(Severity::Warn, "Metrics", format!("hhea ({}/{}/{}) != sTypo ({}/{}/{})", hhea.ascender, hhea.descender, hhea.line_gap, os2.s_typo_ascender, os2.s_typo_descender, os2.s_typo_line_gap));
        }

        if use_typo {
            r.push(Severity::Pass, "Metrics", "OS/2.fsSelection USE_TYPO_METRICS (bit 7) is set");
        } else {
            r.push(Severity::Warn, "Metrics", "OS/2.fsSelection USE_TYPO_METRICS (bit 7) is NOT set");
        }

        if g_ymax > os2.us_win_ascent as i16 || (-g_ymin) > os2.us_win_descent as i16 {
            r.push(
                Severity::Fail,
                "Metrics",
                format!(
                    "Vertical clipping risk: glyf y=[{g_ymin}..{g_ymax}] exceeds usWin=[-{}, {}]",
                    os2.us_win_descent, os2.us_win_ascent
                ),
            );
        } else {
            r.push(
                Severity::Pass,
                "Metrics",
                format!(
                    "No clipping: usWinAscent={} / usWinDescent={} (total {win_total} = {:.2}em; typo total {typo_total})",
                    os2.us_win_ascent, os2.us_win_descent, win_total as f64 / h.units_per_em as f64
                ),
            );
        }

        // Google Fonts recommends lineGap == 0 and matching hhea/typo to avoid browser differences
        if os2.s_typo_line_gap > 0 {
            r.push(
                Severity::Info,
                "Metrics",
                format!("sTypoLineGap/hhea.lineGap is {} (Google Fonts convention prefers 0 with lineGap folded into asc/desc for consistent cursor/selection boxes)", os2.s_typo_line_gap),
            );
        }

        // Check fsSelection vs macStyle
        let os2_bold = (os2.fs_selection & 0x0020) != 0;
        let os2_reg = (os2.fs_selection & 0x0040) != 0;
        let os2_italic = (os2.fs_selection & 0x0001) != 0;
        let mac_bold = (h.mac_style & 0x0001) != 0;
        let mac_italic = (h.mac_style & 0x0002) != 0;
        if os2_bold != mac_bold || os2_italic != mac_italic {
            r.push(Severity::Fail, "Metrics", "OS/2.fsSelection and head.macStyle bold/italic bits disagree");
        }
        if os2.us_weight_class == 700 && !os2_bold {
            r.push(Severity::Fail, "Metrics", "usWeightClass=700 but BOLD bit not set");
        }
        if (os2.us_weight_class == 500 || os2.us_weight_class == 600) && os2_reg {
            let id2 = get_name(font, 2).unwrap_or_default();
            if id2 != "Regular" {
                r.push(
                    Severity::Fail,
                    "Naming",
                    format!(
                        "OS/2.fsSelection REGULAR bit is set on weight {}, while nameID 2 is '{}' (must be 'Regular' for RIBBI)",
                        os2.us_weight_class, id2
                    ),
                );
            }
        }

        // fsType embedding
        if os2.fs_type == 0 {
            r.push(Severity::Pass, "Licensing", "OS/2.fsType = 0 (Installable embedding, matches SIL OFL 1.1)");
        } else {
            r.push(Severity::Warn, "Licensing", format!("OS/2.fsType = 0x{:04X} (expected 0 for OFL)", os2.fs_type));
        }

        // ulUnicodeRange sanity check (e.g. FontBuilder often leaves default bits stale)
        let has_arrows = (0x2190u32..=0x21FF).any(|cp| font.cmap.contains_key(&cp));
        let arrows_bit = (os2.ul_unicode_range[1] & (1 << (37 - 32))) != 0;
        let has_gen_punct = (0x2010u32..=0x2027).any(|cp| font.cmap.contains_key(&cp));
        let punct_bit = (os2.ul_unicode_range[0] & (1 << 31)) != 0;
        let has_currency = font.cmap.contains_key(&0x20AC);
        let currency_bit = (os2.ul_unicode_range[1] & (1 << (33 - 32))) != 0;
        let mut range_mismatches = Vec::new();
        if has_arrows && !arrows_bit {
            range_mismatches.push("Arrows bit 37");
        }
        if has_gen_punct && !punct_bit {
            range_mismatches.push("General Punctuation bit 31");
        }
        if has_currency && !currency_bit {
            range_mismatches.push("Currency Symbols bit 33");
        }
        if !range_mismatches.is_empty() {
            r.push(
                Severity::Warn,
                "OS/2",
                format!("ulUnicodeRange missing bits for present glyphs: {}", range_mismatches.join(", ")),
            );
        }

        // xHeight & capHeight check against actual H and x
        let actual_h = glyph_bbox_for_cp(font, 'H' as u32).map(|b| b.3);
        let actual_x = glyph_bbox_for_cp(font, 'x' as u32).map(|b| b.3);
        if let (Some(sc), Some(ah)) = (os2.s_cap_height, actual_h) {
            if sc != ah {
                r.push(Severity::Warn, "Metrics", format!("OS/2.sCapHeight ({sc}) != actual 'H' top ({ah})"));
            }
        }
        if let (Some(sx), Some(ax)) = (os2.sx_height, actual_x) {
            if sx != ax {
                r.push(Severity::Warn, "Metrics", format!("OS/2.sxHeight ({sx}) != actual 'x' top ({ax})"));
            }
        }

        // Vendor ID & PANOSE
        let vend = String::from_utf8_lossy(&os2.ach_vend_id);
        let panose_nonzero = os2.panose.iter().any(|&b| b != 0);
        r.push(
            Severity::Info,
            "OS/2",
            format!(
                "v{} weight={} width={} vend='{}' panose={:?} (non-zero={}) sFamilyClass={}",
                os2.version, os2.us_weight_class, os2.us_width_class, vend, os2.panose, panose_nonzero, os2.s_family_class
            ),
        );
        if os2.s_family_class == 0 {
            r.push(Severity::Info, "OS/2", "sFamilyClass is 0 (no classification; sans-serif geometric is typically 0x0805)");
        }
    } else {
        r.push(Severity::Fail, "OS/2", "Missing OS/2 table");
    }

    // Check head.flags bits (bit 3 = ppem integer scaling, bit 1 = x-lsb at 0, bit 0 = baseline at y=0)
    if h.flags & 0x0001 == 0 || h.flags & 0x0002 == 0 {
        r.push(Severity::Info, "Metrics", format!("head.flags = 0x{:04X} (expected bits 0 & 1 baseline/lsb)", h.flags));
    }
    if h.flags & (1 << 3) != 0 && !r.stats.has_hinting {
        r.push(Severity::Info, "Hinting", format!("head.flags = 0x{:04X} has bit 3 (force PPEM integer scaling) set without TrueType hinting", h.flags));
    }
}

fn check_names_and_post(font: &Font, r: &mut AuditReport) {
    let required_ids = [0, 1, 2, 3, 4, 5, 6];
    let missing: Vec<u16> = required_ids.iter().copied().filter(|id| get_name(font, *id).is_none()).collect();
    if !missing.is_empty() {
        r.push(Severity::Fail, "Naming", format!("Missing required nameIDs: {:?}", missing));
    }

    let id1 = get_name(font, 1).unwrap_or_default();
    let id2 = get_name(font, 2).unwrap_or_default();
    let id4 = get_name(font, 4).unwrap_or_default();
    let id6 = get_name(font, 6).unwrap_or_default();
    let id16 = get_name(font, 16);
    let id17 = get_name(font, 17);

    // RIBBI check
    let ribbi_ok = matches!(id2.as_str(), "Regular" | "Bold" | "Italic" | "Bold Italic");
    if !ribbi_ok {
        r.push(
            Severity::Fail,
            "Naming",
            format!(
                "Non-RIBBI legacy style nameID 2 = '{}' (nameID 1 = '{}'). Windows GDI/Word require nameID 1 = '{}', nameID 2 = 'Regular', nameID 16 = '{}', nameID 17 = '{}'",
                id2, id1, id4, id16.as_deref().unwrap_or(&id1), id17.as_deref().unwrap_or(&id2)
            ),
        );
    } else {
        r.push(
            Severity::Pass,
            "Naming",
            format!("RIBBI naming valid: ID1='{id1}' ID2='{id2}' ID4='{id4}' ID6='{id6}'"),
        );
    }

    // Check license & copyright
    if get_name(font, 13).is_some() && get_name(font, 14).is_some() {
        r.push(Severity::Pass, "Licensing", "nameID 13 (license) and 14 (license URL) populated");
    } else {
        r.push(Severity::Warn, "Licensing", "Missing license description/URL in name table");
    }

    // Check Mac platform name records (optional, modern fonts often use Win-only or both)
    let has_win_names = font.names.iter().any(|n| n.platform_id == 3);
    let has_mac_names = font.names.iter().any(|n| n.platform_id == 1);
    r.push(Severity::Info, "Naming", format!("name records: {} (Windows={}, Mac={})", font.names.len(), has_win_names, has_mac_names));

    if let Some(post) = &font.post {
        let ver_str = match post.version {
            0x0002_0000 => "2.0",
            0x0003_0000 => "3.0",
            _ => "other",
        };
        if post.version == 0x0002_0000 {
            r.push(
                Severity::Pass,
                "Post",
                format!("post v{ver_str} (italic={}, underline={}/{}, fixed={})", post.italic_angle, post.underline_position, post.underline_thickness, post.is_fixed_pitch),
            );
        } else {
            r.push(Severity::Info, "Post", format!("post v{ver_str}"));
        }
        if post.italic_angle != 0.0 && font.os2.as_ref().map_or(false, |o| o.fs_selection & 1 == 0) {
            r.push(Severity::Warn, "Post", "Non-zero italicAngle without ITALIC fsSelection bit");
        }
    } else {
        r.push(Severity::Fail, "Post", "Missing post table");
    }
}

fn check_coverage_and_cmap(font: &Font, r: &mut AuditReport) {
    let has_win_bmp = font.cmap_subtables.iter().any(|s| s.platform_id == 3 && s.encoding_id == 1 && s.format == 4);
    let has_win_full = font.cmap_subtables.iter().any(|s| s.platform_id == 3 && s.encoding_id == 10 && s.format == 12);
    if has_win_bmp {
        r.push(Severity::Pass, "Cmap", format!("cmap format 4 (3,1) present (format 12 present: {has_win_full})"));
    } else {
        r.push(Severity::Fail, "Cmap", "Missing Windows Unicode BMP cmap subtable (platform 3, encoding 1, format 4)");
    }

    // Coverage benchmarks
    let ascii: Vec<u32> = (0x0020..=0x007E).collect();
    let latin1: Vec<u32> = (0x00A0..=0x00FF).collect();
    let latin_ext_a: Vec<u32> = (0x0100..=0x017F).collect(); // Polish, Czech, Slovak, Hungarian, Turkish, Baltic, Croatian
    let romanian: Vec<u32> = vec![0x0218, 0x0219, 0x021A, 0x021B]; // Ș ș Ț ț
    let vietnamese_sample: Vec<u32> = vec![
        0x0110, 0x0111, 0x01A0, 0x01A1, 0x01AF, 0x01B0,
        0x1EA0, 0x1EA1, 0x1EA2, 0x1EA3, 0x1EC6, 0x1EC7, 0x1ED8, 0x1ED9,
    ];
    let pro_punct_misc: Vec<u32> = vec![
        0x0152, 0x0153, // Œ œ
        0x0178,         // Ÿ
        0x0192,         // ƒ
        0x02C6, 0x02DC, // ˆ ˜ (modifier spacing accents)
        0x2030,         // ‰
        0x2039, 0x203A, // ‹ ›
        0x2122,         // ™
        0x2212,         // − (true minus!)
        0x2260, 0x2264, 0x2265, // ≠ ≤ ≥
        0xFB01, 0xFB02, // ﬁ ﬂ
        0x1E9E,         // ẞ (capital sharp s)
    ];
    let currencies: Vec<u32> = vec![
        0x0024, 0x00A2, 0x00A3, 0x00A4, 0x00A5, 0x20AC, // present
        0x20B9, 0x20BD, 0x20A9, 0x20BA, 0x20B4, 0x20AB, // ₹ ₽ ₩ ₺ ₴ ₫
    ];
    let greek: Vec<u32> = (0x0391..=0x03C9).filter(|&c| c != 0x03A2).collect();
    let cyrillic: Vec<u32> = (0x0410..=0x044F).collect();

    let count = |cps: &[u32]| cps.iter().filter(|c| font.cmap.contains_key(c)).count();
    let miss_chars = |cps: &[u32]| -> String {
        cps.iter()
            .filter(|c| !font.cmap.contains_key(c))
            .filter_map(|&c| char::from_u32(c))
            .collect()
    };

    r.push(
        Severity::Info,
        "Coverage",
        format!(
            "ASCII {}/{}, Latin-1 {}/{}, Latin Ext-A {}/{}, Romanian {}/{}, Vietnamese-core {}/{}, Greek {}/{}, Cyrillic {}/{}",
            count(&ascii), ascii.len(),
            count(&latin1), latin1.len(),
            count(&latin_ext_a), latin_ext_a.len(),
            count(&romanian), romanian.len(),
            count(&vietnamese_sample), vietnamese_sample.len(),
            count(&greek), greek.len(),
            count(&cyrillic), cyrillic.len(),
        ),
    );

    if count(&ascii) == ascii.len() && count(&latin1) == latin1.len() {
        r.push(Severity::Pass, "Coverage", "Complete Basic Latin (ASCII) + Latin-1 Supplement");
    } else {
        r.push(Severity::Fail, "Coverage", "Incomplete ASCII or Latin-1 Supplement");
    }

    if count(&latin_ext_a) < latin_ext_a.len() {
        r.push(
            Severity::Warn,
            "Coverage",
            format!("Latin Extended-A is {}/{} — missing Central/Eastern European, Polish, Czech, Slovak, Hungarian, Baltic, Turkish, Croatian, Œ/œ, Ÿ", count(&latin_ext_a), latin_ext_a.len()),
        );
    }
    if count(&pro_punct_misc) < pro_punct_misc.len() {
        r.push(
            Severity::Warn,
            "Coverage",
            format!("Missing {}/{} common Western/Windows-1252/UI glyphs: {}", pro_punct_misc.len() - count(&pro_punct_misc), pro_punct_misc.len(), miss_chars(&pro_punct_misc)),
        );
    }
    if count(&currencies) < currencies.len() {
        r.push(
            Severity::Info,
            "Coverage",
            format!("Missing global currency symbols: {}", miss_chars(&currencies)),
        );
    }

    // Check .notdef
    if let Some(g0) = font.glyphs.first() {
        if g0.number_of_contours > 0 {
            r.push(Severity::Pass, "Cmap", ".notdef at GID 0 has visible outlines");
        } else {
            r.push(Severity::Warn, "Cmap", ".notdef at GID 0 is empty");
        }
    }
    if font.cmap.values().any(|&gid| gid == 0) {
        r.push(Severity::Fail, "Cmap", "A Unicode codepoint maps to GID 0 (.notdef)");
    }

    // Check space & NBSP
    let sp = font.cmap.get(&0x0020).and_then(|&gid| font.hmtx.get(gid as usize)).map(|m| m.0);
    let nbsp = font.cmap.get(&0x00A0).and_then(|&gid| font.hmtx.get(gid as usize)).map(|m| m.0);
    match (sp, nbsp) {
        (Some(a), Some(b)) if a == b => r.push(Severity::Pass, "Cmap", format!("space and NBSP match advance width ({a})")),
        (Some(a), Some(b)) => r.push(Severity::Warn, "Cmap", format!("space ({a}) != NBSP ({b}) advance width")),
        _ => r.push(Severity::Warn, "Cmap", "Missing space or NBSP"),
    }

    // Check soft hyphen U+00AD (should usually be empty/invisible in modern text rendering fallback)
    if let Some(&gid) = font.cmap.get(&0x00AD) {
        if let Some(g) = font.glyphs.get(gid as usize) {
            if g.number_of_contours != 0 {
                r.push(
                    Severity::Warn,
                    "Cmap",
                    "U+00AD (soft hyphen) draws visible ink — verify whether intended for UI fallback (some engines render it visibly when mapped with outlines)",
                );
            }
        }
    }

    // Check space glyph has no outlines
    if let Some(&gid) = font.cmap.get(&0x0020) {
        if font.glyphs.get(gid as usize).map_or(false, |g| g.number_of_contours != 0) {
            r.push(Severity::Fail, "Cmap", "U+0020 (space) has non-empty contours");
        }
    }
    // Check combining marks? (None currently)
}

fn contour_signed_area(pts: &[Point]) -> f64 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut area = 0.0f64;
    let n = pts.len();
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        area += a.x as f64 * b.y as f64 - b.x as f64 * a.y as f64;
    }
    0.5 * area
}

fn contour_bbox(pts: &[Point]) -> (i16, i16, i16, i16) {
    let mut x0 = i16::MAX;
    let mut y0 = i16::MAX;
    let mut x1 = i16::MIN;
    let mut y1 = i16::MIN;
    for p in pts {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    (x0, y0, x1, y1)
}

fn bbox_contains(outer: (i16, i16, i16, i16), inner: (i16, i16, i16, i16)) -> bool {
    outer.0 < inner.0 && outer.1 < inner.1 && outer.2 > inner.2 && outer.3 > inner.3
}

fn point_in_poly(pt: (f64, f64), poly: &[(f64, f64)]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        let intersects = ((yi > pt.1) != (yj > pt.1))
            && (pt.0 < (xj - xi) * (pt.1 - yi) / (yj - yi) + xi);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn seg_intersect_proper(a: (f64, f64), b: (f64, f64), c: (f64, f64), d: (f64, f64)) -> bool {
    let cross = |o: (f64, f64), p: (f64, f64), q: (f64, f64)| -> f64 {
        (p.0 - o.0) * (q.1 - o.1) - (p.1 - o.1) * (q.0 - o.0)
    };
    let d1 = cross(a, b, c);
    let d2 = cross(a, b, d);
    let d3 = cross(c, d, a);
    let d4 = cross(c, d, b);
    ((d1 > 1e-6 && d2 < -1e-6) || (d1 < -1e-6 && d2 > 1e-6))
        && ((d3 > 1e-6 && d4 < -1e-6) || (d3 < -1e-6 && d4 > 1e-6))
}

fn flatten_tt_contour(pts: &[Point], steps: usize) -> Vec<(f64, f64)> {
    let n = pts.len();
    if n == 0 {
        return Vec::new();
    }
    // Expand implicit on-curve midpoints between consecutive off-curve points
    let mut expanded: Vec<(f64, f64, bool)> = Vec::with_capacity(n * 2);
    for i in 0..n {
        let p = pts[i];
        let next = pts[(i + 1) % n];
        expanded.push((p.x as f64, p.y as f64, p.on_curve));
        if !p.on_curve && !next.on_curve {
            expanded.push(((p.x as f64 + next.x as f64) * 0.5, (p.y as f64 + next.y as f64) * 0.5, true));
        }
    }
    // Rotate to start on an on-curve point
    let start_idx = expanded.iter().position(|p| p.2).unwrap_or(0);
    let m = expanded.len();
    let mut out = Vec::new();
    let p0 = expanded[start_idx];
    out.push((p0.0, p0.1));
    let mut i = 1;
    while i <= m {
        let cur = expanded[(start_idx + i) % m];
        if cur.2 {
            out.push((cur.0, cur.1));
            i += 1;
        } else {
            let prev = out.last().copied().unwrap_or((p0.0, p0.1));
            let end = expanded[(start_idx + i + 1) % m];
            for s in 1..=steps {
                let t = s as f64 / steps as f64;
                let mt = 1.0 - t;
                out.push((
                    mt * mt * prev.0 + 2.0 * mt * t * cur.0 + t * t * end.0,
                    mt * mt * prev.1 + 2.0 * mt * t * cur.1 + t * t * end.1,
                ));
            }
            i += 2;
        }
    }
    out
}

fn has_overlapping_contours(g: &GlyphData) -> bool {
    if g.contours.len() < 2 {
        return false;
    }
    let bbs: Vec<_> = g.contours.iter().map(|c| contour_bbox(c)).collect();
    let polys: Vec<_> = g.contours.iter().map(|c| flatten_tt_contour(c, 4)).collect();
    for i in 0..g.contours.len() {
        for j in (i + 1)..g.contours.len() {
            let (ax0, ay0, ax1, ay1) = bbs[i];
            let (bx0, by0, bx1, by1) = bbs[j];
            if ax1 <= bx0 || bx1 <= ax0 || ay1 <= by0 || by1 <= ay0 {
                continue;
            }
            let pa = &polys[i];
            let pb = &polys[j];
            if pa.len() < 2 || pb.len() < 2 {
                continue;
            }
            for u in 0..pa.len() - 1 {
                for v in 0..pb.len() - 1 {
                    if seg_intersect_proper(pa[u], pa[u + 1], pb[v], pb[v + 1]) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn longest_on_curve_run(pts: &[Point]) -> usize {
    if pts.is_empty() {
        return 0;
    }
    let mut best = 0;
    let mut cur = 0;
    // Check twice around to handle wrap-around
    let n = pts.len();
    for i in 0..(n * 2) {
        if pts[i % n].on_curve {
            cur += 1;
            best = best.max(cur);
        } else {
            cur = 0;
        }
    }
    best.min(n)
}

fn check_quadratic_extrema(pts: &[Point]) -> usize {
    // Count quadratic segments whose control point falls significantly outside its endpoints' bbox (> 2 units)
    let n = pts.len();
    if n < 3 {
        return 0;
    }
    let mut expanded: Vec<(f64, f64, bool)> = Vec::with_capacity(n * 2);
    for i in 0..n {
        let p = pts[i];
        let next = pts[(i + 1) % n];
        expanded.push((p.x as f64, p.y as f64, p.on_curve));
        if !p.on_curve && !next.on_curve {
            expanded.push(((p.x as f64 + next.x as f64) * 0.5, (p.y as f64 + next.y as f64) * 0.5, true));
        }
    }
    let start_idx = match expanded.iter().position(|p| p.2) {
        Some(idx) => idx,
        None => return 0,
    };
    let m = expanded.len();
    let mut misses = 0;
    let mut i = 0;
    while i < m {
        let p0 = expanded[(start_idx + i) % m];
        let p1 = expanded[(start_idx + i + 1) % m];
        if p1.2 {
            i += 1;
            continue;
        }
        let p2 = expanded[(start_idx + i + 2) % m];
        let min_x = p0.0.min(p2.0);
        let max_x = p0.0.max(p2.0);
        let min_y = p0.1.min(p2.1);
        let max_y = p0.1.max(p2.1);
        // True extremum is between min/max of endpoints if control point sticks beyond by > 2 units
        if p1.0 < min_x - 2.0 || p1.0 > max_x + 2.0 || p1.1 < min_y - 2.0 || p1.1 > max_y + 2.0 {
            misses += 1;
        }
        i += 2;
    }
    misses
}

fn check_outlines(font: &Font, r: &mut AuditReport) {
    let mut composite = 0usize;
    let mut empty = 0usize;
    let mut total_pts = 0usize;
    let mut max_pts = (String::new(), 0usize);
    let mut point_heavy: Vec<(String, usize)> = Vec::new();
    let mut polygonized: Vec<(String, usize)> = Vec::new();
    let mut overlapping: Vec<String> = Vec::new();
    let mut zero_area: Vec<String> = Vec::new();
    let mut dup_pts: Vec<String> = Vec::new();
    let mut winding_issues: Vec<String> = Vec::new();
    let mut lsb_mismatch: Vec<String> = Vec::new();
    let mut non_pos_adv: Vec<String> = Vec::new();
    let mut extrema_misses = 0usize;
    let mut extrema_glyphs = 0usize;

    for (gid, g) in font.glyphs.iter().enumerate() {
        let gname = glyph_name(font, gid as u16);
        if let Some(&(adv, lsb)) = font.hmtx.get(gid) {
            let is_mark = gname.ends_with(".mark")
                || gname.ends_with(".cap")
                || gname.ends_with(".lc")
                || matches!(gname.as_str(), "uni0300" | "uni0301" | "uni0302" | "uni0303" | "uni0304" | "uni0306" | "uni0307" | "uni0308" | "uni0309" | "uni030A" | "uni030B" | "uni030C" | "uni031B" | "uni0323" | "uni0326" | "uni0327" | "uni0328");
            if adv == 0 && !is_mark {
                non_pos_adv.push(gname.clone());
            }
            if g.number_of_contours != 0 && lsb != g.x_min {
                lsb_mismatch.push(format!("{gname}({lsb}!={})", g.x_min));
            }
        }

        if g.is_composite {
            composite += 1;
            continue;
        }
        if g.number_of_contours == 0 {
            empty += 1;
            continue;
        }

        let g_pts: usize = g.contours.iter().map(|c| c.len()).sum();
        total_pts += g_pts;
        if g_pts > max_pts.1 {
            max_pts = (gname.clone(), g_pts);
        }
        if g_pts >= 90 {
            point_heavy.push((gname.clone(), g_pts));
        }

        let mut max_on_run = 0usize;
        let mut g_extrema = 0usize;
        for c in &g.contours {
            let area = contour_signed_area(c);
            if area.abs() < 1.0 {
                zero_area.push(gname.clone());
            }
            // Check duplicate consecutive points
            if c.len() >= 2 {
                let has_dup = (0..c.len()).any(|i| {
                    let a = c[i];
                    let b = c[(i + 1) % c.len()];
                    a.x == b.x && a.y == b.y
                });
                if has_dup {
                    dup_pts.push(gname.clone());
                }
            }
            let has_off = c.iter().any(|p| !p.on_curve);
            if !has_off {
                max_on_run = max_on_run.max(c.len());
            } else {
                max_on_run = max_on_run.max(longest_on_curve_run(c));
                g_extrema += check_quadratic_extrema(c);
            }
        }

        if max_on_run >= 16 {
            polygonized.push((gname.clone(), max_on_run));
        }
        if g_extrema > 0 {
            extrema_misses += g_extrema;
            extrema_glyphs += 1;
        }

        if has_overlapping_contours(g) {
            overlapping.push(gname.clone());
        }

        // Winding check for non-overlapping single or genuinely nested-pair contours
        if g.contours.len() == 1 {
            if contour_signed_area(&g.contours[0]) > 0.0 {
                winding_issues.push(format!("{gname}(outer-CCW)"));
            }
        } else if g.contours.len() == 2 && !has_overlapping_contours(g) {
            let b0 = contour_bbox(&g.contours[0]);
            let b1 = contour_bbox(&g.contours[1]);
            let a0 = contour_signed_area(&g.contours[0]);
            let a1 = contour_signed_area(&g.contours[1]);
            let p0 = flatten_tt_contour(&g.contours[0], 6);
            let p1 = flatten_tt_contour(&g.contours[1], 6);
            if bbox_contains(b0, b1) && point_in_poly(p1[0], &p0) && (a0 > 0.0 || a1 < 0.0) {
                winding_issues.push(format!("{gname}(nested-bad)"));
            } else if bbox_contains(b1, b0) && point_in_poly(p0[0], &p1) && (a1 > 0.0 || a0 < 0.0) {
                winding_issues.push(format!("{gname}(nested-bad)"));
            }
        }
    }

    r.stats.composite_glyphs = composite;
    r.stats.empty_glyphs = empty;
    r.stats.total_points = total_pts;
    r.stats.max_points_glyph = max_pts.clone();
    r.stats.overlapping_glyphs = overlapping.len();
    r.stats.polygonized_glyphs = polygonized.len();

    if non_pos_adv.is_empty() {
        r.push(Severity::Pass, "Outlines", "All glyphs have positive advance width");
    } else {
        r.push(Severity::Fail, "Outlines", format!("Non-positive advance width on: {}", non_pos_adv.join(", ")));
    }

    if lsb_mismatch.is_empty() {
        r.push(Severity::Pass, "Metrics", "hmtx.lsb matches glyf.xMin for every non-empty glyph");
    } else {
        r.push(Severity::Fail, "Metrics", format!("hmtx.lsb != glyf.xMin on {} glyphs (e.g. {})", lsb_mismatch.len(), lsb_mismatch.iter().take(6).cloned().collect::<Vec<_>>().join(", ")));
    }

    // Composite reuse
    if composite == 0 {
        r.push(
            Severity::Warn,
            "Outlines",
            "0 composite glyphs — all accented letters (À–ÿ) duplicate base outlines instead of reusing components (larger file, harder maintenance)",
        );
    } else {
        r.push(Severity::Pass, "Outlines", format!("{composite} composite glyphs"));
    }

    // Polygonized curves
    polygonized.sort_by(|a, b| b.1.cmp(&a.1));
    if !polygonized.is_empty() {
        let sample = polygonized
            .iter()
            .take(8)
            .map(|(n, c)| format!("{n}({c})"))
            .collect::<Vec<_>>()
            .join(", ");
        r.push(
            Severity::Fail,
            "Outlines",
            format!("{} glyphs contain flattened/polygonized curves (≥16 straight on-curve pts in a row): {sample}", polygonized.len()),
        );
    }

    point_heavy.sort_by(|a, b| b.1.cmp(&a.1));
    if !point_heavy.is_empty() {
        let sample = point_heavy
            .iter()
            .take(8)
            .map(|(n, c)| format!("{n}({c})"))
            .collect::<Vec<_>>()
            .join(", ");
        r.push(
            Severity::Warn,
            "Outlines",
            format!("{} heavy glyphs (≥90 pts; total={} pts across {} glyphs, max={}:{}): {sample}", point_heavy.len(), total_pts, font.glyphs.len(), max_pts.0, max_pts.1),
        );
    }

    // Overlapping contours
    if !overlapping.is_empty() {
        let sample = overlapping.iter().take(16).cloned().collect::<Vec<_>>().join(", ");
        let more = if overlapping.len() > 16 { format!(", … (+{} more)", overlapping.len() - 16) } else { String::new() };
        r.push(
            Severity::Warn,
            "Outlines",
            format!(
                "{}/{} glyphs ({:.0}%) have intersecting/overlapping un-merged contours (head.flags overlap bit 14={}): {sample}{more}",
                overlapping.len(),
                font.glyphs.len() - empty,
                overlapping.len() as f64 * 100.0 / (font.glyphs.len() - empty).max(1) as f64,
                (font.head.flags & (1 << 14)) != 0,
            ),
        );
    } else {
        r.push(Severity::Pass, "Outlines", "No overlapping contours detected");
    }

    if extrema_misses > 0 {
        r.push(
            Severity::Warn,
            "Outlines",
            format!("{extrema_misses} quadratic curve segments across {extrema_glyphs} glyphs are missing on-curve extrema points (affects hinting & rasterization)"),
        );
    } else {
        r.push(Severity::Pass, "Outlines", "All quadratic curves have on-curve extrema");
    }

    if !zero_area.is_empty() {
        zero_area.sort();
        zero_area.dedup();
        r.push(Severity::Fail, "Outlines", format!("Zero-area degenerate contours in: {}", zero_area.join(", ")));
    }
    if !dup_pts.is_empty() {
        dup_pts.sort();
        dup_pts.dedup();
        r.push(
            Severity::Warn,
            "Outlines",
            format!("{} glyphs have consecutive duplicate points (e.g. {})", dup_pts.len(), dup_pts.iter().take(10).cloned().collect::<Vec<_>>().join(", ")),
        );
    }
    if winding_issues.is_empty() {
        r.push(Severity::Pass, "Outlines", "Winding direction valid on single & nested-pair glyphs");
    } else {
        r.push(Severity::Fail, "Outlines", format!("Winding errors: {}", winding_issues.iter().take(12).cloned().collect::<Vec<_>>().join(", ")));
    }

    // Optical overshoot sanity check
    let bb = |ch: char| glyph_bbox_for_cp(font, ch as u32);
    let mut ov_report = Vec::new();
    for (label, ch) in [("H", 'H'), ("O", 'O'), ("S", 'S'), ("A", 'A'), ("V", 'V'), ("x", 'x'), ("o", 'o'), ("s", 's'), ("0", '0'), ("8", '8')] {
        if let Some((_, y0, _, y1)) = bb(ch) {
            ov_report.push(format!("{label}:[{y0}..{y1}]"));
        }
    }
    r.push(Severity::Info, "Optics", format!("Key vertical extremes: {}", ov_report.join(" ")));
}

fn check_duplicates(font: &Font, r: &mut AuditReport) {
    // Group non-empty mapped codepoints by normalized contour point signature
    let mut by_sig: BTreeMap<Vec<Vec<(i16, i16, bool)>>, Vec<u32>> = BTreeMap::new();
    for (&cp, &gid) in &font.cmap {
        if let Some(g) = font.glyphs.get(gid as usize) {
            if g.contours.is_empty() {
                continue;
            }
            let sig: Vec<Vec<(i16, i16, bool)>> = g
                .contours
                .iter()
                .map(|c| {
                    c.iter()
                        .map(|p| (p.x - g.x_min, p.y - g.y_min, p.on_curve))
                        .collect()
                })
                .collect();
            by_sig.entry(sig).or_default().push(cp);
        }
    }

    let mut groups: Vec<Vec<u32>> = by_sig.into_values().filter(|v| v.len() > 1).collect();
    groups.sort_by(|a, b| a[0].cmp(&b[0]));
    r.stats.duplicate_shape_groups = groups.len();
    if !groups.is_empty() {
        let mut arrow_dups = 0usize;
        let mut other_dups = 0usize;
        let mut samples = Vec::new();
        for grp in &groups {
            if grp.iter().all(|&c| (0x2190..=0x21FF).contains(&c)) {
                arrow_dups += grp.len() - 1;
            } else {
                other_dups += grp.len() - 1;
            }
            if samples.len() < 12 {
                let txt = grp
                    .iter()
                    .map(|&c| format!("U+{c:04X}({})", char::from_u32(c).unwrap_or('?')))
                    .collect::<Vec<_>>()
                    .join("=");
                samples.push(txt);
            }
        }
        r.push(
            Severity::Warn,
            "Glyphs",
            format!(
                "{} duplicate-shape groups ({arrow_dups} redundant arrow codepoints, {other_dups} other): {}",
                groups.len(),
                samples.join(" | ")
            ),
        );
    }
}

fn glyph_bbox_for_cp(font: &Font, cp: u32) -> Option<(i16, i16, i16, i16)> {
    let &gid = font.cmap.get(&cp)?;
    let g = font.glyphs.get(gid as usize)?;
    if g.number_of_contours == 0 {
        return None;
    }
    Some((g.x_min, g.y_min, g.x_max, g.y_max))
}

fn check_spacing_and_kerning(font: &Font, r: &mut AuditReport) {
    // 1. kern vs GPOS
    if !font.tables.contains_key(b"GPOS") && !font.kern_pairs.is_empty() {
        r.push(
            Severity::Fail,
            "Kerning",
            format!(
                "Only legacy format-0 'kern' table present ({} pairs) — NO 'GPOS' table! Many modern shapers (HarfBuzz, browsers with font-kerning, InDesign) prioritize or require GPOS pair positioning.",
                font.kern_pairs.len()
            ),
        );
    }

    // Build lookup by codepoint pair
    let gid_to_cp: BTreeMap<u16, u32> = font.cmap.iter().map(|(&cp, &gid)| (gid, cp)).collect();
    let mut kern_cp: BTreeSet<(u32, u32)> = BTreeSet::new();
    for &(l, rt, _) in &font.kern_pairs {
        if let (Some(&cl), Some(&cr)) = (gid_to_cp.get(&l), gid_to_cp.get(&rt)) {
            kern_cp.insert((cl, cr));
        }
    }

    // Check accented pair kerning!
    let accented_probes: &[(&str, char, char)] = &[
        ("ÀV", 'À', 'V'),
        ("ÁW", 'Á', 'W'),
        ("Tà", 'T', 'à'),
        ("Té", 'T', 'é'),
        ("Vö", 'V', 'ö'),
        ("Ýo", 'Ý', 'o'),
        ("L’", 'L', '’'),
        ("’A", '’', 'A'),
        ("“A", '“', 'A'),
        ("V”", 'V', '”'),
        ("T—", 'T', '—'),
        ("—T", '—', 'T'),
        ("F.", 'F', '.'),
        ("P.", 'P', '.'),
        ("AV", 'A', 'V'),
        ("To", 'T', 'o'),
        ("f)", 'f', ')'),
        ("(T", '(', 'T'),
        ("“T", '“', 'T'),
        ("AV-lowercase", 'a', 'v'),
        ("e.", 'e', '.'),
        ("AT", 'A', 'T'),
        ("TA", 'T', 'A'),
        ("LT", 'L', 'T'),
        ("VA", 'V', 'A'),
        ("AY", 'A', 'Y'),
        ("YA", 'Y', 'A'),
        ("Wa", 'W', 'a'),
        ("Yo", 'Y', 'o'),
        ("P,", 'P', ','),
    ];
    let missing_kern: Vec<&str> = accented_probes
        .iter()
        .filter(|(_, a, b)| !kern_cp.contains(&(*a as u32, *b as u32)))
        .map(|(label, _, _)| *label)
        .collect();
    if !missing_kern.is_empty() {
        r.push(
            Severity::Warn,
            "Kerning",
            format!(
                "Missing kerning on {}/{} high-value / accented / typographic-quote pairs (flat pair list instead of class-based kerning): {}",
                missing_kern.len(),
                accented_probes.len(),
                missing_kern.join(", ")
            ),
        );
    }

    // 2. Digit width spread (tabular vs proportional)
    let mut dwidths = Vec::new();
    for ch in '0'..='9' {
        if let Some(&gid) = font.cmap.get(&(ch as u32)) {
            if let Some(&(adv, _)) = font.hmtx.get(gid as usize) {
                dwidths.push((ch, adv));
            }
        }
    }
    r.stats.digit_widths = dwidths.clone();
    if !dwidths.is_empty() {
        let min_w = dwidths.iter().map(|d| d.1).min().unwrap();
        let max_w = dwidths.iter().map(|d| d.1).max().unwrap();
        if min_w == max_w {
            r.push(Severity::Pass, "Digits", format!("Tabular numerals (all digits width = {min_w})"));
        } else {
            r.push(
                Severity::Info,
                "Digits",
                format!(
                    "Proportional digits only (range {min_w}..{max_w}, spread {} u) — no 'tnum' tabular figures for HUD/tables/counters",
                    max_w - min_w
                ),
            );
        }
    }

    // 3. Sidebearing symmetry on symmetric glyphs (upright styles only)
    let is_italic_font = font.post.as_ref().map_or(false, |p| p.italic_angle.abs() > 0.01);
    if is_italic_font {
        r.push(Severity::Pass, "Spacing", "Oblique/italic style — upright sidebearing symmetry check skipped");
        return;
    }
    let mut asym = Vec::new();
    for ch in ['H', 'I', 'M', 'N', 'O', 'T', 'V', 'W', 'X', 'A', 'o', 'v', 'w', 'x', '0', '8'] {
        if let Some(&gid) = font.cmap.get(&(ch as u32)) {
            if let (Some(&(adv, lsb)), Some(g)) = (font.hmtx.get(gid as usize), font.glyphs.get(gid as usize)) {
                let rsb = adv as i32 - g.x_max as i32;
                let diff = (lsb as i32 - rsb).abs();
                if diff > 2 {
                    asym.push(format!("{ch}(L{lsb}/R{rsb})"));
                }
            }
        }
    }
    if asym.is_empty() {
        r.push(Severity::Pass, "Spacing", "Symmetric sidebearings on core symmetrical glyphs");
    } else {
        r.push(Severity::Warn, "Spacing", format!("Asymmetric sidebearings: {}", asym.join(", ")));
    }
}

fn check_hinting(font: &Font, r: &mut AuditReport) {
    let instr_bytes: usize = font.glyphs.iter().map(|g| g.instruction_len).sum();
    let has_tables = font.tables.contains_key(b"fpgm")
        || font.tables.contains_key(b"prep")
        || font.tables.contains_key(b"cvt ");
    if !has_tables && instr_bytes == 0 {
        r.push(
            Severity::Warn,
            "Hinting",
            "Unhinted (no fpgm/prep/cvt tables and 0 bytes of glyph instructions) — stems may shimmer or blur unevenly at 10–14 px on low-DPI screens",
        );
    } else {
        r.push(Severity::Pass, "Hinting", format!("Hinting present (table={has_tables}, glyph instr={instr_bytes} bytes)"));
    }
    if let Some(gasp) = &font.gasp_ranges {
        r.push(Severity::Pass, "Hinting", format!("gasp ranges: {:?}", gasp));
    }
}
