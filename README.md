# Damocles Sans

A parametric, from-scratch geometric sans-serif typeface licensed under **SIL Open Font License 1.1**, originally crafted for the [DAMOCLES](https://github.com/natrej/damocles) geopolitical strategy game.

![Damocles Sans Specimen](dist/specimens/specimen_hero.png)

## Design
- **Grid:** `1000 UPM`, `capHeight = 700`, `xHeight = 500`, `ascender = 780`, `descender = -220`
- **Geometry:** Circular bowls (`O`, `C`, `G`, `Q`, `a`, `b`, `d`, `g`, `o`, `p`, `q`) with optical overshoot (`±13` caps / `±10` lowercase), sharp apexes (`A`, `M`, `N`, `V`, `W`), straight vertical outer legs on `M`, single-story geometric `a` and `g`, and optical thinning on horizontal (~85–88%) and diagonal (~93%) strokes.
- **Weights:** `Regular` (400), `Medium` (500), `SemiBold` (600), `Bold` (700)
- **Coverage:** Full Basic Latin + Latin-1 Supplement (`U+0020..U+007E`, `U+00A0..U+00FF`), General Punctuation (`U+2010..U+2027`), Euro (`U+20AC`), and Arrows (`U+2190..U+21FF`) — 328 printable codepoints total, plus format-0 `kern` pairs.

## Build & Validate

```bash
python3 -m venv .venv
.venv/bin/pip install -r requirements.txt
.venv/bin/python3 build.py
.venv/bin/python3 tests/validate_font.py
```

Outputs are written to `dist/`:
- `DamoclesSans-Regular.ttf`
- `DamoclesSans-Medium.ttf`
- `DamoclesSans-SemiBold.ttf`
- `DamoclesSans-Bold.ttf`
- `specimens/specimen_hero.png`
- `specimens/specimen_sizes_kerning.png`
- `specimens/specimen_glyph_map.png`

## License
[SIL Open Font License 1.1](LICENSE).
