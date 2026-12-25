#!/usr/bin/env python3
"""Build Damocles Sans TTF fonts (Regular, Medium, SemiBold, Bold) and PNG specimens."""

from __future__ import annotations

from pathlib import Path
from typing import Dict, Tuple

from fontTools.agl import UV2AGL
from fontTools.fontBuilder import FontBuilder
from fontTools.ttLib import newTable
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0
from PIL import Image, ImageDraw, ImageFont

from font.geometry import GlyphContours, contours_to_tt_glyph, glyph_bbox, rect
from font.glyphs_arrows import build_arrows
from font.glyphs_diacritics import build_diacritics
from font.glyphs_digits import build_digits
from font.glyphs_lower import build_lower
from font.glyphs_punct import build_punct
from font.glyphs_upper import build_upper
from font.metrics import (
    ASCENDER,
    CAP_HEIGHT,
    COPYRIGHT,
    DESCENDER,
    DESIGNER,
    FAMILY_NAME,
    LICENSE_URL,
    REPO_URL,
    TYPO_ASCENDER,
    TYPO_DESCENDER,
    TYPO_LINE_GAP,
    UPM,
    VENDOR_ID,
    VERSION,
    WEIGHTS,
    X_HEIGHT,
    WeightSpec,
    required_codepoints,
    scaled_kerning,
)

ROOT = Path(__file__).resolve().parent
DIST = ROOT / "dist"
SPECIMENS = DIST / "specimens"


def glyph_name_for_cp(cp: int) -> str:
    if cp == 0x0020:
        return "space"
    if cp in UV2AGL:
        return UV2AGL[cp]
    if cp <= 0xFFFF:
        return f"uni{cp:04X}"
    return f"u{cp:05X}"


def build_weight(spec: WeightSpec) -> Path:
    upper = build_upper(spec)
    lower = build_lower(spec)
    digits = build_digits(spec)
    punct = build_punct(spec, upper, lower, digits)
    diac = build_diacritics(spec, upper, lower)
    arrows = build_arrows(spec)

    cp_map: Dict[int, Tuple[GlyphContours, int]] = {}
    for ch, gd in upper.items():
        cp_map[ord(ch)] = gd
    for ch, gd in lower.items():
        cp_map[ord(ch)] = gd
    for ch, gd in digits.items():
        cp_map[ord(ch)] = gd
    cp_map.update(punct)
    cp_map.update(diac)
    cp_map.update(arrows)

    glyph_order = [".notdef"]
    cmap: Dict[int, str] = {}
    glyphs = {}
    metrics: Dict[str, Tuple[int, int]] = {}

    # Crisp empty-frame .notdef box
    nd_w = 500
    nd_t = 52
    nd_contours = [
        rect(60, 0, nd_w - 60, CAP_HEIGHT, hole=False),
        rect(60 + nd_t, nd_t, nd_w - 60 - nd_t, CAP_HEIGHT - nd_t, hole=True),
    ]
    glyphs[".notdef"] = contours_to_tt_glyph(nd_contours)
    metrics[".notdef"] = (nd_w, 60)

    seen_names = {".notdef"}
    for cp in sorted(cp_map.keys()):
        gname = glyph_name_for_cp(cp)
        if gname in seen_names:
            gname = f"uni{cp:04X}"
        seen_names.add(gname)
        contours, adv = cp_map[cp]
        glyph_order.append(gname)
        cmap[cp] = gname
        glyphs[gname] = contours_to_tt_glyph(contours)
        bb = glyph_bbox(contours)
        lsb = int(round(bb[0])) if bb else 0
        metrics[gname] = (max(1, int(adv)), lsb)

    ps_family = FAMILY_NAME.replace(" ", "")
    ps_name = f"{ps_family}-{spec.style}"
    full_name = f"{FAMILY_NAME} {spec.style}"
    is_bold = spec.us_weight_class >= 700
    rib_style = "Bold" if is_bold else "Regular"

    fb = FontBuilder(UPM, isTTF=True)
    fb.setupGlyphOrder(glyph_order)
    fb.setupCharacterMap(cmap)
    fb.setupGlyf(glyphs)
    fb.setupHorizontalMetrics(metrics)
    fb.setupHorizontalHeader(ascent=ASCENDER, descent=DESCENDER, lineGap=TYPO_LINE_GAP)
    fb.setupNameTable({
        "copyright": COPYRIGHT,
        "familyName": FAMILY_NAME,
        "styleName": spec.style,
        "uniqueFontIdentifier": f"{VERSION};{VENDOR_ID};{ps_name}",
        "fullName": full_name,
        "version": f"Version {VERSION}",
        "psName": ps_name,
        "designer": DESIGNER,
        "designerURL": REPO_URL,
        "manufacturer": DESIGNER,
        "vendorURL": REPO_URL,
        "licenseDescription": "SIL Open Font License, Version 1.1",
        "licenseInfoURL": LICENSE_URL,
        "typographicFamily": FAMILY_NAME,
        "typographicSubfamily": spec.style,
    })

    # Calculate true winAscent / winDescent across all glyphs
    win_asc = ASCENDER
    win_desc = abs(DESCENDER)
    for gname, gobj in glyphs.items():
        if hasattr(gobj, "yMax") and gobj.yMax is not None:
            win_asc = max(win_asc, int(gobj.yMax))
        if hasattr(gobj, "yMin") and gobj.yMin is not None:
            win_desc = max(win_desc, int(-gobj.yMin))

    fb.setupOS2(
        version=4,
        sTypoAscender=TYPO_ASCENDER,
        sTypoDescender=TYPO_DESCENDER,
        sTypoLineGap=TYPO_LINE_GAP,
        usWinAscent=win_asc,
        usWinDescent=win_desc,
        sxHeight=X_HEIGHT,
        sCapHeight=CAP_HEIGHT,
        usWeightClass=spec.us_weight_class,
        achVendID=VENDOR_ID,
        fsType=0,
        fsSelection=(0x20 if is_bold else 0x40) | 0x80,  # USE_TYPO_METRICS
        panose={
            "bFamilyType": 2,
            "bSerifStyle": 11,
            "bWeight": 5 + (spec.us_weight_class - 400) // 100,
            "bProportion": 3,
            "bContrast": 2,
            "bStrokeVariation": 2,
            "bArmStyle": 5,
            "bLetterForm": 2,
            "bMidline": 2,
            "bXHeight": 3,
        },
    )
    fb.setupPost(italicAngle=0, underlinePosition=-110, underlineThickness=max(42, int(round(spec.hbar * 0.72))))
    fb.font["head"].macStyle = 1 if is_bold else 0
    fb.font["head"].fontRevision = float(VERSION)

    # Legacy format-0 kern table (universally read by FreeType, ImGui/stb_truetype, CoreText, DirectWrite)
    kern_pairs = {}
    for (a, b), val in scaled_kerning(spec).items():
        ga = cmap.get(ord(a))
        gb = cmap.get(ord(b))
        if ga and gb and val != 0:
            kern_pairs[(ga, gb)] = val
    kern = newTable("kern")
    kern.version = 0
    sub = KernTable_format_0()
    sub.version = 0
    sub.coverage = 1  # horizontal kerning values
    sub.kernTable = kern_pairs
    kern.kernTables = [sub]
    fb.font["kern"] = kern

    DIST.mkdir(parents=True, exist_ok=True)
    out_path = DIST / f"{ps_name}.ttf"
    fb.font.save(str(out_path))
    print(f"Built {out_path.name}  ({len(glyph_order)} glyphs, {len(kern_pairs)} kern pairs, {out_path.stat().st_size / 1024:.1f} KB)")
    return out_path


def _draw_tracked(draw: ImageDraw.ImageDraw, xy: Tuple[float, float], text: str, font: ImageFont.FreeTypeFont, tracking: float, fill):
    x, y = xy
    for ch in text:
        draw.text((x, y), ch, font=font, fill=fill)
        x += font.getlength(ch) + tracking


def render_specimens(built: Dict[str, Path]) -> None:
    SPECIMENS.mkdir(parents=True, exist_ok=True)

    # 1. Hero dark specimen matching DAMOCLES brand feel
    img = Image.new("RGB", (1440, 920), (8, 12, 18))
    d = ImageDraw.Draw(img)
    d.line([(64, 72), (1376, 72)], fill=(36, 52, 72), width=1)
    d.line([(64, 72), (240, 72)], fill=(120, 190, 235), width=2)
    f_lbl = ImageFont.truetype(str(built["Regular"]), 15)
    _draw_tracked(d, (64, 42), "DAMOCLES SANS  //  PARAMETRIC GEOMETRIC SANS  //  SIL OFL 1.1  //  V0.100", f_lbl, 2.2, (130, 175, 210))

    y = 112
    for style in ("Regular", "Medium", "SemiBold", "Bold"):
        f_title = ImageFont.truetype(str(built[style]), 78)
        f_tag = ImageFont.truetype(str(built["Regular"]), 14)
        _draw_tracked(d, (64, y + 32), f"{style.upper()}", f_tag, 2.0, (110, 130, 152))
        _draw_tracked(d, (230, y), "DAMOCLES", f_title, 18.0, (238, 245, 252))
        d.line([(64, y + 114), (1376, y + 114)], fill=(22, 32, 46), width=1)
        y += 132

    f_sub = ImageFont.truetype(str(built["Medium"]), 36)
    d.text((64, y + 26), "2039: Fracture — The quick brown fox jumps over the lazy dog.", font=f_sub, fill=(215, 228, 242))
    f_num = ImageFont.truetype(str(built["SemiBold"]), 32)
    d.text((64, y + 92), "DEFCON 5 → 4 → 3 → 2 → 1   |   0123456789   |   € £ ¥ % ± × ÷", font=f_num, fill=(225, 176, 98))
    f_lc = ImageFont.truetype(str(built["Regular"]), 28)
    d.text((64, y + 150), "ABCDEFGHIJKLMNOPQRSTUVWXYZ  abcdefghijklmnopqrstuvwxyz", font=f_lc, fill=(165, 184, 205))
    img.save(SPECIMENS / "specimen_hero.png", optimize=True)

    # 2. Size ramp & kerning check
    img2 = Image.new("RGB", (1440, 860), (246, 248, 250))
    d2 = ImageDraw.Draw(img2)
    f_hdr = ImageFont.truetype(str(built["SemiBold"]), 18)
    d2.text((56, 32), "Damocles Sans — Size Ramp (Medium) & Kerning Check (SemiBold)", font=f_hdr, fill=(22, 30, 42))
    d2.line([(56, 64), (1384, 64)], fill=(210, 218, 228), width=1)

    yy = 88
    sample = "DAMOCLES Orbital Command — Global Deterrence & Diplomacy  0123456789  ←↑→↓"
    for px in (12, 14, 16, 20, 30, 48):
        f_px = ImageFont.truetype(str(built["Medium"]), px)
        f_lab = ImageFont.truetype(str(built["Regular"]), 12)
        text_line = "DAMOCLES Orbital Command — 2039  ←↑→↓" if px >= 48 else sample
        d2.text((56, yy + max(0, (px - 12) // 3)), f"{px:2d}px", font=f_lab, fill=(100, 112, 128))
        d2.text((124, yy), text_line, font=f_px, fill=(18, 24, 34))
        yy += int(px * 1.48) + 14

    d2.line([(56, yy + 10), (1384, yy + 10)], fill=(210, 218, 228), width=1)
    yy += 32
    f_k1 = ImageFont.truetype(str(built["SemiBold"]), 58)
    d2.text((56, yy), "AVATAR  WARFARE  TREATY  YO  To  Va  We  Lo", font=f_k1, fill=(18, 24, 34))
    yy += 84
    f_k2 = ImageFont.truetype(str(built["Regular"]), 36)
    d2.text((56, yy), "Sphinx of black quartz, judge my vow.  “Quotes” — En–Em…  © ® ° §", font=f_k2, fill=(40, 52, 68))
    yy += 64
    f_k3 = ImageFont.truetype(str(built["Bold"]), 42)
    d2.text((56, yy), "NUCLEAR  ARSENAL  BLOCS  CHRONICLE  ECONOMY", font=f_k3, fill=(18, 24, 34))
    img2.save(SPECIMENS / "specimen_sizes_kerning.png", optimize=True)

    # 3. Complete glyph grid (SemiBold)
    cps = required_codepoints()
    cols = 16
    rows = (len(cps) + cols - 1) // cols
    cell_w, cell_h = 84, 72
    pad_x, pad_y = 48, 86
    img3 = Image.new("RGB", (pad_x * 2 + cols * cell_w, pad_y + rows * cell_h + 36), (14, 19, 27))
    d3 = ImageDraw.Draw(img3)
    d3.text((pad_x, 28), f"Damocles Sans SemiBold — {len(cps)} Required Codepoints (ASCII, Latin-1, Punct, Arrows)", font=ImageFont.truetype(str(built["SemiBold"]), 20), fill=(228, 238, 248))
    f_cell = ImageFont.truetype(str(built["SemiBold"]), 30)
    f_cp = ImageFont.truetype(str(built["Regular"]), 9)
    for i, cp in enumerate(cps):
        r, c = divmod(i, cols)
        x = pad_x + c * cell_w
        y = pad_y + r * cell_h
        d3.rectangle([x, y, x + cell_w - 6, y + cell_h - 6], outline=(30, 42, 58), fill=(18, 25, 35))
        ch = chr(cp)
        tw = f_cell.getlength(ch)
        d3.text((x + (cell_w - 6 - tw) * 0.5, y + 6), ch, font=f_cell, fill=(235, 244, 252))
        d3.text((x + 4, y + cell_h - 20), f"{cp:04X}", font=f_cp, fill=(92, 118, 145))
    img3.save(SPECIMENS / "specimen_glyph_map.png", optimize=True)
    print(f"Rendered specimens in {SPECIMENS}")


def main() -> None:
    built: Dict[str, Path] = {}
    for spec in WEIGHTS:
        built[spec.style] = build_weight(spec)
    render_specimens(built)


if __name__ == "__main__":
    main()
