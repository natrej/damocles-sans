# Damocles Sans

A parametric, from-scratch geometric sans-serif typeface licensed under **SIL Open Font License 1.1**, built and audited with a **pure, zero-dependency Rust pipeline**, originally crafted for the [DAMOCLES](https://github.com/natrej/damocles) geopolitical strategy game.

![Damocles Sans Specimen](dist/specimens/specimen_hero.png)

## Design & Features (v0.200)
- **Grid:** `1000 UPM`, `capHeight = 700`, `xHeight = 500`, `ascender = 780`, `descender = -220`, `lineGap = 0` (`sTypoAscender = 880`, `sTypoDescender = -280`)
- **Geometry:** Circular bowls with optical overshoot (`±13` caps / `±10` lowercase), sharp apexes (`A`, `M`, `N`, `V`, `W`), straight vertical outer legs on `M`, single-story geometric `a` and `g`, smooth cubic Bézier `S`/`s`/`$` and tildes, analytic on-curve extrema, optical horizontal/diagonal thinning, and **165 TrueType composite glyphs**
- **Weights:** `Regular` (400), `Medium` (500), `SemiBold` (600), `Bold` (700) — strict RIBBI naming (`nameID 1/2` + `16/17`)
- **Coverage (`527` glyphs / `481` cmap codepoints):** Basic Latin, Latin-1 Supplement, full **Latin Extended-A (`128/128`)**, Romanian (`ȘșȚț`), General Punctuation (`U+2010..U+2027`), UI & math symbols (`ŒœŸƒˆ˜‰‹›™−≠≤≥ﬁﬂẞ`), global currencies (`€ £ ¥ ₹ ₽ ₩ ₺ ₴ ₫`), and all 112 unique Arrows (`U+2190..U+21FF`)
- **OpenType Layout:** `GDEF v1.0`, `GSUB v1.0` (`case`, `frac`, `liga`, `tnum` tabular figures), class-based `GPOS v1.0` (`kern`), legacy format-0 `kern` fallback (`4,820` pairs), and `gasp v1`

## Build, Audit & Specimens (Pure Rust, Zero External Dependencies)

```bash
# Build all 4 TTF weights into dist/
cargo run --release -p damocles-builder

# Audit all 4 weights (exit non-zero on any FAIL with --strict)
cargo run --release -p damocles-audit -- --strict

# Render PNG specimens into dist/specimens/ (4x4 supersampled AA)
cargo run --release -p damocles-audit -- --specimens dist
```

Additional `damocles-audit` modes:
- `--compare <a.ttf> <b.ttf>` — semantic parity diff (cmap, `hmtx`, contours, bboxes, `kern`)
- `--preview <font.ttf> <chars>` — terminal Unicode half-block glyph rasterizer

Outputs are written to `dist/`:
- `DamoclesSans-Regular.ttf`
- `DamoclesSans-Medium.ttf`
- `DamoclesSans-SemiBold.ttf`
- `DamoclesSans-Bold.ttf`
- `specimens/specimen_hero.png`
- `specimens/specimen_sizes_kerning.png`
- `specimens/specimen_v0200_highlights.png`
- `specimens/specimen_glyph_map.png`

## License
[SIL Open Font License 1.1](LICENSE).
