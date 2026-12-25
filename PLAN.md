# Damocles Sans — Pro-Grade Roadmap

Active plan for upcoming work (all in pure Rust). Completed phases are archived in [plan_archive.md](plan_archive.md).

---

## Current Status (v0.300)
- **100% pure zero-dependency Rust pipeline** (`damocles-builder` + `damocles-audit` incl. `--strict`, `--compare`, `--preview`, `--specimens`) + GitHub Actions CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml))
- **9 fonts built:** 4 Roman (`Regular`, `Medium`, `SemiBold`, `Bold`), 4 Italic/Oblique (`10°`), 1 Variable (`DamoclesSans[wght].ttf`)
- **`0 FAIL`, `28 WARN`, `225 PASS`** across all 9 fonts (`3 WARN, 25 PASS` per static font; `4 WARN, 25 PASS` on VF)
- **`780` glyphs** (`165` composite, `3` empty), **`734` cmap codepoints**, **`6,740` kern pairs**
- **Coverage:** ASCII `95/95`, Latin-1 `96/96`, Latin Ext-A `128/128`, Romanian `4/4`, Vietnamese-core `14/14` (+ full `U+1EA0..U+1EF9`, `Ơơ`/`Ưư`), Greek `56/56` (+ monotonic accents & dialytika), Cyrillic `64/64` (+ `Ёё`, `Єє`, `Іі`, `Її`, `Ґґ`), combining marks `U+0300..U+0328`
- **Tables:** `GDEF v1.0`, `GSUB v1.0 [case,frac,liga,tnum]`, `GPOS v1.0 [kern,mark,mkmk]`, hinting (`cvt `, `fpgm`, `prep` + per-glyph instructions, `gasp = [(65535, 15)]` on static fonts), `fvar`/`STAT`/`gvar` on VF
- Remaining intentional `WARN`s:
  1. `section(100)` over 90-point audit threshold (4 overlapping circular arcs)
  2. Un-merged overlapping contours (`OVERLAP_SIMPLE` flag `0x40` set per OpenType 1.8.2 spec; retained for VF interpolation compatibility)
  3. 30–31 authentic multi-script homoglyph duplicate-shape groups (Latin/Greek/Cyrillic; `0` redundant arrow codepoints)
  4. `DamoclesSans[wght].ttf` intentionally unhinted (`gasp = [(65535, 10)]`)

---

## Future Enhancements (Optional)
- [ ] Unify `Cu2Qu` subdivision decisions across masters to bring `gvar` compatibility from `556/777` to `777/777`
- [ ] Add `avar` optical weight curve and optional `slnt` axis to `DamoclesSans[wght].ttf`
- [ ] Design true optical italics (distinct `a`/`g`/`f` constructions) to replace geometric `10°` obliques
- [ ] Add `cmap` format 12 if coverage expands beyond the BMP (`> U+FFFF`)
- [ ] Full curved-Bézier boolean union (only if destructive overlap removal is ever needed for non-VF static targets)
- [ ] Expand automated Rust unit tests for `hinting.rs`, `variable.rs`, and `GPOS` `mark`/`mkmk` binary layout
