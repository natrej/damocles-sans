# Damocles Sans

A parametric, from-scratch geometric sans-serif typeface licensed under **SIL Open Font License 1.1**, built and audited with a **pure, zero-dependency Rust pipeline**, originally crafted for the [DAMOCLES](https://github.com/natrej/damocles) geopolitical strategy game.

![Damocles Sans Specimen](dist/specimens/specimen_v0400_hero.png)

## Design & Features (v0.400)
- **Grid:** `1000 UPM`, `capHeight = 700`, `xHeight = 500`, `ascender = 780`, `descender = -220`, `lineGap = 0` (`sTypoAscender = 880`, `sTypoDescender = -280`)
- **Geometry:** Circular bowls with optical overshoot (`±13` caps / `±10` lowercase), sharp apexes (`A`, `M`, `N`, `V`, `W`), straight vertical outer legs on `M`, single-story geometric `a` and `g`, smooth cubic Bézier `S`/`s`/`$` and tildes, **all 10 digits (`0–9` + `.tf`) as clean non-overlapping single-outer contours** (exact `180°` rotational `6`/`9` twins, tangent-matched `2`, sculpted `3`/`5`/`8`, sharp-apex `4`, step-free `7`), tangent-matched Greek `ζ`/`ξ`, analytic on-curve extrema, optical horizontal/diagonal thinning, and **165 TrueType composite glyphs**
- **Weights & Styles (9 fonts):**
  - Roman: `Regular` (400), `Medium` (500), `SemiBold` (600), `Bold` (700)
  - Italic (10° geometric oblique): `Italic`, `MediumItalic`, `SemiBoldItalic`, `BoldItalic`
  - Variable Font: `DamoclesSans[wght].ttf` (`fvar`, `STAT`, `gvar`, `wght` 400–700 with named instances; **`780/780` (100%) `gvar` compatibility**, live-verified in HarfBuzz 8.3 & FontTools 4.46)
- **Coverage (`783` glyphs / `737` cmap codepoints):** Basic Latin (`95/95`), Latin-1 Supplement (`96/96`), full **Latin Extended-A (`128/128`)**, Romanian (`4/4`), **Vietnamese (`14/14` core + full `U+1EA0..U+1EF9`, `Ơơ`/`Ưư`, `U+031B` horn)**, **Greek (`56/56` + monotonic accents & dialytika)**, **Cyrillic (`64/64` + `Ёё`, `Єє`, `Іі`, `Її`, `Ўў`, `Ґґ`)**, combining diacritics (`U+0300..U+0328`), General Punctuation (`U+2010..U+2027`), UI & math symbols (`ŒœŸƒˆ˜‰‹›™−≠≤≥ﬁﬂẞ`), global currencies (`€ £ ¥ ₹ ₽ ₩ ₺ ₴ ₫`), and all 112 unique Arrows (`U+2190..U+21FF`)
- **OpenType Layout & Hinting:** `GDEF v1.0` (with mark class 3), `GSUB v1.0` (`case`, `frac`, `liga`, `tnum`), `GPOS v1.0` (`kern`, `mark`, `mkmk`), legacy format-0 `kern` fallback (`6,740` pairs), TrueType hinting (`cvt `, `fpgm`, `prep`, per-glyph Y-axis instructions) + `gasp = [(65535, 15)]` on static fonts

## Build, Audit & Specimens (Pure Rust, Zero External Dependencies)

```bash
# Build all 9 fonts (4 Roman + 4 Italic + 1 Variable) into dist/
cargo run --release -p damocles-builder

# Audit all 9 fonts (exit non-zero on any FAIL with --strict)
cargo run --release -p damocles-audit -- --strict dist/*.ttf

# Render 2x HiDPI PNG specimens into dist/specimens/ (4x4 supersampled AA; pass --scale N to override)
cargo run --release -p damocles-audit -- --specimens dist
```

Additional `damocles-audit` modes:
- `--compare <a.ttf> <b.ttf>` — semantic parity diff (cmap, `hmtx`, contours, bboxes, `kern`)
- `--preview <font.ttf> <chars>` — terminal Unicode half-block glyph rasterizer

Outputs are written to `dist/`:
- `DamoclesSans-{Regular,Medium,SemiBold,Bold}.ttf`
- `DamoclesSans-{Italic,MediumItalic,SemiBoldItalic,BoldItalic}.ttf`
- `DamoclesSans[wght].ttf`
- `specimens/specimen_v0400_hero.png`
- `specimens/specimen_v0400_sizes_kerning.png`
- `specimens/specimen_v0400_highlights.png`
- `specimens/specimen_v0400_glyph_map.png`
- `specimens/specimen_v0400_paragraphs.png`

CI runs automatically on push and pull request via [`.github/workflows/ci.yml`](.github/workflows/ci.yml) (`cargo build --release --workspace`, `damocles-builder`, `damocles-audit --strict`).

## License
[SIL Open Font License 1.1](LICENSE).
