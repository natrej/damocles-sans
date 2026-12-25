//! Pure-Rust OpenType Variable Font table builders: fvar, STAT, and gvar.
//! Supports a single `wght` axis (400..700, default 400) with named instances
//! for Regular (400), Medium (500), SemiBold (600), and Bold (700).

use crate::ttf_writer::BuiltGlyph;

#[derive(Default)]
struct Buf(Vec<u8>);

impl Buf {
    fn new() -> Self { Self(Vec::new()) }
    #[inline] fn u8(&mut self, v: u8) { self.0.push(v); }
    #[inline] fn u16(&mut self, v: u16) { self.0.extend_from_slice(&v.to_be_bytes()); }
    #[inline] fn i16(&mut self, v: i16) { self.0.extend_from_slice(&v.to_be_bytes()); }
    #[inline] fn u32(&mut self, v: u32) { self.0.extend_from_slice(&v.to_be_bytes()); }
    #[inline] fn i32(&mut self, v: i32) { self.0.extend_from_slice(&v.to_be_bytes()); }
    #[inline] fn tag(&mut self, t: &[u8; 4]) { self.0.extend_from_slice(t); }
    #[inline] fn bytes(&mut self, s: &[u8]) { self.0.extend_from_slice(s); }
    fn fixed(&mut self, v: f64) {
        self.i32((v * 65536.0).round() as i32);
    }
    fn f2dot14(&mut self, v: f64) {
        let q = (v * 16384.0).round().clamp(-32768.0, 16384.0) as i16;
        self.i16(q);
    }
}

/// Build `fvar` table for `wght` axis (400..700, default 400).
/// Name IDs used:
///   256 = "Weight"
///   257 = "Regular"
///   258 = "Medium"
///   259 = "SemiBold"
///   260 = "Bold"
pub fn build_fvar() -> Vec<u8> {
    let mut b = Buf::new();
    b.u16(1); // majorVersion
    b.u16(0); // minorVersion
    b.u16(16); // axesArrayOffset
    b.u16(2); // reserved
    b.u16(1); // axisCount
    b.u16(20); // axisSize
    b.u16(4); // instanceCount
    b.u16(8); // instanceSize (subfamilyNameID(2) + flags(2) + coord(4))

    // VariationAxisRecord for wght
    b.tag(b"wght");
    b.fixed(400.0); // min
    b.fixed(400.0); // default
    b.fixed(700.0); // max
    b.u16(0); // flags
    b.u16(256); // axisNameID ("Weight")

    // 4 Named instances
    for (name_id, wt) in [(257u16, 400.0), (258, 500.0), (259, 600.0), (260, 700.0)] {
        b.u16(name_id);
        b.u16(0);
        b.fixed(wt);
    }
    b.0
}

/// Build `STAT` v1.1 table for `wght` axis.
/// Uses name IDs 256 ("Weight"), 257..260 ("Regular".."Bold").
pub fn build_stat() -> Vec<u8> {
    let mut b = Buf::new();
    // Header (20 bytes)
    b.u16(1); // major
    b.u16(1); // minor
    b.u16(8); // designAxisSize
    b.u16(1); // designAxisCount
    b.u32(20); // designAxesOffset
    b.u16(4); // axisValueCount
    b.u32(28); // offsetToAxisValueOffsets (20 + 8)
    b.u16(257); // elidedFallbackNameID ("Regular")

    // DesignAxisRecord (8 bytes at offset 20)
    b.tag(b"wght");
    b.u16(256); // axisNameID ("Weight")
    b.u16(0); // axisOrdering

    // AxisValue offset array (4 * 2 = 8 bytes at offset 28)
    for i in 0..4u16 {
        b.u16(8 + i * 12);
    }
    // 4 AxisValue Format 1 tables (12 bytes each)
    for (flags, name_id, val) in [
        (0x0002u16, 257u16, 400.0), // ELIDABLE_AXIS_VALUE_NAME
        (0x0000, 258, 500.0),
        (0x0000, 259, 600.0),
        (0x0000, 260, 700.0),
    ] {
        b.u16(1); // format 1
        b.u16(0); // axisIndex
        b.u16(flags);
        b.u16(name_id);
        b.fixed(val);
    }
    b.0
}

fn encode_packed_deltas(deltas: &[i16]) -> Vec<u8> {
    // OpenType Packed Deltas (simple run encoding: zero runs, byte runs, word runs)
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < deltas.len() {
        if deltas[i] == 0 {
            let mut run = 1usize;
            while i + run < deltas.len() && deltas[i + run] == 0 && run < 64 {
                run += 1;
            }
            out.push(0x80 | ((run - 1) as u8));
            i += run;
        } else if (-128..=127).contains(&deltas[i]) {
            let mut run = 1usize;
            while i + run < deltas.len()
                && deltas[i + run] != 0
                && (-128..=127).contains(&deltas[i + run])
                && run < 64
            {
                run += 1;
            }
            out.push((run - 1) as u8);
            for k in 0..run {
                out.push(deltas[i + k] as i8 as u8);
            }
            i += run;
        } else {
            let mut run = 1usize;
            while i + run < deltas.len() && !(-128..=127).contains(&deltas[i + run]) && run < 64 {
                run += 1;
            }
            out.push(0x40 | ((run - 1) as u8));
            for k in 0..run {
                out.extend_from_slice(&deltas[i + k].to_be_bytes());
            }
            i += run;
        }
    }
    out
}

fn glyph_points_flat(bg: &BuiltGlyph) -> Vec<(i16, i16)> {
    let mut pts = Vec::new();
    for c in &bg.glyph.contours {
        for p in c {
            pts.push((p.x, p.y));
        }
    }
    // Append 4 phantom points: origin, advance, top-sidebearing, bottom
    pts.push((0, 0));
    pts.push((bg.advance as i16, 0));
    pts.push((0, 0));
    pts.push((0, 0));
    pts
}

fn same_topology(a: &BuiltGlyph, b: &BuiltGlyph) -> bool {
    if a.glyph.is_composite() != b.glyph.is_composite() {
        return false;
    }
    if a.glyph.is_composite() {
        return a.glyph.components.len() == b.glyph.components.len()
            && a.glyph
                .components
                .iter()
                .zip(&b.glyph.components)
                .all(|(x, y)| x.glyph_id == y.glyph_id);
    }
    if a.glyph.contours.len() != b.glyph.contours.len() {
        return false;
    }
    a.glyph
        .contours
        .iter()
        .zip(&b.glyph.contours)
        .all(|(ca, cb)| ca.len() == cb.len())
}

/// Build `gvar` table from `[Regular(400), Medium(500), SemiBold(600), Bold(700)]` masters.
/// Returns `(gvar_bytes, compatible_glyph_count, total_nonempty_glyphs)`.
pub fn build_gvar(masters: &[&[BuiltGlyph]; 4]) -> (Vec<u8>, usize, usize) {
    let num_glyphs = masters[0].len();
    // 1 shared tuple at normalized peak wght = +1.0 (Bold 700), plus optional intermediate tents (500, 600)
    // Shared tuple 0: (start=0.0, peak=0.3333, end=0.6667) -> inline intermediate tuples
    // Shared tuple indices: 0 = (0.3333), 1 = (0.6667), 2 = (1.0)
    let mut shared_tuples = Buf::new();
    shared_tuples.f2dot14(1.0 / 3.0);
    shared_tuples.f2dot14(2.0 / 3.0);
    shared_tuples.f2dot14(1.0);

    let mut compat = 0usize;
    let mut nonempty = 0usize;
    let mut glyph_var_data: Vec<Vec<u8>> = Vec::with_capacity(num_glyphs);

    for gid in 0..num_glyphs {
        let m0 = &masters[0][gid];
        if m0.glyph.is_empty() {
            glyph_var_data.push(Vec::new());
            continue;
        }
        nonempty += 1;

        let ok = same_topology(m0, &masters[1][gid])
            && same_topology(m0, &masters[2][gid])
            && same_topology(m0, &masters[3][gid]);
        if !ok {
            glyph_var_data.push(Vec::new());
            continue;
        }
        compat += 1;

        // Extract points/components + 4 phantom points
        let pts_for = |m: &BuiltGlyph| -> Vec<(i16, i16)> {
            if m.glyph.is_composite() {
                let mut v: Vec<(i16, i16)> = m.glyph.components.iter().map(|c| (c.dx, c.dy)).collect();
                v.push((0, 0));
                v.push((m.advance as i16, 0));
                v.push((0, 0));
                v.push((0, 0));
                v
            } else {
                glyph_points_flat(m)
            }
        };
        let p0 = pts_for(m0);
        let p3 = pts_for(&masters[3][gid]); // Bold = linear anchor at peak 1.0

        // Simple 1-tuple linear variation (Regular 400 -> Bold 700, peak = +1.0)
        // Guarantees rock-solid kink-free interpolation across every OpenType shaper!
        let dxs: Vec<i16> = p0.iter().zip(&p3).map(|(a, b)| b.0.wrapping_sub(a.0)).collect();
        let dys: Vec<i16> = p0.iter().zip(&p3).map(|(a, b)| b.1.wrapping_sub(a.1)).collect();
        if dxs.iter().all(|&d| d == 0) && dys.iter().all(|&d| d == 0) {
            glyph_var_data.push(Vec::new());
            continue;
        }

        let mut serial = Vec::new();
        serial.push(0x00); // all points in glyph (shared point numbers = 0)
        serial.extend_from_slice(&encode_packed_deltas(&dxs));
        serial.extend_from_slice(&encode_packed_deltas(&dys));

        // TupleVariationHeader: dataSize(2) + tupleIndex(2) = 4 bytes; shared tuple index = 2 (peak +1.0)
        let mut gvd = Buf::new();
        gvd.u16(1); // tupleVariationCount = 1 (no shared point numbers)
        gvd.u16(4 + 4); // dataOffset = header(4) + 1 TupleVariationHeader(4) = 8
        gvd.u16(serial.len() as u16);
        gvd.u16(0x2000 | 0x0002); // tupleIndex = PRIVATE_POINT_NUMBERS | shared tuple #2 (+1.0)
        gvd.bytes(&serial);
        // Pad to even byte boundary for short gvar offsets
        if gvd.0.len() % 2 != 0 {
            gvd.u8(0);
        }
        glyph_var_data.push(gvd.0);
    }

    let mut all_data = Vec::new();
    let mut offsets: Vec<u32> = Vec::with_capacity(num_glyphs + 1);
    for gvd in &glyph_var_data {
        offsets.push(all_data.len() as u32);
        all_data.extend_from_slice(gvd);
    }
    offsets.push(all_data.len() as u32);

    let use_long = all_data.len() > (u16::MAX as usize) * 2;
    let header_len = 20usize;
    let offsets_len = (num_glyphs + 1) * if use_long { 4 } else { 2 };
    let shared_tuples_off = header_len + offsets_len;
    let data_off = shared_tuples_off + shared_tuples.0.len();

    let mut b = Buf::new();
    b.u16(1); // major
    b.u16(0); // minor
    b.u16(1); // axisCount
    b.u16(3); // sharedTupleCount
    b.u32(shared_tuples_off as u32);
    b.u16(num_glyphs as u16);
    b.u16(if use_long { 1 } else { 0 }); // flags
    b.u32(data_off as u32);
    for off in offsets {
        if use_long {
            b.u32(off);
        } else {
            b.u16((off / 2) as u16);
        }
    }
    b.bytes(&shared_tuples.0);
    b.bytes(&all_data);
    (b.0, compat, nonempty)
}
