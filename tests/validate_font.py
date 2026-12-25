#!/usr/bin/env python3
"""Validate generated Damocles Sans TTF files for integrity, tables, and coverage."""

from __future__ import annotations

import math
import sys
from pathlib import Path

from fontTools.ttLib import TTFont

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

from font.metrics import WEIGHTS, required_codepoints  # noqa: E402

REQUIRED_TABLES = ["head", "hhea", "maxp", "OS/2", "hmtx", "cmap", "loca", "glyf", "name", "post", "kern"]


def validate_ttf(path: Path, expected_weight: int) -> list[str]:
    errors: list[str] = []
    if not path.exists():
        return [f"Missing file: {path}"]

    tt = TTFont(str(path))
    for tbl in REQUIRED_TABLES:
        if tbl not in tt:
            errors.append(f"{path.name}: missing table {tbl}")

    os2 = tt["OS/2"]
    if os2.usWeightClass != expected_weight:
        errors.append(f"{path.name}: OS/2 usWeightClass {os2.usWeightClass} != {expected_weight}")

    cmap = tt.getBestCmap() or {}
    req = required_codepoints()
    missing = [cp for cp in req if cp not in cmap]
    if missing:
        errors.append(f"{path.name}: missing {len(missing)} codepoints (first: {[hex(c) for c in missing[:10]]})")

    hmtx = tt["hmtx"].metrics
    glyf = tt["glyf"]
    for gname in tt.getGlyphOrder():
        adv, lsb = hmtx[gname]
        if adv <= 0:
            errors.append(f"{path.name}: glyph {gname} has non-positive advance width {adv}")
        g = glyf[gname]
        if g.numberOfContours > 0:
            coords = g.getCoordinates(glyf)[0]
            for x, y in coords:
                if math.isnan(x) or math.isnan(y) or math.isinf(x) or math.isinf(y):
                    errors.append(f"{path.name}: glyph {gname} has NaN/Inf coordinate")
                    break

    kern_count = sum(len(st.kernTable) for st in tt["kern"].kernTables)
    if kern_count < 80:
        errors.append(f"{path.name}: unexpectedly low kern pair count ({kern_count})")

    print(f"OK  {path.name:30s}  glyphs={len(tt.getGlyphOrder()):3d}  cmap={len(cmap):3d}  kern={kern_count:3d}  wt={os2.usWeightClass}")
    return errors


def main() -> int:
    all_errors: list[str] = []
    for spec in WEIGHTS:
        ttf = ROOT / "dist" / f"DamoclesSans-{spec.style}.ttf"
        all_errors.extend(validate_ttf(ttf, spec.us_weight_class))

    if all_errors:
        for e in all_errors:
            print("FAIL:", e, file=sys.stderr)
        return 1
    print("All font validations passed.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
