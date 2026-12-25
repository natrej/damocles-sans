# Damocles Sans — Plan Archive

Completed phases and milestones moved from `PLAN.md`.

---

## Baseline (Python v0.100)
Audited with `damocles-audit` across 4 weights (`Regular`, `Medium`, `SemiBold`, `Bold`):
- **20 FAIL**, **45 WARN** across family
- 329 glyphs (0 composite, 2 empty), 328 cmap codepoints, 198 legacy format-0 `kern` pairs
- No `GPOS`, `GSUB`, `GDEF`, `gasp`, or TrueType hinting (`fpgm`/`prep`/`cvt `)

---

## Phase 1 — Pure-Rust Font Builder Port (Parity) *(Completed 2026-12-25)*
Goal: reproduce the v0.100 `.ttf` family purely in Rust (`std`-only) with structural and visual parity to Python `build.py` before making design/spec fixes.

- [x] Build zero-dependency Rust auditor (`tools/font-audit`)
- [x] Create `AGENTS.md` and `PLAN.md`
- [x] Set up Cargo workspace (`Cargo.toml` covering `tools/font-audit` and `tools/font-builder`)
- [x] Port `metrics.rs` (design constants, `WeightSpec`, `WEIGHTS`, required codepoints, kerning)
- [x] Port `geometry.rs` (vector math, shapes, winding, exact cubic-to-quadratic `Cu2Qu` conversion)
- [x] Port glyph builders (`glyphs_upper.rs`, `glyphs_lower.rs`, `glyphs_digits.rs`, `glyphs_punct.rs`, `glyphs_diacritics.rs`, `glyphs_arrows.rs`)
- [x] Write `agl.rs` (AGL glyph naming for `post` v2.0)
- [x] Write `ttf_writer.rs` (SFNT serializer: `head`, `hhea`, `maxp`, `OS/2`, `hmtx`, `cmap` fmt 4, `loca`, `glyf`, `name`, `post` v2.0, `kern` fmt 0, checksums)
- [x] Verify parity against Python baseline using `damocles-audit --compare` (`glyphs=329/329`, `cmap=328/328`, `hmtx_diffs=0`, `contour_diffs=0`, `kern_match=true` across all 4 weights; exact `20 FAIL, 45 WARN` audit parity)

---

## Phase 2 — Pro-Grade Technical, OpenType & Outline Fixes (v0.200) *(Completed 2026-12-25)*
Result audited with `damocles-audit` across all 4 weights (`Regular`, `Medium`, `SemiBold`, `Bold`):
- **`0 FAIL`, `16 WARN`** across family (down from `20 FAIL, 45 WARN`), **`24 PASS`** per weight
- **`527` glyphs** (`165` composite, `3` empty), **`481` cmap codepoints**, **`4,820` kern pairs**, `74.2–74.3 KB`
- Valid `GDEF v1.0`, `GSUB v1.0 [case,frac,liga,tnum]`, `GPOS v1.0 [kern]` (class-based), `gasp v1 [(65535, 10)]`
- Zero compiler warnings under `cargo build --release --workspace`

- [x] Fix `hmtx.lsb != glyf.xMin` (now exact from final rounded integer `glyf` coordinates; `head.flags = 0x0003`)
- [x] Fix RIBBI naming on `Medium` and `SemiBold` (`nameID 1/2` + `nameID 16/17` aligned with `OS/2.fsSelection` & `head.macStyle`)
- [x] Replace polygonized `S`, `s`, `$` (218–222 straight pts → 45–49 smooth Bézier pts; zero duplicate pts)
- [x] Emit `GDEF`, `GSUB` (`case`, `frac`, `liga`, `tnum`), and class-based `GPOS` (`kern`) tables + expanded legacy `kern` fallback
- [x] Fix all missing quadratic on-curve extrema via analytic cubic derivative splitting
- [x] Set OpenType `OVERLAP_SIMPLE` (`0x40`) flag on overlapping simple glyphs
- [x] Convert 165 precomposed diacritics (Latin-1 + Latin Ext-A + Romanian) to TrueType composite glyphs with standalone marks & exact `maxp` composite metrics
- [x] Redesign `Þ` (U+00DE), `ß` (U+00DF, fused waist), `ð` (U+00F0), smooth Bézier tildes (`~`, `˜`, `ÃÑÕãñõ`), `§` (U+00A7), fused `Æ`/`æ` and `Œ`/`œ`
- [x] Eliminate all 32 duplicate arrow shapes in `U+2190..U+21FF` and duplicate punctuation (`U+2010`, `U+2011`, `U+201A`, `U+201B`, `U+201F`, `U+2024`)
- [x] Make `U+00AD` (soft hyphen) empty/invisible
- [x] Dynamic `OS/2.ulUnicodeRange` bits, `sFamilyClass = 0x0805`, `lineGap = 0` (`sTypoAscender=880`, `sTypoDescender=-280`)
- [x] Add `gasp` v1 table (`[(65535, 10)]` grayscale + symmetric smoothing)
- [x] Expand coverage: Latin Extended-A (`128/128`), Romanian (`ȘșȚț`), Western/UI symbols (`ŒœŸƒˆ˜‰‹›™−≠≤≥ﬁﬂẞ`), global currencies (`₹₽₩₺₴₫`), `dotlessi`/`dotlessj`
- [x] Add `zero.tf..nine.tf` tabular figures (`tnum`) and `*.case` shifted punctuation (`case`)
- [x] Add pure-Rust `--preview` scanline rasterizer and OTL feature tag validation to `damocles-audit`
- [x] Bump version to `0.200` and visually verify redesigned glyphs

---

## Phase 3 — Tooling, Specimens & Release (v0.200) *(Completed 2026-12-25)*
- [x] Build zero-dependency Rust PNG encoder (`png.rs`: Sub filter + fixed-Huffman LZ77 deflate + Adler-32/CRC-32)
- [x] Build 4×4 supersampled AA TrueType rasterizer (`raster.rs`: composites, `kern`, `tnum`, `liga`)
- [x] Regenerate all v0.200 specimens in pure Rust (`specimen.rs`): `specimen_hero.png` (112 KB), `specimen_sizes_kerning.png` (169 KB), `specimen_v0200_highlights.png` (105 KB), `specimen_glyph_map.png` (298 KB, 481 codepoints)
- [x] Visually verify all 4 specimen PNGs
- [x] Add `--strict` CI-gating mode to `damocles-audit` (passes with exit 0 across all 4 weights: `0 FAIL, 16 WARN, 96 PASS`)
- [x] Retire legacy Python scripts (`build.py`, `font/`, `tests/`, `requirements.txt`) and stray `tools/font-audit/Cargo.lock`
- [x] Update `README.md`, `AGENTS.md`, and `.gitignore`
- [x] Tag `v0.200` release


---

## Phase 4 — Reworked `8`, Hinting, Multi-Script, `mark`/`mkmk`, Italic, Variable Font & CI (v0.300) *(Completed 2026-12-25)*
Result audited with `damocles-audit --strict` across all 9 fonts (`4 Roman`, `4 Italic`, `1 Variable [wght]`):
- **`0 FAIL`, `28 WARN`, `225 PASS`** across family (`3 WARN, 25 PASS` per static font; `4 WARN, 25 PASS` on VF)
- **`780` glyphs** (`165` composite, `3` empty), **`734` cmap codepoints**, **`6,740` kern pairs**
- Coverage: `ASCII 95/95`, `Latin-1 96/96`, `Latin Ext-A 128/128`, `Romanian 4/4`, `Vietnamese-core 14/14` (+ full `U+1EA0..U+1EF9`, `Ơơ`/`Ưư`), `Greek 56/56` (+ monotonic accents & dialytika), `Cyrillic 64/64` (+ `Ёё`, `Єє`, `Іі`, `Її`, `Ґґ`)
- Valid `GDEF v1.0`, `GSUB v1.0 [case,frac,liga,tnum]`, `GPOS v1.0 [kern,mark,mkmk]`, hinting (`cvt `, `fpgm`, `prep` + per-glyph Y-axis instructions, `gasp = [(65535, 15)]` on static fonts), and VF `fvar`/`STAT`/`gvar` (`gvar compat 556/777`, `143.3 KB`)
- Zero compiler warnings under `RUSTFLAGS="-D warnings" cargo build --release --workspace`

- [x] Rework digit `'8'` (`glyphs_digits.rs`): single cubic outer contour + 2 CCW elliptical counters, optically thinned waist, exact `[-13..713]` overshoot, `0` overlaps (`52` pts)
- [x] Add TrueType hinting (`hinting.rs`): `cvt `, `fpgm` (`MDAP[1]` grid rounding), `prep`, per-glyph `MIAP[1]` + `IUP[Y]`, `gasp = [(65535, 15)]` on static fonts
- [x] Add `GPOS` `mark`/`mkmk` anchor tables, `GDEF` mark class 3, and zero-advance combining diacritics (`U+0300..U+0328`)
- [x] Expand scripts (`glyphs_scripts.rs`): Vietnamese (`14/14` core + `U+1EA0..U+1EF9`, `Ơơ`/`Ưư`), Greek (`56/56` + 20 monotonic accented/dialytika forms), Cyrillic (`64/64` + `Ёё`, `Єє`, `Іі`, `Її`, `Ґґ`)
- [x] Fix Greek lowercase `ζ` (`U+03B6`) and `ξ` (`U+03BE`) floating top bars caught during specimen inspection (tangent-matched bars, arcs, and descender hooks)
- [x] Add 4 geometric `10°` oblique Italic weights (`Italic`, `MediumItalic`, `SemiBoldItalic`, `BoldItalic`) with proper `post.italicAngle = -10.0`, `hhea.caretSlopeRise/Run`, `panose`, `macStyle`, and `fsSelection`; update `audit.rs` to skip upright sidebearing symmetry checks on slanted fonts
- [x] Add Variable Font builder (`variable.rs`): `DamoclesSans[wght].ttf` with `fvar`, `STAT`, and `gvar` (400–700, named instances 400/500/600/700; `gvar` skips point-incompatible glyphs cleanly at `556/777` until `Cu2Qu` subdivision is unified across masters)
- [x] Add GitHub Actions CI workflow (`.github/workflows/ci.yml`) running `cargo build --release --workspace`, `damocles-builder`, and `damocles-audit --strict`
- [x] Regenerate and visually inspect all 4 v0.300 specimens (`specimen_hero.png`, `specimen_sizes_kerning.png`, `specimen_v0300_highlights.png`, `specimen_glyph_map.png`), removing superseded `specimen_v0200_highlights.png`
- [x] Intentionally defer destructive curved-Bézier boolean union (overlapping contours carry `OVERLAP_SIMPLE` `0x40` to preserve variable font compatibility)

---

## Phase 5 — 100% Variable Font `gvar`, Digits `0–9` Polish, Paragraph Proofing & External Shaper Validation (v0.400) *(Completed 2026-12-25)*
- [x] Implement synchronized multi-master `Cu2Qu` (`contours_to_tt_glyphs_compatible` in `geometry.rs` + `sync_compatible_masters` in `main.rs`) achieving **`780/780` (100%) `gvar` compatibility** across all 4 Roman masters and `DamoclesSans[wght].ttf` (`16,030` exact points each)
- [x] Fix critical `gvar` `TupleVariationHeader.tupleIndex` bug (`0x2000 | 0x0002` `PRIVATE_POINT_NUMBERS`) caught by HarfBuzz/FontTools so variable weight interpolation (`400 → 550 → 700`) actually applies in real shapers (exact match to static Bold `eight adv = (558, 40)`)
- [x] Fix reproducible `head` Mac-1904 epoch timestamps (`3_881_030_400` = `2026-12-25T00:00:00Z`) eliminating all 20 FontTools timestamp warnings
- [x] Polish remaining digits `0` (sleek oval), `1` (6-pt single contour), `5` (single smooth non-overlapping contour, fixed neck thickness), and `6`/`9` (exact 180° rotational twins, ray-ellipse tangent spine, 0 overlaps) — all 10 digits (`0–9` + `.tf`) now have `0` overlaps (`420–431/780` total overlapping glyphs, down from `440–451`)
- [x] Add multi-script long-form paragraph proofing specimen (`specimen_paragraphs.png`, `2880×2160`) covering Latin, Italic, Greek, Cyrillic, Vietnamese, and `0–9` across weights
- [x] Add `U+031B` (combining horn), `U+040E` (`Ў`), and `U+045E` (`ў`) (`783` glyphs / `737` cmap) so Fontconfig natively detects both **Vietnamese (`vi`)** and **Belarusian (`be`)** alongside `el`, `ro`, `ru`, `uk`
- [x] Exempt `uni031B` from positive advance width check in `audit.rs`
- [x] Verify all 9 fonts with **HarfBuzz 8.3.0** (`kern`, `liga`, `frac`, `tnum`, `case`, `mark`, `mkmk`, VF `wght=400/550/700`), **FontTools 4.46.0** (19/19 tables, zero warnings), **`fc-validate` / `fc-query`** (`ALL 9 OK`), and `damocles-audit --strict` (`0 FAIL, 33 WARN, 225 PASS`)
