# Damocles Sans — Pro-Grade Roadmap

Active plan for upcoming work (all in pure Rust). Completed phases are archived in [plan_archive.md](plan_archive.md).

---

## Current Status (v0.300+)
- **100% pure zero-dependency Rust pipeline** (`damocles-builder` + `damocles-audit` incl. `--strict`, `--compare`, `--preview`, `--specimens --scale`) + GitHub Actions CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml))
- **9 fonts built:** 4 Roman (`Regular`, `Medium`, `SemiBold`, `Bold`), 4 Italic/Oblique (`10°`), 1 Variable (`DamoclesSans[wght].ttf`)
- **`0 FAIL`, `33 WARN`, `225 PASS`** across all 9 fonts (`damocles-audit --strict`)
- **External verification passed:**
  - **HarfBuzz 8.3.0 (`hb-shape`):** verified `kern`, `liga`, `frac`, `tnum`, `case`, `mark`, `mkmk`, and live `wght` interpolation (`400 → 550 → 700` exact match to static Bold)
  - **FontTools 4.46.0:** all 19 tables × 9 fonts parse cleanly with zero warnings (fixed `head` timestamps and `gvar` `PRIVATE_POINT_NUMBERS` flag)
  - **Fontconfig (`fc-validate` / `fc-query`):** all 9 fonts valid; native recognition for `be`, `el`, `ro`, `ru`, `uk`, `vi` (plus 130+ Latin languages)
- **`783` glyphs** (`165` composite, `3` empty), **`737` cmap codepoints**, **`6,740` kern pairs**, **`780/780` (100%) `gvar` compatibility**, **all 10 digits (`0–9` + `.tf`) non-overlapping**
- Remaining intentional `WARN`s:
  1. `section(100)` over 90-point audit threshold (4 overlapping circular arcs)
  2. Un-merged overlapping contours on `420–431/780` glyphs (`OVERLAP_SIMPLE` flag `0x40` set per OpenType 1.8.2 spec; retained for VF compatibility)
  3. 30–31 authentic multi-script homoglyph duplicate-shape groups (Latin/Greek/Cyrillic; `0` redundant arrow codepoints)
  4. `25` glyphs with consecutive duplicate points on Roman masters + VF (synchronized tiny horn/hook sub-segments kept to preserve `780/780` `gvar` point compatibility)
  5. `DamoclesSans[wght].ttf` intentionally unhinted (`gasp = [(65535, 10)]`)

---

## Future Enhancements (Optional)
- [ ] Add `avar` optical weight curve and optional `slnt` axis to `DamoclesSans[wght].ttf`
- [ ] Design true optical italics (distinct `a`/`g`/`f` constructions) to replace geometric `10°` obliques
- [ ] Expand dedicated cross-script kerning tables for Greek, Cyrillic, and Vietnamese pairs
- [ ] Eliminate the 25 Roman `gvar`-sync duplicate points by normalizing horn/hook curve control lengths in `Regular` vs `Bold`
- [ ] Full stem-width delta/grid-fitting TrueType hinting for 9–12 px Windows ClearType
- [ ] Add `cmap` format 12 if coverage expands beyond the BMP (`> U+FFFF`)
- [ ] Expand automated Rust unit tests for `hinting.rs`, `variable.rs`, and `GPOS` `mark`/`mkmk` binary layout
