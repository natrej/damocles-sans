# Damocles Sans

A geometric sans-serif typeface (`v0.400`) built from scratch with a **pure, zero-dependency Rust pipeline**. Originally created for [DAMOCLES](https://github.com/natrej/damocles), licensed under **SIL Open Font License 1.1**.

![Damocles Sans Specimen](dist/specimens/specimen_v0400_hero.png)

## Family (9 Fonts)
- **Roman:** `Regular` (400), `Medium` (500), `SemiBold` (600), `Bold` (700)
- **Italic (10° oblique):** `Italic`, `MediumItalic`, `SemiBoldItalic`, `BoldItalic`
- **Variable:** `DamoclesSans[wght].ttf` (`wght` 400–700 with named instances)

## Highlights
- **Metrics:** `1000 UPM`, `capHeight = 700`, `xHeight = 500`, `ascender = 780`, `descender = -220`, optical overshoot (`±13` caps / `±10` lowercase)
- **Outlines:** True Bézier curves with on-curve extrema, **165** composite diacritics, and **non-overlapping single-outer digits (`0–9` + `.tf`)**
- **Coverage (`783` glyphs / `737` codepoints):** Latin (Basic, Latin-1, Ext-A, Romanian), Vietnamese (full `U+1EA0..U+1EF9`, `Ơơ`/`Ưư`, `U+031B`), Greek (`56/56` + monotonic accents), Cyrillic (`64/64` + `Ёё Єє Іі Її Ўў Ґґ`), combining marks (`U+0300..U+0328`), currencies, math symbols, and 112 distinct arrows
- **OpenType Layout:** `GDEF`, `GSUB` (`case`, `frac`, `liga`, `tnum`), `GPOS` (`kern`, `mark`, `mkmk`), plus `6,740` legacy `kern` fallback pairs
- **Hinting:** `cvt `, `fpgm`, `prep`, per-glyph Y-axis instructions, and `gasp = [(65535, 15)]` on static fonts

## Qualifications & Validation
Production-ready for games, apps, and web UI, verified both internally and externally:
- **Zero-error CI audit:** `damocles-audit --strict` passes with **`0 FAIL`** (`225 PASS`, `33 WARN`) across all 9 fonts via [`.github/workflows/ci.yml`](.github/workflows/ci.yml)
- **100% variable font compatibility:** `780/780` `gvar` point-compatible glyphs across `Regular` → `Bold`, with `PRIVATE_POINT_NUMBERS` enabled
- **HarfBuzz 8.3:** Verified shaping for `kern`, `liga`, `frac`, `tnum`, `case`, `mark`, `mkmk`, and live `wght` interpolation (`400 → 550 → 700`)
- **FontTools 4.46:** All 19 SFNT tables across all 9 fonts parse with zero warnings
- **Fontconfig:** `fc-validate` passes on all 9 fonts; natively recognized for **`be`, `el`, `ro`, `ru`, `uk`, `vi`** plus 130+ Latin languages
- **Embedding & licensing:** `OS/2.fsType = 0` (installable embedding, SIL OFL 1.1) and strict RIBBI naming (`nameID 1/2/16/17`)

**Current scope / known limitations:** Italics are `10°` geometric obliques (not drawn true italics), hinting is zone-level rather than hand-tuned ClearType stem deltas, and overlapping contours remain on non-digit glyphs (`OVERLAP_SIMPLE` set) to preserve `gvar` interpolation compatibility.

## Specimens
- [Hero](dist/specimens/specimen_v0400_hero.png)
- [Size Ramp, Kerning & Features](dist/specimens/specimen_v0400_sizes_kerning.png)
- [Highlights (Digits, Scripts & Arrows)](dist/specimens/specimen_v0400_highlights.png)
- [Multi-Script Paragraphs](dist/specimens/specimen_v0400_paragraphs.png)
- [Complete Glyph Map](dist/specimens/specimen_v0400_glyph_map.png)

## Build & Audit
Requires only the Rust toolchain (no external crate dependencies):

```bash
# Build all 9 fonts into dist/
cargo run --release -p damocles-builder

# Audit all 9 fonts (non-zero exit on FAIL)
cargo run --release -p damocles-audit -- --strict dist/*.ttf

# Render 2x HiDPI PNG specimens (add --scale N to override)
cargo run --release -p damocles-audit -- --specimens dist
```

## License
[SIL Open Font License 1.1](LICENSE).
