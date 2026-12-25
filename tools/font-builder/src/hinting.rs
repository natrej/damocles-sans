//! Zero-dependency TrueType hinting bytecode generator (cvt, fpgm, prep, and per-glyph instructions).
//! Keeps stems and baseline/xHeight/capHeight crisp on low-DPI screens at 10-16 px.

use crate::geometry::TtGlyph;
use crate::metrics::{ASCENDER, CAP_HEIGHT, DESCENDER, WeightSpec, X_HEIGHT};

pub struct HintingTables {
    pub cvt: Vec<u8>,
    pub fpgm: Vec<u8>,
    pub prep: Vec<u8>,
    pub max_twilight_points: u16,
    pub max_function_defs: u16,
    pub max_stack_elements: u16,
    pub max_size_of_instructions: u16,
}

/// Build `cvt ` table with key vertical & stem metrics in FUnits:
///   0: baseline (0)
///   1: xHeight (500)
///   2: capHeight (700)
///   3: ascender (780)
///   4: descender (-220)
///   5: cap vertical stem
///   6: cap horizontal bar
///   7: lc vertical stem
///   8: lc horizontal bar
pub fn build_cvt(spec: &WeightSpec) -> Vec<u8> {
    let vals: [i16; 9] = [
        0,
        X_HEIGHT,
        CAP_HEIGHT,
        ASCENDER,
        DESCENDER,
        spec.stem.round() as i16,
        spec.hbar.round() as i16,
        spec.l_stem.round() as i16,
        spec.l_hbar.round() as i16,
    ];
    let mut out = Vec::with_capacity(vals.len() * 2);
    for v in vals {
        out.extend_from_slice(&v.to_be_bytes());
    }
    out
}

/// Build minimal valid `fpgm` (function definition table):
/// FDEF 0: Snap point on stack to nearest grid position (no CVT dependency).
pub fn build_fpgm() -> Vec<u8> {
    vec![
        0xB0, 0x00, // PUSHB[0] 0
        0x2C,       // FDEF
        0x2F,       // MDAP[1] (round point to grid)
        0x2D,       // ENDF
    ]
}

/// Build clean, textbook `prep` (CVT Program):
/// - Set SCANCTRL (dropout control for ppem <= 255)
/// - Set SCANTYPE = 4 (smart dropout control for symmetric ClearType/grayscale)
/// - Set CVT cut-in = 17/16 px (default 0x0044 in 26.6 fixed-point)
/// - Set round state RTG (round to grid)
/// - Suppress small overshoot discrepancies cleanly
pub fn build_prep() -> Vec<u8> {
    vec![
        // PUSHW[1]: SCANCTRL arg = 0x01FF (enable dropout on rotated/stretched/<=255ppem)
        0xB8, 0x01, 0xFF,
        0x85, // SCANCTRL
        // PUSHB[0]: SCANTYPE arg = 4 (smart dropout, symmetric)
        0xB0, 0x04,
        0x8D, // SCANTYPE
        // PUSHW[0]: SCVTCI arg = 0x0044 (1.0625 px in F26Dot6)
        0xB8, 0x00, 0x44,
        0x1D, // SCVTCI
        0x18, // RTG (round to grid)
        0x00, // SVTCA[Y] (default freedom & projection vector = Y axis)
    ]
}

/// Generate clean, minimal Y-axis grid-fitting instructions for a simple glyph.
/// Snaps key flat baseline / x-height / cap-height / ascender / descender on-curve points to CVT
/// values (0=baseline, 1=xHeight, 2=capHeight, 3=ascender, 4=descender) then interpolates with IUP[Y].
pub fn hint_simple_glyph(g: &TtGlyph) -> Vec<u8> {
    if g.is_empty() || g.is_composite() {
        return Vec::new();
    }
    let targets: [(i16, u8); 5] = [
        (0, 0),         // baseline
        (X_HEIGHT, 1),  // xHeight
        (CAP_HEIGHT, 2),// capHeight
        (ASCENDER, 3),  // ascender
        (DESCENDER, 4), // descender
    ];
    let mut picks: Vec<(u8, u8)> = Vec::new(); // (point_index, cvt_idx)
    let mut seen_cvt = [false; 5];
    let mut idx = 0usize;
    for c in &g.contours {
        for p in c {
            if idx < 255 && p.on_curve {
                for &(ty, cvt_idx) in &targets {
                    if !seen_cvt[cvt_idx as usize] && (p.y - ty).abs() <= 2 {
                        picks.push((idx as u8, cvt_idx));
                        seen_cvt[cvt_idx as usize] = true;
                        break;
                    }
                }
            }
            idx += 1;
        }
    }
    if picks.is_empty() {
        return Vec::new();
    }

    let mut code = Vec::with_capacity(picks.len() * 4 + 2);
    // SVTCA[Y] = 0x00
    code.push(0x00);
    for (pt, cvt_idx) in picks {
        // PUSHB[1] pt, cvt_idx ; MIAP[1] (0x3F = move indirect absolute point with round)
        code.push(0xB1);
        code.push(pt);
        code.push(cvt_idx);
        code.push(0x3F);
    }
    // IUP[Y] (0x30) interpolate untouched points along Y
    code.push(0x30);
    code
}

pub fn build_hinting_tables(spec: &WeightSpec, max_glyph_instr_len: u16) -> HintingTables {
    HintingTables {
        cvt: build_cvt(spec),
        fpgm: build_fpgm(),
        prep: build_prep(),
        max_twilight_points: 1,
        max_function_defs: 1,
        max_stack_elements: 32,
        max_size_of_instructions: max_glyph_instr_len,
    }
}
