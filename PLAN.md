# Damocles Sans — Pro-Grade Roadmap

Active plan for upcoming work (all in pure Rust). Completed phases are archived in [plan_archive.md](plan_archive.md).

---

## Current Status (v0.200)
- **`0 FAIL`, `16 WARN`, `96 PASS`** across all 4 weights (`Regular`, `Medium`, `SemiBold`, `Bold`)
- `527` glyphs (`165` composite), `481` cmap codepoints, `4,820` kern pairs, `GDEF` / `GSUB [case,frac,liga,tnum]` / `GPOS [kern]` / `gasp`
- Remaining 4 `WARN`s per weight (intentional/deferred):
  1. `section(100)` slightly over 90-point audit threshold (4 overlapping circular arcs)
  2. Un-merged overlapping contours (`OVERLAP_SIMPLE` flag `0x40` is set per OpenType 1.8.2 spec)
  3. `U+00D0(Ð) == U+0110(Đ)` (standard Unicode identical Latin Eth / D-with-stroke glyph)
  4. Unhinted (no `fpgm`/`prep`/`cvt ` TrueType bytecode yet)

---

## Phase 3 — Tooling, Specimens & Release
- [ ] Port PNG specimen renderer to Rust (hero, size ramp/kerning, glyph map, diacritics/currencies/arrows check) and regenerate `dist/specimens/*.png` for v0.200
- [ ] Retire Python build/validation scripts once Rust pipeline covers everything
- [ ] Add `--strict` mode to `damocles-audit` for CI gating (exits non-zero on `FAIL`)
- [ ] Tag `v0.200` release

## Phase 4 — Future Enhancements (Optional)
- [ ] TrueType hinting (`fpgm`/`prep`/`cvt ` + instructions) for crisp 10–14 px low-DPI rendering
- [ ] Full curved-Bézier boolean union (if destructive overlap removal is ever needed for non-VF targets)
- [ ] `GPOS` `mark`/`mkmk` anchor tables + combining diacritics
- [ ] Expand scripts: Vietnamese (`14/14`), Cyrillic, Greek
- [ ] True italics/obliques and variable font axes (`fvar`/`STAT`/`gvar`/`avar`)
