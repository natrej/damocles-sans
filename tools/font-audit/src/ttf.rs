//! Zero-dependency SFNT / TrueType binary parser (big-endian safe).
#![allow(dead_code)]

use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Font<'a> {
    pub data: &'a [u8],
    pub sfnt_version: u32,
    pub tables: BTreeMap<[u8; 4], TableRecord>,
    pub head: HeadTable,
    pub hhea: HheaTable,
    pub maxp: MaxpTable,
    pub os2: Option<Os2Table>,
    pub post: Option<PostTable>,
    pub names: Vec<NameRecord>,
    pub cmap: BTreeMap<u32, u16>,
    pub cmap_subtables: Vec<CmapSubtableInfo>,
    pub hmtx: Vec<(u16, i16)>,
    pub glyph_names: Vec<String>,
    pub glyphs: Vec<GlyphData>,
    pub kern_pairs: Vec<(u16, u16, i16)>,
    pub kern_subtables: Vec<KernSubtableInfo>,
    pub gasp_ranges: Option<Vec<(u16, u16)>>,
    pub bad_checksums: Vec<String>,
    pub head_checksum_adj_ok: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct TableRecord {
    pub tag: [u8; 4],
    pub checksum: u32,
    pub offset: u32,
    pub length: u32,
}

#[derive(Debug, Clone)]
pub struct HeadTable {
    pub major_version: u16,
    pub minor_version: u16,
    pub font_revision: f64,
    pub check_sum_adjustment: u32,
    pub magic_number: u32,
    pub flags: u16,
    pub units_per_em: u16,
    pub x_min: i16,
    pub y_min: i16,
    pub x_max: i16,
    pub y_max: i16,
    pub mac_style: u16,
    pub lowest_rec_ppem: u16,
    pub index_to_loc_format: i16,
}

#[derive(Debug, Clone)]
pub struct HheaTable {
    pub ascender: i16,
    pub descender: i16,
    pub line_gap: i16,
    pub advance_width_max: u16,
    pub min_lsb: i16,
    pub min_rsb: i16,
    pub x_max_extent: i16,
    pub number_of_h_metrics: u16,
}

#[derive(Debug, Clone)]
pub struct MaxpTable {
    pub version: u32,
    pub num_glyphs: u16,
}

#[derive(Debug, Clone)]
pub struct Os2Table {
    pub version: u16,
    pub x_avg_char_width: i16,
    pub us_weight_class: u16,
    pub us_width_class: u16,
    pub fs_type: u16,
    pub s_family_class: i16,
    pub panose: [u8; 10],
    pub ul_unicode_range: [u32; 4],
    pub ach_vend_id: [u8; 4],
    pub fs_selection: u16,
    pub us_first_char_index: u16,
    pub us_last_char_index: u16,
    pub s_typo_ascender: i16,
    pub s_typo_descender: i16,
    pub s_typo_line_gap: i16,
    pub us_win_ascent: u16,
    pub us_win_descent: u16,
    pub ul_code_page_range: Option<[u32; 2]>,
    pub sx_height: Option<i16>,
    pub s_cap_height: Option<i16>,
}

#[derive(Debug, Clone)]
pub struct PostTable {
    pub version: u32,
    pub italic_angle: f64,
    pub underline_position: i16,
    pub underline_thickness: i16,
    pub is_fixed_pitch: u32,
}

#[derive(Debug, Clone)]
pub struct NameRecord {
    pub platform_id: u16,
    pub encoding_id: u16,
    pub language_id: u16,
    pub name_id: u16,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct CmapSubtableInfo {
    pub platform_id: u16,
    pub encoding_id: u16,
    pub format: u16,
}

#[derive(Debug, Clone)]
pub struct KernSubtableInfo {
    pub version: u16,
    pub format: u8,
    pub coverage: u16,
    pub pair_count: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: i16,
    pub y: i16,
    pub on_curve: bool,
}

#[derive(Debug, Clone)]
pub struct GlyphData {
    pub number_of_contours: i16,
    pub x_min: i16,
    pub y_min: i16,
    pub x_max: i16,
    pub y_max: i16,
    pub contours: Vec<Vec<Point>>,
    pub instruction_len: usize,
    pub is_composite: bool,
    pub component_count: usize,
}

#[inline]
fn r_u16(b: &[u8], off: usize) -> Result<u16, String> {
    let s = b.get(off..off + 2).ok_or_else(|| format!("OOB u16 at {off}"))?;
    Ok(u16::from_be_bytes([s[0], s[1]]))
}

#[inline]
fn r_i16(b: &[u8], off: usize) -> Result<i16, String> {
    Ok(r_u16(b, off)? as i16)
}

#[inline]
fn r_u32(b: &[u8], off: usize) -> Result<u32, String> {
    let s = b.get(off..off + 4).ok_or_else(|| format!("OOB u32 at {off}"))?;
    Ok(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

#[inline]
fn r_i32(b: &[u8], off: usize) -> Result<i32, String> {
    Ok(r_u32(b, off)? as i32)
}

fn calc_table_checksum(slice: &[u8]) -> u32 {
    let mut sum: u32 = 0;
    let mut chunks = slice.chunks_exact(4);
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

pub fn tag_str(tag: &[u8; 4]) -> String {
    String::from_utf8_lossy(tag).into_owned()
}

pub fn parse_font(data: &[u8]) -> Result<Font<'_>, String> {
    if data.len() < 12 {
        return Err("File too small for SFNT header".into());
    }
    let sfnt_version = r_u32(data, 0)?;
    let num_tables = r_u16(data, 4)? as usize;

    let mut tables = BTreeMap::new();
    let mut bad_checksums = Vec::new();
    for i in 0..num_tables {
        let off = 12 + i * 16;
        let tag_slice = data.get(off..off + 4).ok_or("OOB table record")?;
        let tag = [tag_slice[0], tag_slice[1], tag_slice[2], tag_slice[3]];
        let checksum = r_u32(data, off + 4)?;
        let offset = r_u32(data, off + 8)?;
        let length = r_u32(data, off + 12)?;
        let tslice = data
            .get(offset as usize..(offset as usize).saturating_add(length as usize))
            .ok_or_else(|| format!("Table {} out of bounds", tag_str(&tag)))?;
        if &tag == b"head" {
            let mut copy = tslice.to_vec();
            if copy.len() >= 12 {
                copy[8..12].fill(0);
            }
            if calc_table_checksum(&copy) != checksum {
                bad_checksums.push(tag_str(&tag));
            }
        } else if calc_table_checksum(tslice) != checksum {
            bad_checksums.push(tag_str(&tag));
        }
        tables.insert(
            tag,
            TableRecord {
                tag,
                checksum,
                offset,
                length,
            },
        );
    }

    let get_table = |tag: &[u8; 4]| -> Option<&[u8]> {
        let rec = tables.get(tag)?;
        data.get(rec.offset as usize..rec.offset as usize + rec.length as usize)
    };

    let head_bytes = get_table(b"head").ok_or("Missing required table: head")?;
    let head = parse_head(head_bytes)?;

    let full_sum = calc_table_checksum(data);
    let head_checksum_adj_ok = full_sum == 0xB1B0_AFBA;

    let hhea_bytes = get_table(b"hhea").ok_or("Missing required table: hhea")?;
    let hhea = parse_hhea(hhea_bytes)?;

    let maxp_bytes = get_table(b"maxp").ok_or("Missing required table: maxp")?;
    let maxp = parse_maxp(maxp_bytes)?;

    let os2 = match get_table(b"OS/2") {
        Some(b) => Some(parse_os2(b)?),
        None => None,
    };

    let post_bytes = get_table(b"post");
    let (post, glyph_names) = match post_bytes {
        Some(b) => {
            let (p, names) = parse_post(b, maxp.num_glyphs as usize)?;
            (Some(p), names)
        }
        None => (None, Vec::new()),
    };

    let names = match get_table(b"name") {
        Some(b) => parse_name(b)?,
        None => Vec::new(),
    };

    let (cmap, cmap_subtables) = match get_table(b"cmap") {
        Some(b) => parse_cmap(b)?,
        None => (BTreeMap::new(), Vec::new()),
    };

    let hmtx = match get_table(b"hmtx") {
        Some(b) => parse_hmtx(b, hhea.number_of_h_metrics as usize, maxp.num_glyphs as usize)?,
        None => Vec::new(),
    };

    let glyphs = match (get_table(b"loca"), get_table(b"glyf")) {
        (Some(loca), Some(glyf)) => {
            parse_glyf(loca, glyf, maxp.num_glyphs as usize, head.index_to_loc_format)?
        }
        _ => Vec::new(),
    };

    let (kern_pairs, kern_subtables) = match get_table(b"kern") {
        Some(b) => parse_kern(b)?,
        None => (Vec::new(), Vec::new()),
    };

    let gasp_ranges = match get_table(b"gasp") {
        Some(b) => Some(parse_gasp(b)?),
        None => None,
    };

    Ok(Font {
        data,
        sfnt_version,
        tables,
        head,
        hhea,
        maxp,
        os2,
        post,
        names,
        cmap,
        cmap_subtables,
        hmtx,
        glyph_names,
        glyphs,
        kern_pairs,
        kern_subtables,
        gasp_ranges,
        bad_checksums,
        head_checksum_adj_ok,
    })
}

fn parse_head(b: &[u8]) -> Result<HeadTable, String> {
    if b.len() < 54 {
        return Err("head table too short".into());
    }
    Ok(HeadTable {
        major_version: r_u16(b, 0)?,
        minor_version: r_u16(b, 2)?,
        font_revision: r_i32(b, 4)? as f64 / 65536.0,
        check_sum_adjustment: r_u32(b, 8)?,
        magic_number: r_u32(b, 12)?,
        flags: r_u16(b, 16)?,
        units_per_em: r_u16(b, 18)?,
        x_min: r_i16(b, 36)?,
        y_min: r_i16(b, 38)?,
        x_max: r_i16(b, 40)?,
        y_max: r_i16(b, 42)?,
        mac_style: r_u16(b, 44)?,
        lowest_rec_ppem: r_u16(b, 46)?,
        index_to_loc_format: r_i16(b, 50)?,
    })
}

fn parse_hhea(b: &[u8]) -> Result<HheaTable, String> {
    if b.len() < 36 {
        return Err("hhea table too short".into());
    }
    Ok(HheaTable {
        ascender: r_i16(b, 4)?,
        descender: r_i16(b, 6)?,
        line_gap: r_i16(b, 8)?,
        advance_width_max: r_u16(b, 10)?,
        min_lsb: r_i16(b, 12)?,
        min_rsb: r_i16(b, 14)?,
        x_max_extent: r_i16(b, 16)?,
        number_of_h_metrics: r_u16(b, 34)?,
    })
}

fn parse_maxp(b: &[u8]) -> Result<MaxpTable, String> {
    if b.len() < 6 {
        return Err("maxp table too short".into());
    }
    Ok(MaxpTable {
        version: r_u32(b, 0)?,
        num_glyphs: r_u16(b, 4)?,
    })
}

fn parse_os2(b: &[u8]) -> Result<Os2Table, String> {
    if b.len() < 78 {
        return Err("OS/2 table too short".into());
    }
    let version = r_u16(b, 0)?;
    let mut panose = [0u8; 10];
    panose.copy_from_slice(&b[32..42]);
    let mut ach_vend_id = [0u8; 4];
    ach_vend_id.copy_from_slice(&b[58..62]);
    let ul_code_page_range = if version >= 1 && b.len() >= 86 {
        Some([r_u32(b, 78)?, r_u32(b, 82)?])
    } else {
        None
    };
    let (sx_height, s_cap_height) = if version >= 2 && b.len() >= 90 {
        (Some(r_i16(b, 86)?), Some(r_i16(b, 88)?))
    } else {
        (None, None)
    };
    Ok(Os2Table {
        version,
        x_avg_char_width: r_i16(b, 2)?,
        us_weight_class: r_u16(b, 4)?,
        us_width_class: r_u16(b, 6)?,
        fs_type: r_u16(b, 8)?,
        s_family_class: r_i16(b, 30)?,
        panose,
        ul_unicode_range: [r_u32(b, 42)?, r_u32(b, 46)?, r_u32(b, 50)?, r_u32(b, 54)?],
        ach_vend_id,
        fs_selection: r_u16(b, 62)?,
        us_first_char_index: r_u16(b, 64)?,
        us_last_char_index: r_u16(b, 66)?,
        s_typo_ascender: r_i16(b, 68)?,
        s_typo_descender: r_i16(b, 70)?,
        s_typo_line_gap: r_i16(b, 72)?,
        us_win_ascent: r_u16(b, 74)?,
        us_win_descent: r_u16(b, 76)?,
        ul_code_page_range,
        sx_height,
        s_cap_height,
    })
}

fn parse_post(b: &[u8], num_glyphs: usize) -> Result<(PostTable, Vec<String>), String> {
    if b.len() < 32 {
        return Err("post table too short".into());
    }
    let version = r_u32(b, 0)?;
    let italic_angle = r_i32(b, 4)? as f64 / 65536.0;
    let underline_position = r_i16(b, 8)?;
    let underline_thickness = r_i16(b, 10)?;
    let is_fixed_pitch = r_u32(b, 12)?;

    let mut names = Vec::new();
    if version == 0x0002_0000 && b.len() >= 34 {
        let count = (r_u16(b, 32)? as usize).min(num_glyphs);
        let mut indices = Vec::with_capacity(count);
        for i in 0..count {
            indices.push(r_u16(b, 34 + i * 2)?);
        }
        let mut extra = Vec::new();
        let mut pos = 34 + count * 2;
        while pos < b.len() {
            let len = b[pos] as usize;
            pos += 1;
            if pos + len > b.len() {
                break;
            }
            extra.push(String::from_utf8_lossy(&b[pos..pos + len]).into_owned());
            pos += len;
        }
        for idx in indices {
            if idx < 258 {
                names.push(mac_glyph_name(idx).to_string());
            } else {
                let ei = (idx - 258) as usize;
                names.push(extra.get(ei).cloned().unwrap_or_else(|| format!("gid{idx}")));
            }
        }
    }

    Ok((
        PostTable {
            version,
            italic_angle,
            underline_position,
            underline_thickness,
            is_fixed_pitch,
        },
        names,
    ))
}

fn mac_glyph_name(idx: u16) -> &'static str {
    const NAMES: &[&str] = &[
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
    NAMES.get(idx as usize).copied().unwrap_or(".unknown")
}

fn parse_name(b: &[u8]) -> Result<Vec<NameRecord>, String> {
    if b.len() < 6 {
        return Err("name table too short".into());
    }
    let count = r_u16(b, 2)? as usize;
    let string_offset = r_u16(b, 4)? as usize;
    let mut records = Vec::with_capacity(count);
    for i in 0..count {
        let off = 6 + i * 12;
        if off + 12 > b.len() {
            break;
        }
        let platform_id = r_u16(b, off)?;
        let encoding_id = r_u16(b, off + 2)?;
        let language_id = r_u16(b, off + 4)?;
        let name_id = r_u16(b, off + 6)?;
        let length = r_u16(b, off + 8)? as usize;
        let str_off = r_u16(b, off + 10)? as usize;
        let start = string_offset + str_off;
        let end = start + length;
        if end > b.len() {
            continue;
        }
        let raw = &b[start..end];
        let value = if platform_id == 3 || platform_id == 0 {
            let utf16: Vec<u16> = raw
                .chunks_exact(2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&utf16)
        } else {
            String::from_utf8_lossy(raw).into_owned()
        };
        records.push(NameRecord {
            platform_id,
            encoding_id,
            language_id,
            name_id,
            value,
        });
    }
    Ok(records)
}

fn parse_cmap(b: &[u8]) -> Result<(BTreeMap<u32, u16>, Vec<CmapSubtableInfo>), String> {
    if b.len() < 4 {
        return Err("cmap table too short".into());
    }
    let num_tables = r_u16(b, 2)? as usize;
    let mut subtables = Vec::new();
    let mut best_offset: Option<(usize, u16, u8)> = None;

    for i in 0..num_tables {
        let off = 4 + i * 8;
        if off + 8 > b.len() {
            break;
        }
        let platform_id = r_u16(b, off)?;
        let encoding_id = r_u16(b, off + 2)?;
        let sub_off = r_u32(b, off + 4)? as usize;
        if sub_off + 2 > b.len() {
            continue;
        }
        let format = r_u16(b, sub_off)?;
        subtables.push(CmapSubtableInfo {
            platform_id,
            encoding_id,
            format,
        });
        let prio = match (platform_id, encoding_id, format) {
            (3, 10, 12) => 4,
            (0, 4, 12) => 3,
            (3, 1, 4) => 2,
            (0, 3, 4) => 1,
            _ => 0,
        };
        if prio > 0 && best_offset.map_or(true, |(_, _, bp)| prio > bp) {
            best_offset = Some((sub_off, format, prio));
        }
    }

    let mut map = BTreeMap::new();
    if let Some((sub_off, format, _)) = best_offset {
        if format == 4 && sub_off + 14 <= b.len() {
            let seg_count = (r_u16(b, sub_off + 6)? / 2) as usize;
            let end_code_off = sub_off + 14;
            let start_code_off = end_code_off + seg_count * 2 + 2;
            let id_delta_off = start_code_off + seg_count * 2;
            let id_range_off = id_delta_off + seg_count * 2;
            for s in 0..seg_count {
                let end_code = r_u16(b, end_code_off + s * 2)?;
                let start_code = r_u16(b, start_code_off + s * 2)?;
                let id_delta = r_i16(b, id_delta_off + s * 2)? as i32;
                let ro_pos = id_range_off + s * 2;
                let ro = r_u16(b, ro_pos)? as usize;
                if start_code == 0xFFFF && end_code == 0xFFFF {
                    break;
                }
                for cp in start_code..=end_code {
                    let gid = if ro == 0 {
                        ((cp as i32 + id_delta) & 0xFFFF) as u16
                    } else {
                        let glyph_addr = ro_pos + ro + (cp - start_code) as usize * 2;
                        if glyph_addr + 2 > b.len() {
                            0
                        } else {
                            let raw = r_u16(b, glyph_addr)?;
                            if raw == 0 {
                                0
                            } else {
                                ((raw as i32 + id_delta) & 0xFFFF) as u16
                            }
                        }
                    };
                    if gid != 0 {
                        map.insert(cp as u32, gid);
                    }
                }
            }
        } else if format == 12 && sub_off + 16 <= b.len() {
            let num_groups = r_u32(b, sub_off + 12)? as usize;
            for g in 0..num_groups {
                let off = sub_off + 16 + g * 12;
                if off + 12 > b.len() {
                    break;
                }
                let start_cp = r_u32(b, off)?;
                let end_cp = r_u32(b, off + 4)?;
                let start_gid = r_u32(b, off + 8)?;
                for cp in start_cp..=end_cp {
                    let gid = start_gid.saturating_add(cp - start_cp);
                    if gid > 0 && gid <= u16::MAX as u32 {
                        map.insert(cp, gid as u16);
                    }
                }
            }
        }
    }

    Ok((map, subtables))
}

fn parse_hmtx(b: &[u8], num_h_metrics: usize, num_glyphs: usize) -> Result<Vec<(u16, i16)>, String> {
    let mut metrics = Vec::with_capacity(num_glyphs);
    let mut last_adv = 0u16;
    for i in 0..num_h_metrics.min(num_glyphs) {
        let off = i * 4;
        let adv = r_u16(b, off)?;
        let lsb = r_i16(b, off + 2)?;
        last_adv = adv;
        metrics.push((adv, lsb));
    }
    let extra_base = num_h_metrics * 4;
    for i in num_h_metrics..num_glyphs {
        let off = extra_base + (i - num_h_metrics) * 2;
        let lsb = if off + 2 <= b.len() { r_i16(b, off)? } else { 0 };
        metrics.push((last_adv, lsb));
    }
    Ok(metrics)
}

fn parse_glyf(
    loca: &[u8],
    glyf: &[u8],
    num_glyphs: usize,
    loca_format: i16,
) -> Result<Vec<GlyphData>, String> {
    let mut offsets = Vec::with_capacity(num_glyphs + 1);
    for i in 0..=num_glyphs {
        let off = if loca_format == 0 {
            (r_u16(loca, i * 2)? as usize) * 2
        } else {
            r_u32(loca, i * 4)? as usize
        };
        offsets.push(off);
    }

    let mut glyphs = Vec::with_capacity(num_glyphs);
    for gid in 0..num_glyphs {
        let start = offsets[gid];
        let end = offsets[gid + 1];
        if start >= end || end > glyf.len() {
            glyphs.push(GlyphData {
                number_of_contours: 0,
                x_min: 0,
                y_min: 0,
                x_max: 0,
                y_max: 0,
                contours: Vec::new(),
                instruction_len: 0,
                is_composite: false,
                component_count: 0,
            });
            continue;
        }
        let g = &glyf[start..end];
        if g.len() < 10 {
            return Err(format!("Glyph {gid} header truncated"));
        }
        let noc = r_i16(g, 0)?;
        let x_min = r_i16(g, 2)?;
        let y_min = r_i16(g, 4)?;
        let x_max = r_i16(g, 6)?;
        let y_max = r_i16(g, 8)?;

        if noc < 0 {
            let mut pos = 10;
            let mut components = 0usize;
            let mut instr_len = 0usize;
            loop {
                if pos + 4 > g.len() {
                    break;
                }
                let flags = r_u16(g, pos)?;
                pos += 4; // flags + glyphIndex
                components += 1;
                // ARG_1_AND_2_ARE_WORDS (0x0001)
                pos += if flags & 0x0001 != 0 { 4 } else { 2 };
                // WE_HAVE_A_SCALE (0x0008), AN_X_AND_Y_SCALE (0x0040), TWO_BY_TWO (0x0080)
                if flags & 0x0008 != 0 {
                    pos += 2;
                } else if flags & 0x0040 != 0 {
                    pos += 4;
                } else if flags & 0x0080 != 0 {
                    pos += 8;
                }
                if flags & 0x0020 == 0 {
                    // MORE_COMPONENTS unset
                    if flags & 0x0100 != 0 && pos + 2 <= g.len() {
                        instr_len = r_u16(g, pos)? as usize;
                    }
                    break;
                }
            }
            glyphs.push(GlyphData {
                number_of_contours: noc,
                x_min,
                y_min,
                x_max,
                y_max,
                contours: Vec::new(),
                instruction_len: instr_len,
                is_composite: true,
                component_count: components,
            });
            continue;
        }

        let n_contours = noc as usize;
        let mut pos = 10;
        let mut end_pts = Vec::with_capacity(n_contours);
        for _ in 0..n_contours {
            end_pts.push(r_u16(g, pos)? as usize);
            pos += 2;
        }
        let num_pts = end_pts.last().map_or(0, |&v| v + 1);
        let instr_len = r_u16(g, pos)? as usize;
        pos += 2 + instr_len;

        let mut flags = Vec::with_capacity(num_pts);
        while flags.len() < num_pts && pos < g.len() {
            let f = g[pos];
            pos += 1;
            flags.push(f);
            if f & 0x08 != 0 && pos < g.len() {
                let repeat = g[pos] as usize;
                pos += 1;
                for _ in 0..repeat {
                    if flags.len() < num_pts {
                        flags.push(f);
                    }
                }
            }
        }

        let mut xs = Vec::with_capacity(num_pts);
        let mut x: i16 = 0;
        for &f in &flags {
            let x_short = (f & 0x02) != 0;
            let x_same_or_pos = (f & 0x10) != 0;
            let dx = if x_short {
                let v = *g.get(pos).ok_or_else(|| format!("Glyph {gid} OOB x"))? as i16;
                pos += 1;
                if x_same_or_pos { v } else { -v }
            } else if x_same_or_pos {
                0
            } else {
                let v = r_i16(g, pos)?;
                pos += 2;
                v
            };
            x = x.wrapping_add(dx);
            xs.push(x);
        }

        let mut ys = Vec::with_capacity(num_pts);
        let mut y: i16 = 0;
        for &f in &flags {
            let y_short = (f & 0x04) != 0;
            let y_same_or_pos = (f & 0x20) != 0;
            let dy = if y_short {
                let v = *g.get(pos).ok_or_else(|| format!("Glyph {gid} OOB y"))? as i16;
                pos += 1;
                if y_same_or_pos { v } else { -v }
            } else if y_same_or_pos {
                0
            } else {
                let v = r_i16(g, pos)?;
                pos += 2;
                v
            };
            y = y.wrapping_add(dy);
            ys.push(y);
        }

        let mut contours = Vec::with_capacity(n_contours);
        let mut start_pt = 0;
        for ep in end_pts {
            let mut c = Vec::new();
            for p in start_pt..=ep.min(num_pts.saturating_sub(1)) {
                c.push(Point {
                    x: xs[p],
                    y: ys[p],
                    on_curve: (flags[p] & 0x01) != 0,
                });
            }
            contours.push(c);
            start_pt = ep + 1;
        }

        glyphs.push(GlyphData {
            number_of_contours: noc,
            x_min,
            y_min,
            x_max,
            y_max,
            contours,
            instruction_len: instr_len,
            is_composite: false,
            component_count: 0,
        });
    }

    Ok(glyphs)
}

fn parse_kern(b: &[u8]) -> Result<(Vec<(u16, u16, i16)>, Vec<KernSubtableInfo>), String> {
    if b.len() < 4 {
        return Err("kern table too short".into());
    }
    let version = r_u16(b, 0)?;
    let n_tables = r_u16(b, 2)? as usize;
    let mut pos = 4;
    let mut pairs = Vec::new();
    let mut infos = Vec::new();

    if version == 0 {
        for _ in 0..n_tables {
            if pos + 6 > b.len() {
                break;
            }
            let st_ver = r_u16(b, pos)?;
            let st_len = r_u16(b, pos + 2)? as usize;
            let cov = r_u16(b, pos + 4)?;
            let format = (cov >> 8) as u8;
            let mut pcount = 0;
            if format == 0 && pos + 14 <= b.len() {
                let n_pairs = r_u16(b, pos + 6)? as usize;
                let mut ppos = pos + 14;
                for _ in 0..n_pairs {
                    if ppos + 6 > b.len() {
                        break;
                    }
                    let left = r_u16(b, ppos)?;
                    let right = r_u16(b, ppos + 2)?;
                    let val = r_i16(b, ppos + 4)?;
                    pairs.push((left, right, val));
                    pcount += 1;
                    ppos += 6;
                }
            }
            infos.push(KernSubtableInfo {
                version: st_ver,
                format,
                coverage: cov,
                pair_count: pcount,
            });
            pos += st_len.max(6);
        }
    }
    Ok((pairs, infos))
}

fn parse_gasp(b: &[u8]) -> Result<Vec<(u16, u16)>, String> {
    if b.len() < 4 {
        return Err("gasp table too short".into());
    }
    let num = r_u16(b, 2)? as usize;
    let mut out = Vec::with_capacity(num);
    for i in 0..num {
        let off = 4 + i * 4;
        if off + 4 > b.len() {
            break;
        }
        out.push((r_u16(b, off)?, r_u16(b, off + 2)?));
    }
    Ok(out)
}
