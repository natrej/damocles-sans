//! Zero-dependency OpenType Layout binary builders: GDEF, GSUB, GPOS, and gasp.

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

/// Build `gasp` v1 table for crisp unhinted grayscale + symmetric ClearType smoothing at all sizes.
pub fn build_gasp() -> Vec<u8> {
    let mut b = Buf::new();
    b.u16(1); // version = 1 (symmetric flags supported)
    b.u16(1); // numRanges
    b.u16(0xFFFF); // rangeMaxPPEM
    b.u16(0x000A); // GASP_DOGRAY (0x0002) | GASP_SYMMETRIC_SMOOTHING (0x0008)
    b.0
}

/// Build `ClassDef` format 2 from sorted (gid, class) entries (skipping class 0).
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
    b.u16(2); // format 2
    b.u16(ranges.len() as u16);
    for (s, e, c) in ranges {
        b.u16(s);
        b.u16(e);
        b.u16(c);
    }
    b.0
}

/// Build `Coverage` format 1 from a sorted, deduplicated slice of GIDs.
fn build_coverage(gids: &[u16]) -> Vec<u8> {
    let mut b = Buf::new();
    b.u16(1); // format 1
    b.u16(gids.len() as u16);
    for &g in gids {
        b.u16(g);
    }
    b.0
}

/// Build `GDEF` v1.0 with GlyphClassDef (1 = base, 2 = ligature).
pub fn build_gdef(base_gids: &[u16], lig_gids: &[u16]) -> Vec<u8> {
    let mut classes = BTreeMap::new();
    for &g in base_gids {
        classes.insert(g, 1);
    }
    for &g in lig_gids {
        classes.insert(g, 2);
    }
    let class_def = build_class_def(&classes);
    let mut b = Buf::new();
    b.u32(0x0001_0000); // major 1, minor 0
    b.u16(12); // glyphClassDefOffset
    b.u16(0); // attachListOffset
    b.u16(0); // ligCaretListOffset
    b.u16(0); // markAttachClassDefOffset
    b.bytes(&class_def);
    b.0
}

/// Build ScriptList with DFLT/dflt and latn/dflt referencing all features in `feature_indices`.
fn build_script_list(feature_indices: &[u16]) -> Vec<u8> {
    let mut lang_sys = Buf::new();
    lang_sys.u16(0); // lookupOrderOffset
    lang_sys.u16(0xFFFF); // reqFeatureIndex
    lang_sys.u16(feature_indices.len() as u16);
    for &fi in feature_indices {
        lang_sys.u16(fi);
    }

    // ScriptList: 2 scripts (DFLT, latn), each with defaultLangSys pointing to same LangSys struct
    // Header: count(2) + 2*(tag(4)+off(2)) = 14 bytes
    // Script DFLT at 14: defaultLangSysOffset(2) + langSysCount(2) = 4 bytes -> 18
    // Script latn at 18: 4 bytes -> 22
    // LangSys at 22
    let mut b = Buf::new();
    b.u16(2);
    b.tag(b"DFLT");
    b.u16(14);
    b.tag(b"latn");
    b.u16(18);
    // DFLT Script table (offset 14): LangSys is at 22 -> rel = 8
    b.u16(8);
    b.u16(0);
    // latn Script table (offset 18): LangSys is at 22 -> rel = 4
    b.u16(4);
    b.u16(0);
    b.bytes(&lang_sys.0);
    b.0
}

fn build_feature_list(features: &[([u8; 4], Vec<u16>)]) -> Vec<u8> {
    // Header: count(2) + n*(tag(4)+off(2))
    let header_len = 2 + features.len() * 6;
    let mut tables = Vec::new();
    let mut offsets = Vec::with_capacity(features.len());
    for (_, lookups) in features {
        offsets.push((header_len + tables.len()) as u16);
        let mut ft = Buf::new();
        ft.u16(0); // featureParamsOffset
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

fn build_lookup_list(lookups: &[(u16, Vec<u8>)]) -> Vec<u8> {
    let header_len = 2 + lookups.len() * 2;
    let mut payloads = Vec::new();
    let mut offsets = Vec::with_capacity(lookups.len());
    for (lookup_type, subtable) in lookups {
        offsets.push((header_len + payloads.len()) as u16);
        let mut lt = Buf::new();
        lt.u16(*lookup_type);
        lt.u16(0); // lookupFlag
        lt.u16(1); // subTableCount
        lt.u16(8); // subtable offset relative to Lookup start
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
    b.u32(0x0001_0000); // major 1, minor 0
    b.u16(sl_off);
    b.u16(fl_off);
    b.u16(ll_off);
    b.bytes(script_list);
    b.bytes(feature_list);
    b.bytes(lookup_list);
    b.0
}

/// SingleSubst format 2 subtable.
fn build_single_subst(pairs: &[(u16, u16)]) -> Vec<u8> {
    let mut sorted = pairs.to_vec();
    sorted.sort_unstable_by_key(|&(from, _)| from);
    sorted.dedup_by_key(|p| p.0);
    let cov_gids: Vec<u16> = sorted.iter().map(|&(f, _)| f).collect();
    let cov = build_coverage(&cov_gids);
    let cov_off = (6 + sorted.len() * 2) as u16;

    let mut b = Buf::new();
    b.u16(2); // format 2
    b.u16(cov_off);
    b.u16(sorted.len() as u16);
    for &(_, to) in &sorted {
        b.u16(to);
    }
    b.bytes(&cov);
    b.0
}

/// LigatureSubst format 1 subtable. Each entry is `(components, ligature_gid)` where `components.len() >= 2`.
fn build_ligature_subst(entries: &[(Vec<u16>, u16)]) -> Vec<u8> {
    let mut by_first: BTreeMap<u16, Vec<(Vec<u16>, u16)>> = BTreeMap::new();
    for (comps, lig) in entries {
        if comps.len() >= 2 {
            by_first.entry(comps[0]).or_default().push((comps[1..].to_vec(), *lig));
        }
    }
    // Sort longer sequences first within each LigatureSet (OpenType best practice)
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
    b.u16(1); // format 1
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

/// Build `GSUB` v1.0 with features sorted alphabetically by tag (`case`, `frac`, `liga`, `tnum`).
pub fn build_gsub(input: &GsubInput) -> Vec<u8> {
    let mut features: Vec<([u8; 4], Vec<u16>)> = Vec::new();
    let mut lookups: Vec<(u16, Vec<u8>)> = Vec::new();

    if !input.case_pairs.is_empty() {
        let li = lookups.len() as u16;
        lookups.push((1, build_single_subst(&input.case_pairs)));
        features.push((*b"case", vec![li]));
    }
    if !input.frac_ligs.is_empty() {
        let li = lookups.len() as u16;
        lookups.push((4, build_ligature_subst(&input.frac_ligs)));
        features.push((*b"frac", vec![li]));
    }
    if !input.liga_ligs.is_empty() {
        let li = lookups.len() as u16;
        lookups.push((4, build_ligature_subst(&input.liga_ligs)));
        features.push((*b"liga", vec![li]));
    }
    if !input.tnum_pairs.is_empty() {
        let li = lookups.len() as u16;
        lookups.push((1, build_single_subst(&input.tnum_pairs)));
        features.push((*b"tnum", vec![li]));
    }

    let feat_idxs: Vec<u16> = (0..features.len() as u16).collect();
    let sl = build_script_list(&feat_idxs);
    let fl = build_feature_list(&features);
    let ll = build_lookup_list(&lookups);
    wrap_otl_table(&sl, &fl, &ll)
}

/// Build `GPOS` v1.0 with a single PairPos format 2 (class-based kerning) `kern` lookup.
/// Each class is a slice of GIDs; matrix entries are `(left_class_idx, right_class_idx, x_advance)`.
pub fn build_gpos_kern_classes(
    left_classes: &[Vec<u16>],
    right_classes: &[Vec<u16>],
    kern_values: &BTreeMap<(u16, u16), i16>,
) -> Vec<u8> {
    // Class 0 is reserved for all unlisted glyphs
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

    // PairPos format 2 header = 16 bytes, followed by Class1Record[class1_count] * Class2Record[class2_count] * 2 bytes (xAdvance only)
    let matrix_bytes = class1_count as usize * class2_count as usize * 2;
    let cov_off = (16 + matrix_bytes) as u16;
    let cd1_off = cov_off + cov.len() as u16;
    let cd2_off = cd1_off + cd1.len() as u16;

    let mut sub = Buf::new();
    sub.u16(2); // posFormat = 2 (class-based pair positioning)
    sub.u16(cov_off);
    sub.u16(0x0004); // valueFormat1 = X_ADVANCE
    sub.u16(0x0000); // valueFormat2 = none
    sub.u16(cd1_off);
    sub.u16(cd2_off);
    sub.u16(class1_count);
    sub.u16(class2_count);
    for c1 in 0..class1_count {
        for c2 in 0..class2_count {
            let val = kern_values.get(&(c1, c2)).copied().unwrap_or(0);
            sub.i16(val);
        }
    }
    sub.bytes(&cov);
    sub.bytes(&cd1);
    sub.bytes(&cd2);

    let lookups = vec![(2u16, sub.0)]; // GPOS lookup type 2 = Pair Adjustment
    let features = vec![(*b"kern", vec![0u16])];
    let sl = build_script_list(&[0]);
    let fl = build_feature_list(&features);
    let ll = build_lookup_list(&lookups);
    wrap_otl_table(&sl, &fl, &ll)
}
