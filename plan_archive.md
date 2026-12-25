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

