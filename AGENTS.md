# Agent Rules — Damocles Sans

Rules and conventions for all work in this repository.

## Language & Tooling
- **Rust-only from here on.** Write all new tooling, font builders, validators, auditors, renderers, and automation in Rust.
- Do **not** add new Python scripts or Python dependencies. Existing Python files (`build.py`, `font/*.py`, `tests/validate_font.py`) are kept only as historical v0.100 reference until the Rust pipeline fully replaces them.
- **Zero/minimal dependencies.** Prefer `std`-only Rust crates where practical so builds stay fast, reproducible, and offline-friendly. Only introduce external crates with clear justification.
- Workspace commands:
  - Build fonts: `cargo run --release -p damocles-builder`
  - Audit fonts: `cargo run --release -p damocles-audit`

## Quality & Verification
- Every change that modifies generated `.ttf` output must be verified with `damocles-audit` against all 4 weights (`Regular`, `Medium`, `SemiBold`, `Bold`).
- Treat `FAIL` findings in `damocles-audit` as blockers once fixed (no regressions).
- Keep all Rust crates warning-free under `cargo build --release`.
- Never fabricate metrics or claim visual parity without checking actual glyph/table outputs.

## Typography & Engineering Standards
- Preserve the core design identity: geometric sans-serif, `1000 UPM`, `capHeight = 700`, `xHeight = 500`, `ascender = 780`, `descender = -220`, optical overshoot (`±13` caps / `±10` lowercase), optical horizontal/diagonal thinning.
- Maintain TrueType winding rules: outer contours **clockwise** (negative signed area in Y-up coords), holes **counter-clockwise** (positive signed area).
- Keep `hmtx.lsb == glyf.xMin` computed from the **final rounded integer TrueType coordinates**, never from pre-quantization floating-point sampling.
- Follow RIBBI naming for legacy `nameID 1/2` (`Regular`/`Bold`/`Italic`/`Bold Italic`) alongside `nameID 16/17` typographic family/subfamily names, matching `OS/2.fsSelection` and `head.macStyle`.
- Prefer real Bézier curves with on-curve extrema over densely flattened polylines.
- Prefer composite glyphs for precomposed diacritics once outlines are finalized.
- Keep commits focused and separate structural ports (parity) from visual/technical fixes.

## Git & Documentation
- Keep `PLAN.md` updated as phases and checklist items progress.
- Do not commit `target/` or temporary scratch outputs (keep `.gitignore` updated).
- Do not alter or delete `LICENSE` (SIL OFL 1.1) or licensing metadata (`OS/2.fsType = 0`, `nameID 13/14`).
