"""Parametric design metrics, weight specifications, ranges, and kerning for Damocles Sans."""

from dataclasses import dataclass
from typing import Dict, List, Tuple

UPM = 1000
CAP_HEIGHT = 700
X_HEIGHT = 500
ASCENDER = 780
DESCENDER = -220
TYPO_ASCENDER = 780
TYPO_DESCENDER = -220
TYPO_LINE_GAP = 160
OVERSHOOT = 13
SMALL_OVERSHOOT = 10

FAMILY_NAME = "Damocles Sans"
VENDOR_ID = "DMCL"
VERSION = "0.100"
COPYRIGHT = "Copyright (c) 2026 Damocles Sans Authors. Licensed under SIL OFL 1.1."
DESIGNER = "Damocles Sans Authors"
REPO_URL = "https://github.com/natrej/damocles-sans"
LICENSE_URL = "https://openfontlicense.org"


@dataclass(frozen=True)
class WeightSpec:
    style: str
    us_weight_class: int
    stem: float        # vertical stroke width (uppercase)
    hbar: float        # horizontal stroke width (uppercase, optically thinner)
    diag: float        # diagonal stroke width (uppercase)
    l_stem: float      # vertical stroke width (lowercase)
    l_hbar: float      # horizontal stroke width (lowercase)
    l_diag: float      # diagonal stroke width (lowercase)
    sb_scale: float    # subtle tracking multiplier for sidebearings


WEIGHTS: List[WeightSpec] = [
    WeightSpec(
        style="Regular",
        us_weight_class=400,
        stem=62.0, hbar=54.0, diag=58.0,
        l_stem=58.0, l_hbar=50.0, l_diag=54.0,
        sb_scale=1.00,
    ),
    WeightSpec(
        style="Medium",
        us_weight_class=500,
        stem=78.0, hbar=67.0, diag=73.0,
        l_stem=72.0, l_hbar=61.0, l_diag=67.0,
        sb_scale=0.96,
    ),
    WeightSpec(
        style="SemiBold",
        us_weight_class=600,
        stem=96.0, hbar=82.0, diag=90.0,
        l_stem=88.0, l_hbar=74.0, l_diag=82.0,
        sb_scale=0.92,
    ),
    WeightSpec(
        style="Bold",
        us_weight_class=700,
        stem=116.0, hbar=98.0, diag=108.0,
        l_stem=106.0, l_hbar=88.0, l_diag=98.0,
        sb_scale=0.88,
    ),
]


def required_codepoints() -> List[int]:
    """Printable codepoints covering DAMOCLES kUiGlyphRanges:
    0x0020..0x007E (ASCII), 0x00A0..0x00FF (Latin-1 Supplement),
    0x2010..0x2027 (general punctuation), 0x2190..0x21FF (arrows).
    """
    cps: List[int] = []
    cps.extend(range(0x0020, 0x007F))
    cps.extend(range(0x00A0, 0x0100))
    cps.extend(range(0x2010, 0x2028))
    cps.append(0x20AC)  # Euro sign
    cps.extend(range(0x2190, 0x2200))
    return cps


# Base kerning pairs in UPM units (scaled slightly less tightly for Bold)
KERNING_PAIRS: Dict[Tuple[str, str], int] = {
    # Uppercase pairs
    ("A", "V"): -62, ("A", "W"): -46, ("A", "T"): -62, ("A", "Y"): -66,
    ("A", "O"): -18, ("A", "C"): -18, ("A", "G"): -18, ("A", "Q"): -18,
    ("A", "U"): -14, ("A", "J"): -12, ("A", "v"): -24, ("A", "w"): -18,
    ("A", "y"): -22, ("A", "t"): -10, ("A", "o"): -10,
    ("F", "A"): -58, ("F", "O"): -16, ("F", "a"): -24, ("F", "e"): -20,
    ("F", "o"): -22, ("F", "r"): -14, ("F", "u"): -14, ("F", "."): -75,
    ("F", ","): -75,
    ("K", "O"): -24, ("K", "C"): -22, ("K", "G"): -22, ("K", "o"): -18,
    ("K", "e"): -16, ("K", "u"): -14, ("K", "y"): -20,
    ("L", "T"): -68, ("L", "V"): -66, ("L", "W"): -52, ("L", "Y"): -74,
    ("L", "O"): -20, ("L", "C"): -20, ("L", "G"): -18, ("L", "Q"): -20,
    ("L", "v"): -26, ("L", "w"): -20, ("L", "y"): -26, ("L", "'"): -65,
    ("L", '"'): -60,
    ("O", "A"): -18, ("O", "T"): -20, ("O", "V"): -26, ("O", "W"): -18,
    ("O", "X"): -18, ("O", "Y"): -26, ("O", "."): -42, ("O", ","): -42,
    ("P", "A"): -62, ("P", "O"): -12, ("P", "."): -80, ("P", ","): -80,
    ("P", "a"): -16, ("P", "e"): -14, ("P", "o"): -14,
    ("Q", "U"): -12,
    ("R", "O"): -10, ("R", "T"): -18, ("R", "V"): -20, ("R", "W"): -14,
    ("R", "Y"): -24, ("R", "A"): -8,
    ("T", "A"): -62, ("T", "O"): -22, ("T", "C"): -20, ("T", "G"): -18,
    ("T", "Q"): -22, ("T", "a"): -54, ("T", "c"): -48, ("T", "e"): -50,
    ("T", "o"): -52, ("T", "r"): -44, ("T", "s"): -44, ("T", "u"): -42,
    ("T", "w"): -38, ("T", "y"): -38, ("T", "."): -68, ("T", ","): -68,
    ("T", "-"): -48, ("T", ":"): -36, ("T", ";"): -36,
    ("V", "A"): -64, ("V", "O"): -28, ("V", "C"): -26, ("V", "G"): -24,
    ("V", "Q"): -28, ("V", "a"): -46, ("V", "e"): -42, ("V", "o"): -44,
    ("V", "u"): -34, ("V", "r"): -36, ("V", "i"): -16, ("V", "."): -68,
    ("V", ","): -68, ("V", "-"): -36,
    ("W", "A"): -48, ("W", "O"): -18, ("W", "C"): -16, ("W", "G"): -16,
    ("W", "a"): -34, ("W", "e"): -30, ("W", "o"): -32, ("W", "u"): -24,
    ("W", "r"): -26, ("W", "."): -52, ("W", ","): -52,
    ("X", "O"): -18, ("X", "C"): -16, ("X", "e"): -14, ("X", "o"): -16,
    ("Y", "A"): -68, ("Y", "O"): -28, ("Y", "C"): -26, ("Y", "G"): -26,
    ("Y", "a"): -54, ("Y", "e"): -52, ("Y", "o"): -54, ("Y", "u"): -46,
    ("Y", "r"): -42, ("Y", "."): -74, ("Y", ","): -74, ("Y", "-"): -44,
    ("D", "A"): -18, ("D", "V"): -22, ("D", "W"): -16, ("D", "Y"): -26,
    ("D", "T"): -18, ("D", "."): -42, ("D", ","): -42,
    ("C", "O"): -10, ("C", "G"): -10, ("C", "Q"): -10,
    ("M", "O"): -8, ("O", "C"): -10,
    # Lowercase pairs
    ("f", "o"): -14, ("f", "e"): -12, ("f", "a"): -12, ("f", "."): -34,
    ("f", ","): -34,
    ("r", "a"): -18, ("r", "c"): -14, ("r", "e"): -14, ("r", "o"): -16,
    ("r", "."): -52, ("r", ","): -52,
    ("v", "a"): -20, ("v", "e"): -16, ("v", "o"): -18, ("v", "."): -48,
    ("v", ","): -48,
    ("w", "a"): -14, ("w", "e"): -12, ("w", "o"): -14, ("w", "."): -36,
    ("w", ","): -36,
    ("y", "a"): -18, ("y", "e"): -14, ("y", "o"): -16, ("y", "."): -48,
    ("y", ","): -48,
    ("o", "v"): -16, ("o", "w"): -12, ("o", "y"): -14, ("o", "x"): -14,
    ("e", "v"): -14, ("e", "w"): -10, ("e", "y"): -12, ("e", "x"): -12,
    ("c", "o"): -8, ("c", "e"): -8,
    ("k", "o"): -14, ("k", "e"): -12,
    ("t", "o"): -10, ("t", "e"): -10, ("t", "a"): -8,
    # Digit pairs
    ("1", "1"): -22, ("7", "4"): -32, ("7", "."): -52, ("7", ","): -52,
    ("4", "7"): -12,
    # Punctuation
    (".", "T"): -62, (".", "V"): -62, (".", "W"): -46, (".", "Y"): -68,
    (",", "T"): -62, (",", "V"): -62, (",", "W"): -46, (",", "Y"): -68,
    ('"', "A"): -58, ("'", "A"): -58,
    ("-", "T"): -44, ("-", "V"): -34, ("-", "Y"): -42, ("-", "A"): -24,
}


def scaled_kerning(spec: WeightSpec) -> Dict[Tuple[str, str], int]:
    """Scale base kerning conservatively for heavier weights."""
    factor = {400: 1.0, 500: 0.96, 600: 0.92, 700: 0.86}.get(spec.us_weight_class, 1.0)
    return {pair: int(round(val * factor)) for pair, val in KERNING_PAIRS.items()}
