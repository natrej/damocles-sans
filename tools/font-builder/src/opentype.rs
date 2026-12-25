//! Zero-dependency OpenType Layout binary builders: GDEF, GSUB, GPOS (kern, mark, mkmk), gasp.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Buf(Vec<u8>);

impl Buf {
    fn new() -> Self {
        Self(Vec::new())
    }
    #[inline]
    fn u16(&mut self, v: u16) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }
    #[inline]
    fn i16(&mut self, v: i16) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }
    #[inline]
    fn u32(&mut self, v: u32) {
        self.0.extend_from_slice(&v.to_be_bytes());
    }
    #[inline]
    fn tag(&mut self, t: &[u8; 4]) {
        self.0.extend_from_slice(t);
    }
    #[inline]
    fn bytes(&mut self, s: &[u8]) {
        self.0.extend_from_slice(s);
    }
}

/// Build `gasp` v1 table.
/// When hinted, enable GRIDFIT + DOGRAY + SYMMETRIC_GRIDFIT + SYMMETRIC_SMOOTHING (0x000F).
/// When unhinted, enable DOGRAY + SYMMETRIC_SMOOTHING (0x000A).
pub fn build_gasp(hinted: bool) -> Vec<u8> {
    let mut b = Buf::new();
    b.u16(1); // version 1
    b.u16(1); // numRanges
    b.u16(0xFFFF); // rangeMaxPPEM
    b.u16(if hinted { 0x000F } else { 0x000A });
    b.0
}

fn build_class_def(entries: &BTreeMap<u16, u16>) -> Vec<u8> {
    let mut ranges: Vec<(u16, u16, u16)> = Vec::new();
    for (&gid, &cls) in entries {
        if cls == 0 {
            continue;
        }
        if let Some(last) = ranges.last_mut() {
            if gid == last.1 + 1 && cls == last.2 {
                last.1 = gid;
                continue;
            }
        }
        ranges.push((gid, gid, cls));
    }
    let mut b = Buf::new();
    b.u16(2);
    b.u16(ranges.len() as u16);
    for (s, e, c) in ranges {
        b.u16(s);
        b.u16(e);
        b.u16(c);
    }
    b.0
}

fn build_coverage(gids: &[u16]) -> Vec<u8> {
    let mut b = Buf::new();
    b.u16(1);
    b.u16(gids.len() as u16);
    for &g in gids {
        b.u16(g);
    }
    b.0
}

/// Build `GDEF` v1.0 with GlyphClassDef (1 = base, 2 = ligature, 3 = combining mark).
pub fn build_gdef(base_gids: &[u16], lig_gids: &[u16], mark_gids: &[u16]) -> Vec<u8> {
    let mut classes = BTreeMap::new();
    for &g in base_gids {
        classes.insert(g, 1);
    }
    for &g in lig_gids {
        classes.insert(g, 2);
    }
    for &g in mark_gids {
        classes.insert(g, 3);
    }
    let class_def = build_class_def(&classes);
    let mut b = Buf::new();
    b.u32(0x0001_0000);
    b.u16(12);
    b.u16(0);
    b.u16(0);
    b.u16(0);
    b.bytes(&class_def);
    b.0
}

fn build_script_list(scripts: &[&[u8; 4]], feature_indices: &[u16]) -> Vec<u8> {
    let mut lang_sys = Buf::new();
    lang_sys.u16(0);
    lang_sys.u16(0xFFFF);
    lang_sys.u16(feature_indices.len() as u16);
    for &fi in feature_indices {
        lang_sys.u16(fi);
    }

    let n = scripts.len();
    let header_len = 2 + n * 6;
    let lang_sys_off = header_len + n * 4;
    let mut b = Buf::new();
    b.u16(n as u16);
    for (i, tag) in scripts.iter().enumerate() {
        b.tag(tag);
        b.u16((header_len + i * 4) as u16);
    }
    for i in 0..n {
        let script_start = header_len + i * 4;
        b.u16((lang_sys_off - script_start) as u16);
        b.u16(0);
    }
    b.bytes(&lang_sys.0);
    b.0
}

fn build_feature_list(features: &[([u8; 4], Vec<u16>)]) -> Vec<u8> {
    let header_len = 2 + features.len() * 6;
    let mut tables = Vec::new();
    let mut offsets = Vec::with_capacity(features.len());
    for (_, lookups) in features {
        offsets.push((header_len + tables.len()) as u16);
        let mut ft = Buf::new();
        ft.u16(0);
        ft.u16(lookups.len() as u16);
        for &li in lookups {
            ft.u16(li);
        }
        tables.extend_from_slice(&ft.0);
    }
    let mut b = Buf::new();
    b.u16(features.len() as u16);
    for (i, (tag, _)) in features.iter().enumerate() {
        b.tag(tag);
        b.u16(offsets[i]);
    }
    b.bytes(&tables);
    b.0
}

fn build_lookup_list(lookups: &[(u16, u16, Vec<u8>)]) -> Vec<u8> {
    let header_len = 2 + lookups.len() * 2;
    let mut payloads = Vec::new();
    let mut offsets = Vec::with_capacity(lookups.len());
    for (lookup_type, lookup_flag, subtable) in lookups {
        offsets.push((header_len + payloads.len()) as u16);
        let mut lt = Buf::new();
        lt.u16(*lookup_type);
        lt.u16(*lookup_flag);
        lt.u16(1);
        lt.u16(8);
        lt.bytes(subtable);
        payloads.extend_from_slice(&lt.0);
    }
    let mut b = Buf::new();
    b.u16(lookups.len() as u16);
    for off in offsets {
        b.u16(off);
    }
    b.bytes(&payloads);
    b.0
}

fn wrap_otl_table(script_list: &[u8], feature_list: &[u8], lookup_list: &[u8]) -> Vec<u8> {
    let sl_off = 10u16;
    let fl_off = sl_off + script_list.len() as u16;
    let ll_off = fl_off + feature_list.len() as u16;
    let mut b = Buf::new();
    b.u32(0x0001_0000);
    b.u16(sl_off);
    b.u16(fl_off);
    b.u16(ll_off);
    b.bytes(script_list);
    b.bytes(feature_list);
    b.bytes(lookup_list);
    b.0
}

fn build_single_subst(pairs: &[(u16, u16)]) -> Vec<u8> {
    let mut sorted = pairs.to_vec();
    sorted.sort_unstable_by_key(|&(from, _)| from);
    sorted.dedup_by_key(|p| p.0);
    let cov_gids: Vec<u16> = sorted.iter().map(|&(f, _)| f).collect();
    let cov = build_coverage(&cov_gids);
    let cov_off = (6 + sorted.len() * 2) as u16;

    let mut b = Buf::new();
    b.u16(2);
    b.u16(cov_off);
    b.u16(sorted.len() as u16);
    for &(_, to) in &sorted {
        b.u16(to);
    }
    b.bytes(&cov);
    b.0
}

fn build_ligature_subst(entries: &[(Vec<u16>, u16)]) -> Vec<u8> {
    let mut by_first: BTreeMap<u16, Vec<(Vec<u16>, u16)>> = BTreeMap::new();
    for (comps, lig) in entries {
        if comps.len() >= 2 {
            by_first.entry(comps[0]).or_default().push((comps[1..].to_vec(), *lig));
        }
    }
    for list in by_first.values_mut() {
        list.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    }
    let first_gids: Vec<u16> = by_first.keys().copied().collect();
    let cov = build_coverage(&first_gids);
    let header_len = 6 + first_gids.len() * 2;

    let mut lig_sets_bytes = Vec::new();
    let mut lig_set_offsets = Vec::with_capacity(first_gids.len());
    for list in by_first.values() {
        lig_set_offsets.push((header_len + lig_sets_bytes.len()) as u16);
        let mut ls = Buf::new();
        let ls_hdr = 2 + list.len() * 2;
        let mut lig_bytes = Vec::new();
        let mut lig_offs = Vec::with_capacity(list.len());
        for (rest, lig_gid) in list {
            lig_offs.push((ls_hdr + lig_bytes.len()) as u16);
            let mut lb = Buf::new();
            lb.u16(*lig_gid);
            lb.u16((rest.len() + 1) as u16);
            for &g in rest {
                lb.u16(g);
            }
            lig_bytes.extend_from_slice(&lb.0);
        }
        ls.u16(list.len() as u16);
        for o in lig_offs {
            ls.u16(o);
        }
        ls.bytes(&lig_bytes);
        lig_sets_bytes.extend_from_slice(&ls.0);
    }

    let cov_off = (header_len + lig_sets_bytes.len()) as u16;
    let mut b = Buf::new();
    b.u16(1);
    b.u16(cov_off);
    b.u16(first_gids.len() as u16);
    for o in lig_set_offsets {
        b.u16(o);
    }
    b.bytes(&lig_sets_bytes);
    b.bytes(&cov);
    b.0
}

pub struct GsubInput {
    pub case_pairs: Vec<(u16, u16)>,
    pub frac_ligs: Vec<(Vec<u16>, u16)>,
    pub liga_ligs: Vec<(Vec<u16>, u16)>,
    pub tnum_pairs: Vec<(u16, u16)>,
}

pub fn build_gsub(input: &GsubInput) -> Vec<u8> {
    let mut features: Vec<([u8; 4], Vec<u16>)> = Vec::new();
    let mut lookups: Vec<(u16, u16, Vec<u8>)> = Vec::new();

    if !input.case_pairs.is_empty() {
        let li = lookups.len() as u16;
        lookups.push((1, 0, build_single_subst(&input.case_pairs)));
        features.push((*b"case", vec![li]));
    }
    if !input.frac_ligs.is_empty() {
        let li = lookups.len() as u16;
        lookups.push((4, 0, build_ligature_subst(&input.frac_ligs)));
        features.push((*b"frac", vec![li]));
    }
    if !input.liga_ligs.is_empty() {
        let li = lookups.len() as u16;
        lookups.push((4, 0, build_ligature_subst(&input.liga_ligs)));
        features.push((*b"liga", vec![li]));
    }
    if !input.tnum_pairs.is_empty() {
        let li = lookups.len() as u16;
        lookups.push((1, 0, build_single_subst(&input.tnum_pairs)));
        features.push((*b"tnum", vec![li]));
    }

    let feat_idxs: Vec<u16> = (0..features.len() as u16).collect();
    let sl = build_script_list(&[b"DFLT", b"cyrl", b"grek", b"latn"], &feat_idxs);
    let fl = build_feature_list(&features);
    let ll = build_lookup_list(&lookups);
    wrap_otl_table(&sl, &fl, &ll)
}

#[derive(Debug, Clone, Copy)]
pub struct MarkAnchor {
    pub gid: u16,
    /// 0 = top, 1 = bottom
    pub class: u16,
    pub x: i16,
    pub y: i16,
    /// Top/bottom stacking anchor for mkmk (offset relative to mark origin).
    pub stack_x: i16,
    pub stack_y: i16,
}

#[derive(Debug, Clone, Copy)]
pub struct BaseAnchor {
    pub gid: u16,
    pub top: Option<(i16, i16)>,
    pub bottom: Option<(i16, i16)>,
}

fn build_anchor_fmt1(x: i16, y: i16) -> Vec<u8> {
    let mut b = Buf::new();
    b.u16(1); // format 1
    b.i16(x);
    b.i16(y);
    b.0
}

fn build_mark_array(marks: &[MarkAnchor]) -> Vec<u8> {
    let hdr = 2 + marks.len() * 4;
    let mut anchors_bytes = Vec::new();
    let mut b = Buf::new();
    b.u16(marks.len() as u16);
    for m in marks {
        let rel = (hdr + anchors_bytes.len()) as u16;
        b.u16(m.class);
        b.u16(rel);
        anchors_bytes.extend_from_slice(&build_anchor_fmt1(m.x, m.y));
    }
    b.bytes(&anchors_bytes);
    b.0
}

/// Build GPOS MarkBasePos format 1 subtable (lookup type 4).
fn build_mark_base_pos(marks: &[MarkAnchor], bases: &[BaseAnchor]) -> Vec<u8> {
    let mut smarks = marks.to_vec();
    smarks.sort_by_key(|m| m.gid);
    let mut sbases = bases.to_vec();
    sbases.sort_by_key(|b| b.gid);

    let mark_gids: Vec<u16> = smarks.iter().map(|m| m.gid).collect();
    let base_gids: Vec<u16> = sbases.iter().map(|b| b.gid).collect();
    let mark_cov = build_coverage(&mark_gids);
    let base_cov = build_coverage(&base_gids);
    let mark_array = build_mark_array(&smarks);

    // BaseArray: classCount = 2 (0 = top, 1 = bottom)
    let ba_hdr = 2 + sbases.len() * 4;
    let mut ba_anchors = Vec::new();
    let mut ba = Buf::new();
    ba.u16(sbases.len() as u16);
    for base in &sbases {
        for opt in [base.top, base.bottom] {
            if let Some((ax, ay)) = opt {
                let rel = (ba_hdr + ba_anchors.len()) as u16;
                ba.u16(rel);
                ba_anchors.extend_from_slice(&build_anchor_fmt1(ax, ay));
            } else {
                ba.u16(0);
            }
        }
    }
    ba.bytes(&ba_anchors);

    let mark_cov_off = 12u16;
    let base_cov_off = mark_cov_off + mark_cov.len() as u16;
    let mark_arr_off = base_cov_off + base_cov.len() as u16;
    let base_arr_off = mark_arr_off + mark_array.len() as u16;

    let mut sub = Buf::new();
    sub.u16(1); // format 1
    sub.u16(mark_cov_off);
    sub.u16(base_cov_off);
    sub.u16(2); // markClassCount (top, bottom)
    sub.u16(mark_arr_off);
    sub.u16(base_arr_off);
    sub.bytes(&mark_cov);
    sub.bytes(&base_cov);
    sub.bytes(&mark_array);
    sub.bytes(&ba.0);
    sub.0
}

/// Build GPOS MarkMarkPos format 1 subtable (lookup type 6) for stacking marks (e.g. Vietnamese).
fn build_mark_mark_pos(marks: &[MarkAnchor]) -> Vec<u8> {
    let mut smarks = marks.to_vec();
    smarks.sort_by_key(|m| m.gid);
    let gids: Vec<u16> = smarks.iter().map(|m| m.gid).collect();
    let cov1 = build_coverage(&gids);
    let cov2 = build_coverage(&gids);
    let mark1_array = build_mark_array(&smarks);

    // Mark2Array: classCount = 2; each mark exposes its stack anchor on its own class
    let m2_hdr = 2 + smarks.len() * 4;
    let mut m2_anchors = Vec::new();
    let mut m2 = Buf::new();
    m2.u16(smarks.len() as u16);
    for m in &smarks {
        for cls in 0u16..2 {
            if cls == m.class {
                let rel = (m2_hdr + m2_anchors.len()) as u16;
                m2.u16(rel);
                m2_anchors.extend_from_slice(&build_anchor_fmt1(m.stack_x, m.stack_y));
            } else {
                m2.u16(0);
            }
        }
    }
    m2.bytes(&m2_anchors);

    let cov1_off = 12u16;
    let cov2_off = cov1_off + cov1.len() as u16;
    let m1_off = cov2_off + cov2.len() as u16;
    let m2_off = m1_off + mark1_array.len() as u16;

    let mut sub = Buf::new();
    sub.u16(1);
    sub.u16(cov1_off);
    sub.u16(cov2_off);
    sub.u16(2);
    sub.u16(m1_off);
    sub.u16(m2_off);
    sub.bytes(&cov1);
    sub.bytes(&cov2);
    sub.bytes(&mark1_array);
    sub.bytes(&m2.0);
    sub.0
}

fn build_kern_pair_pos2(
    left_classes: &[Vec<u16>],
    right_classes: &[Vec<u16>],
    kern_values: &BTreeMap<(u16, u16), i16>,
) -> Vec<u8> {
    let mut cdef1_map = BTreeMap::new();
    let mut cov_set = BTreeSet::new();
    for (ci, gids) in left_classes.iter().enumerate() {
        let cls = (ci + 1) as u16;
        for &g in gids {
            cdef1_map.insert(g, cls);
            cov_set.insert(g);
        }
    }
    let mut cdef2_map = BTreeMap::new();
    for (ci, gids) in right_classes.iter().enumerate() {
        let cls = (ci + 1) as u16;
        for &g in gids {
            cdef2_map.insert(g, cls);
        }
    }

    let cov_gids: Vec<u16> = cov_set.into_iter().collect();
    let cov = build_coverage(&cov_gids);
    let cd1 = build_class_def(&cdef1_map);
    let cd2 = build_class_def(&cdef2_map);

    let class1_count = (left_classes.len() + 1) as u16;
    let class2_count = (right_classes.len() + 1) as u16;
    let matrix_bytes = class1_count as usize * class2_count as usize * 2;
    let cov_off = (16 + matrix_bytes) as u16;
    let cd1_off = cov_off + cov.len() as u16;
    let cd2_off = cd1_off + cd1.len() as u16;

    let mut sub = Buf::new();
    sub.u16(2);
    sub.u16(cov_off);
    sub.u16(0x0004);
    sub.u16(0x0000);
    sub.u16(cd1_off);
    sub.u16(cd2_off);
    sub.u16(class1_count);
    sub.u16(class2_count);
    for c1 in 0..class1_count {
        for c2 in 0..class2_count {
            sub.i16(kern_values.get(&(c1, c2)).copied().unwrap_or(0));
        }
    }
    sub.bytes(&cov);
    sub.bytes(&cd1);
    sub.bytes(&cd2);
    sub.0
}

/// Build `GPOS` v1.0 with `kern` (PairPos fmt 2), `mark` (MarkBasePos fmt 1), and `mkmk` (MarkMarkPos fmt 1).
pub fn build_gpos(
    left_classes: &[Vec<u16>],
    right_classes: &[Vec<u16>],
    kern_values: &BTreeMap<(u16, u16), i16>,
    marks: &[MarkAnchor],
    bases: &[BaseAnchor],
) -> Vec<u8> {
    let mut lookups: Vec<(u16, u16, Vec<u8>)> = Vec::new();
    let mut features: Vec<([u8; 4], Vec<u16>)> = Vec::new();

    // Alphabetical feature tags: kern, mark, mkmk
    let l_kern = lookups.len() as u16;
    lookups.push((2, 0, build_kern_pair_pos2(left_classes, right_classes, kern_values)));
    features.push((*b"kern", vec![l_kern]));

    if !marks.is_empty() && !bases.is_empty() {
        let l_mark = lookups.len() as u16;
        lookups.push((4, 0, build_mark_base_pos(marks, bases)));
        features.push((*b"mark", vec![l_mark]));

        let l_mkmk = lookups.len() as u16;
        lookups.push((6, 0, build_mark_mark_pos(marks)));
        features.push((*b"mkmk", vec![l_mkmk]));
    }

    let feat_idxs: Vec<u16> = (0..features.len() as u16).collect();
    let sl = build_script_list(&[b"DFLT", b"cyrl", b"grek", b"latn"], &feat_idxs);
    let fl = build_feature_list(&features);
    let ll = build_lookup_list(&lookups);
    wrap_otl_table(&sl, &fl, &ll)
}
