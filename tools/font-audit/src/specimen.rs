//! Pure-Rust PNG specimen generator for Damocles Sans v0.400.

use std::fs;
use std::path::Path;

use crate::png::Canvas;
use crate::raster::FontRenderer;
use crate::ttf::parse_font;

#[derive(Clone, Copy)]
struct Sc(f64);

impl Sc {
    fn canvas(self, w: usize, h: usize, bg: [u8; 3]) -> Canvas {
        Canvas::new(
            (w as f64 * self.0).round() as usize,
            (h as f64 * self.0).round() as usize,
            bg,
        )
    }

    fn rect(self, c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, col: [u8; 3]) {
        c.fill_rect(
            (x0 as f64 * self.0).round() as i32,
            (y0 as f64 * self.0).round() as i32,
            (x1 as f64 * self.0).round() as i32,
            (y1 as f64 * self.0).round() as i32,
            col,
        );
    }

    fn stroke_rect(self, c: &mut Canvas, x0: i32, y0: i32, x1: i32, y1: i32, col: [u8; 3]) {
        let t = self.0.round().max(1.0) as i32;
        let sx0 = (x0 as f64 * self.0).round() as i32;
        let sy0 = (y0 as f64 * self.0).round() as i32;
        let sx1 = (x1 as f64 * self.0).round() as i32;
        let sy1 = (y1 as f64 * self.0).round() as i32;
        if t == 1 {
            c.stroke_rect(sx0, sy0, sx1, sy1, col);
        } else {
            c.fill_rect(sx0, sy0, sx1, sy0 + t, col);
            c.fill_rect(sx0, sy1 - t, sx1, sy1, col);
            c.fill_rect(sx0, sy0, sx0 + t, sy1, col);
            c.fill_rect(sx1 - t, sy0, sx1, sy1, col);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn text(
        self,
        r: &mut FontRenderer,
        c: &mut Canvas,
        x: f64,
        y: f64,
        text: &str,
        px: f64,
        track: f64,
        col: [u8; 3],
        kern: bool,
        tnum: bool,
        liga: bool,
    ) {
        r.draw_text(
            c,
            x * self.0,
            y * self.0,
            text,
            px * self.0,
            track * self.0,
            col,
            kern,
            tnum,
            liga,
        );
    }
}

pub fn render_all(dist_dir: &Path, scale: f64) -> Result<(), String> {
    if !scale.is_finite() || scale < 0.5 || scale > 6.0 {
        return Err(format!("Invalid specimen scale {scale} (expected 0.5..=6.0)"));
    }
    let sc = Sc(scale);
    let spec_dir = dist_dir.join("specimens");
    fs::create_dir_all(&spec_dir).map_err(|e| e.to_string())?;

    let load = |style: &str| -> Result<Vec<u8>, String> {
        let p = dist_dir.join(format!("DamoclesSans-{style}.ttf"));
        fs::read(&p).map_err(|e| format!("Missing {}: {e}", p.display()))
    };
    let b_reg = load("Regular")?;
    let b_med = load("Medium")?;
    let b_semi = load("SemiBold")?;
    let b_bold = load("Bold")?;
    let b_ital = load("Italic")?;
    let b_bita = load("BoldItalic")?;

    let f_reg = parse_font(&b_reg)?;
    let f_med = parse_font(&b_med)?;
    let f_semi = parse_font(&b_semi)?;
    let f_bold = parse_font(&b_bold)?;
    let f_ital = parse_font(&b_ital)?;
    let f_bita = parse_font(&b_bita)?;

    let mut r_reg = FontRenderer::new(&f_reg);
    let mut r_med = FontRenderer::new(&f_med);
    let mut r_semi = FontRenderer::new(&f_semi);
    let mut r_bold = FontRenderer::new(&f_bold);
    let mut r_ital = FontRenderer::new(&f_ital);
    let mut r_bita = FontRenderer::new(&f_bita);

    // 1. Hero specimen (dark DAMOCLES brand feel)
    {
        let mut c = sc.canvas(1440, 960, [8, 12, 18]);
        sc.rect(&mut c, 64, 72, 1376, 73, [36, 52, 72]);
        sc.rect(&mut c, 64, 71, 240, 74, [120, 190, 235]);
        sc.text(
            &mut r_reg, &mut c, 64.0, 56.0,
            "DAMOCLES SANS  //  PURE RUST GEOMETRIC SANS  //  SIL OFL 1.1  //  V0.400",
            15.0, 2.2, [130, 175, 210], true, false, false,
        );

        let label_ys: [f64; 4] = [182.0, 310.0, 438.0, 566.0];
        let styles: [(&str, &mut FontRenderer); 4] = [
            ("REGULAR", &mut r_reg),
            ("MEDIUM", &mut r_med),
            ("SEMIBOLD", &mut r_semi),
            ("BOLD", &mut r_bold),
        ];
        for (idx, (_, rr)) in styles.into_iter().enumerate() {
            let by = label_ys[idx];
            sc.text(rr, &mut c, 230.0, by, "DAMOCLES", 78.0, 16.0, [238, 245, 252], true, false, false);
            sc.rect(&mut c, 64, (by + 34.0) as i32, 1376, (by + 35.0) as i32, [22, 32, 46]);
        }
        // Showcase reworked '8' on the right side of every weight row
        sc.text(&mut r_reg, &mut c, 1270.0, label_ys[0], "8", 80.0, 0.0, [225, 176, 98], true, false, false);
        sc.text(&mut r_med, &mut c, 1270.0, label_ys[1], "8", 80.0, 0.0, [225, 176, 98], true, false, false);
        sc.text(&mut r_semi, &mut c, 1270.0, label_ys[2], "8", 80.0, 0.0, [225, 176, 98], true, false, false);
        sc.text(&mut r_bold, &mut c, 1270.0, label_ys[3], "8", 80.0, 0.0, [225, 176, 98], true, false, false);

        for (idx, tag) in ["REGULAR", "MEDIUM", "SEMIBOLD", "BOLD"].iter().enumerate() {
            sc.text(&mut r_reg, &mut c, 64.0, label_ys[idx] - 20.0, tag, 14.0, 2.0, [110, 130, 152], true, false, false);
        }

        let yb = 678.0;
        sc.text(
            &mut r_med, &mut c, 64.0, yb,
            "2039: Fracture — The quick brown fox jumps over the lazy dog.",
            34.0, 0.0, [215, 228, 242], true, false, true,
        );
        sc.text(
            &mut r_ital, &mut c, 64.0, yb + 56.0,
            "Sphinx of black quartz, judge my vow.   •   Italic Oblique 10°   •   0123456789",
            28.0, 0.0, [160, 212, 245], true, false, true,
        );
        sc.text(
            &mut r_semi, &mut c, 64.0, yb + 122.0,
            "DEFCON 5 → 4 → 3 → 2 → 1   |   0123456789   |   € £ ¥ ₹ ₽ ₩ ₺ ₴ ₫",
            31.0, 0.0, [225, 176, 98], true, true, false,
        );
        sc.text(
            &mut r_bita, &mut c, 64.0, yb + 182.0,
            "GLOBAL COVERAGE:  Ελλάδα  •  Беларусь / Россия  •  Tiếng Việt  •  Română",
            26.0, 0.0, [238, 245, 252], true, false, false,
        );
        sc.text(
            &mut r_reg, &mut c, 64.0, yb + 232.0,
            "783 glyphs  •  9 fonts (4 Roman, 4 Italic, 1 Variable [wght] 780/780)  •  Hinted (cvt/fpgm/prep)  •  GPOS [kern,mark,mkmk]  •  0 FAIL",
            15.0, 0.7, [96, 128, 158], true, false, false,
        );

        let p = spec_dir.join("specimen_v0400_hero.png");
        c.save_png(&p)?;
        println!("Rendered {} ({}x{})", p.display(), c.width, c.height);
    }

    // 2. Size ramp, kerning, ligatures, tabular numerals
    {
        let mut c = sc.canvas(1440, 960, [246, 248, 250]);
        sc.text(
            &mut r_semi, &mut c, 56.0, 48.0,
            "Damocles Sans v0.400 — Size Ramp (Hinted), Kerning, Ligatures, Tabular Numerals & Italic",
            20.0, 0.0, [22, 30, 42], true, false, false,
        );
        sc.rect(&mut c, 56, 66, 1384, 67, [210, 218, 228]);

        let mut yy = 102.0;
        let sample = "DAMOCLES Orbital Command — Global Deterrence & Diplomacy  0123456789  ←↑→↓";
        for px in [12.0, 14.0, 16.0, 20.0, 30.0, 48.0] {
            let lbl = format!("{:2}px", px as u32);
            let txt = if px >= 48.0 { "DAMOCLES Command — 2038  ←↑→↓" } else { sample };
            sc.text(&mut r_reg, &mut c, 56.0, yy, &lbl, 12.0, 0.0, [100, 112, 128], true, true, false);
            sc.text(&mut r_med, &mut c, 124.0, yy, txt, px, 0.0, [18, 24, 34], true, false, true);
            yy += px * 1.48 + 18.0;
        }

        sc.rect(&mut c, 56, yy as i32, 1384, yy as i32 + 1, [210, 218, 228]);
        yy += 72.0;
        sc.text(&mut r_semi, &mut c, 56.0, yy, "AVATAR  WARFARE  TREATY  YO  To  Va  We  Lo", 54.0, 0.0, [18, 24, 34], true, false, false);
        yy += 62.0;
        sc.text(&mut r_med, &mut c, 56.0, yy, "Accented & Quote Kern:  ÀV  ÁW  Tà  Té  Vö  Ýo  L’  ’A  “Quotes” — En–Em…", 30.0, 0.0, [34, 48, 66], true, false, true);
        yy += 56.0;
        sc.text(&mut r_reg, &mut c, 56.0, yy, "Ligatures (liga):  office  conflict  fluid  flight  •  Math:  12 − 5 ≠ 8  ≤  ≥  ±  ×  ÷  •  Fractions:  ¼  ½  ¾", 26.0, 0.0, [40, 52, 68], true, false, true);
        yy += 58.0;

        sc.rect(&mut c, 56, (yy - 24.0) as i32, 1384, (yy - 23.0) as i32, [210, 218, 228]);
        sc.text(&mut r_semi, &mut c, 56.0, yy + 10.0, "PROPORTIONAL DIGITS", 13.0, 1.4, [110, 122, 138], true, false, false);
        sc.text(&mut r_semi, &mut c, 460.0, yy + 10.0, "TABULAR FIGURES (GSUB tnum)", 13.0, 1.4, [32, 110, 168], true, false, false);
        sc.text(&mut r_semi, &mut c, 900.0, yy + 10.0, "OBLIQUE / BOLD ITALIC", 13.0, 1.4, [110, 122, 138], true, false, false);
        let nums = ["111,111.11", "888,888.88", "2038-12-25"];
        for (i, n) in nums.iter().enumerate() {
            let ny = yy + 48.0 + i as f64 * 38.0;
            sc.text(&mut r_semi, &mut c, 56.0, ny, n, 30.0, 0.0, [68, 80, 96], false, false, false);
            sc.text(&mut r_semi, &mut c, 460.0, ny, n, 30.0, 0.0, [14, 24, 38], false, true, false);
        }
        sc.text(&mut r_bita, &mut c, 900.0, yy + 84.0, "NUCLEAR ARSENAL", 38.0, 0.0, [18, 24, 34], true, false, false);
        sc.text(&mut r_ital, &mut c, 900.0, yy + 132.0, "Global Diplomacy 8", 38.0, 0.0, [34, 48, 66], true, false, false);

        let p = spec_dir.join("specimen_v0400_sizes_kerning.png");
        c.save_png(&p)?;
        println!("Rendered {} ({}x{})", p.display(), c.width, c.height);
    }

    // 3. v0.400 Highlights (reworked 8, Greek, Cyrillic, Vietnamese, Italic, Variable Font)
    {
        let mut c = sc.canvas(1440, 820, [10, 15, 22]);
        sc.rect(&mut c, 56, 66, 1384, 67, [34, 48, 66]);
        sc.rect(&mut c, 56, 65, 280, 68, [225, 176, 98]);
        sc.text(&mut r_semi, &mut c, 56.0, 48.0, "DAMOCLES SANS V0.400 — REWORKED DIGITS 0–9, GREEK, CYRILLIC, VIETNAMESE & ITALIC", 16.0, 1.8, [225, 176, 98], true, false, false);

        let mut yy = 128.0;
        sc.text(&mut r_reg, &mut c, 56.0, yy, "ALL 10 DIGITS '0–9' (0 OVERLAPS, 780/780 GVAR) — REGULAR / SEMIBOLD / BOLD / ITALIC / BOLD ITALIC", 12.0, 1.4, [110, 136, 162], true, false, false);
        sc.text(&mut r_reg, &mut c, 64.0, yy + 104.0, "0123456789", 72.0, 6.0, [238, 245, 252], true, false, false);
        sc.text(&mut r_semi, &mut c, 620.0, yy + 104.0, "5", 92.0, 0.0, [225, 176, 98], true, false, false);
        sc.text(&mut r_bold, &mut c, 720.0, yy + 104.0, "6", 92.0, 0.0, [225, 176, 98], true, false, false);
        sc.text(&mut r_ital, &mut c, 830.0, yy + 104.0, "9", 92.0, 0.0, [160, 212, 245], true, false, false);
        sc.text(&mut r_bita, &mut c, 940.0, yy + 104.0, "8", 92.0, 0.0, [160, 212, 245], true, false, false);
        sc.text(&mut r_bold, &mut c, 1060.0, yy + 104.0, "23:47", 78.0, 3.0, [238, 245, 252], true, true, false);
        sc.rect(&mut c, 56, (yy + 128.0) as i32, 1384, (yy + 129.0) as i32, [22, 32, 46]);
        yy += 174.0;

        let sections: &[(&str, &str, f64, [u8; 3])] = &[
            ("GREEK (56/56 + MONOTONIC ACCENTS)", "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ  αβγδεζηθικλμνξοπρςστυφχψω  ΆάΈέΉήΊίΌόΎύΏώ", 28.0, [160, 212, 245]),
            ("CYRILLIC (64/64 + Ёё Єє Іі Її Ґґ)", "АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ  абвгдеёжзийклмнопрстуфхцчшщъыьэюя", 28.0, [238, 245, 252]),
            ("VIETNAMESE (14/14 CORE + FULL U+1EA0..U+1EF9)", "Ơơ Ưư Đđ  Ạạ Ảả Ấấ Ầầ Ẩẩ Ẫẫ Ậậ Ắắ Ằằ Ẹẹ Ếế Ềề Ểể Ệệ Ọọ Ốố Ồồ Ổổ Ộộ Ớớ Ờờ Ởở Ợợ Ụụ Ứứ Ựự Ỳỳ Ỹỹ", 26.0, [225, 176, 98]),
            ("GLOBAL CURRENCIES, MATH & LATIN EXT-A", "€ £ ¥ ₹ ₽ ₩ ₺ ₴ ₫  •  − ≠ ≤ ≥ ± × ÷ ‰  •  S s $ Þ ß ẞ ð § Æ æ Œ œ ﬁ ﬂ Ąą Łł Őő Šš Űű Žž Șș Țț", 28.0, [215, 228, 242]),
            ("DISTINCT ARROWS (112/112 UNIQUE IN U+2190..U+21FF)", "← ↑ → ↓ ↔ ↕ ↖ ↗ ↘ ↙ ⇞ ⇟ ↯ ⇴ ⇶ ⇷ ⇸ ⇹ ⇺ ⇻ ⇼ ⇧ ⇮ ⇄ ⇆ ⇕ ⇐ ⇒ ⇔", 32.0, [130, 196, 228]),
        ];
        for &(title, chars, px, col) in sections {
            sc.text(&mut r_reg, &mut c, 56.0, yy, title, 12.0, 1.8, [110, 136, 162], true, false, false);
            sc.text(&mut r_semi, &mut c, 56.0, yy + px + 14.0, chars, px, 0.0, col, true, false, false);
            sc.rect(&mut c, 56, (yy + px + 34.0) as i32, 1384, (yy + px + 35.0) as i32, [22, 32, 46]);
            yy += px + 76.0;
        }

        let p = spec_dir.join("specimen_v0400_highlights.png");
        c.save_png(&p)?;
        println!("Rendered {} ({}x{})", p.display(), c.width, c.height);
    }

    // 4. Complete glyph map (all mapped codepoints, SemiBold)
    {
        let cps: Vec<u32> = f_semi.cmap.keys().copied().collect();
        let cols = 18usize;
        let rows = (cps.len() + cols - 1) / cols;
        let cell_w = 74usize;
        let cell_h = 66usize;
        let pad_x = 48usize;
        let pad_y = 84usize;
        let w = pad_x * 2 + cols * cell_w;
        let h = pad_y + rows * cell_h + 40;
        let mut c = sc.canvas(w, h, [14, 19, 27]);
        let title = format!("Damocles Sans SemiBold v0.400 — {} Mapped Codepoints (ASCII, Latin-1, Ext-A, Greek, Cyrillic, Vietnamese, Currencies, Arrows)", cps.len());
        sc.text(&mut r_semi, &mut c, pad_x as f64, 52.0, &title, 18.0, 0.0, [228, 238, 248], true, false, false);

        for (i, &cp) in cps.iter().enumerate() {
            let r = i / cols;
            let col = i % cols;
            let x = (pad_x + col * cell_w) as i32;
            let y = (pad_y + r * cell_h) as i32;
            sc.rect(&mut c, x, y, x + cell_w as i32 - 5, y + cell_h as i32 - 5, [18, 25, 35]);
            sc.stroke_rect(&mut c, x, y, x + cell_w as i32 - 5, y + cell_h as i32 - 5, [30, 42, 58]);
            if let Some(ch) = char::from_u32(cp) {
                let s = ch.to_string();
                let tw = r_semi.measure_text(&s, 27.0, 0.0, false, false, false);
                let gx = x as f64 + (cell_w as f64 - 5.0 - tw) * 0.5;
                sc.text(&mut r_semi, &mut c, gx, y as f64 + 35.0, &s, 27.0, 0.0, [235, 244, 252], false, false, false);
            }
            let hex = format!("{cp:04X}");
            sc.text(&mut r_reg, &mut c, x as f64 + 4.0, y as f64 + cell_h as f64 - 10.0, &hex, 8.5, 0.3, [92, 118, 145], false, true, false);
        }

        let p = spec_dir.join("specimen_v0400_glyph_map.png");
        c.save_png(&p)?;
        println!("Rendered {} ({} codepoints, {}x{})", p.display(), cps.len(), c.width, c.height);
    }

    // 5. Long-form multi-script paragraph proofing sheet (Latin, Greek, Cyrillic, Vietnamese, 0-9)
    {
        let mut c = sc.canvas(1440, 1080, [248, 249, 251]);
        sc.text(
            &mut r_semi, &mut c, 56.0, 48.0,
            "Damocles Sans v0.400 — Long-Form Paragraph & Cross-Script Proofing",
            20.0, 0.0, [20, 28, 40], true, false, false,
        );
        sc.rect(&mut c, 56, 66, 1384, 67, [208, 216, 226]);

        let draw_block = |sc: Sc,
                          c: &mut Canvas,
                          lbl_r: &mut FontRenderer,
                          txt_r: &mut FontRenderer,
                          x: f64,
                          y: f64,
                          label: &str,
                          px: f64,
                          leading: f64,
                          lines: &[&str],
                          col: [u8; 3]| -> f64 {
            sc.text(lbl_r, c, x, y, label, 11.0, 1.4, [96, 112, 132], true, false, false);
            let mut ly = y + px + 10.0;
            for line in lines {
                sc.text(txt_r, c, x, ly, line, px, 0.0, col, true, false, true);
                ly += leading;
            }
            ly + 14.0
        };

        let mut yy = 98.0;
        yy = draw_block(
            sc, &mut c, &mut r_semi, &mut r_reg, 56.0, yy,
            "LATIN / ENGLISH — REGULAR 18PX (LINE HEIGHT 1.42)",
            18.0, 25.5,
            &[
                "At 04:15 UTC on 25 December 2038, orbital telemetry confirmed six new vectors crossing sector 7-B.",
                "“Do not confuse restraint with weakness,” the envoy told the council—“verify 0123456789 before issuing",
                "any final directive.” Official office memos cited conflict resolution, fluid logistics, and flight safety.",
                "AVATAR, TREATY, WARFARE, To, Va, We, Yo, L’état, ’twas—balanced rhythm across caps, lowercase & numerals.",
            ],
            [22, 30, 42],
        );

        sc.rect(&mut c, 56, yy as i32 - 8, 1384, yy as i32 - 7, [220, 226, 234]);
        yy += 16.0;
        let _ = draw_block(
            sc, &mut c, &mut r_semi, &mut r_reg, 56.0, yy,
            "LATIN — REGULAR 15PX (BODY TEXT)",
            15.0, 22.0,
            &[
                "Damocles Sans is a zero-dependency Rust geometric sans-serif built on",
                "a 1000 UPM grid with optical overshoots (±13 caps / ±10 lowercase) and",
                "780/780 compatible gvar interpolation across weights 400 to 700. All ten",
                "lining digits (0, 1, 2, 3, 4, 5, 6, 7, 8, 9) use clean non-overlapping contours.",
            ],
            [32, 42, 56],
        );
        yy = draw_block(
            sc, &mut c, &mut r_semi, &mut r_ital, 740.0, yy,
            "LATIN — ITALIC OBLIQUE 10° 15PX",
            15.0, 22.0,
            &[
                "“We monitor twelve stations across Europe and Asia,” the briefing",
                "read. Coordinates 54.6872° N, 25.2797° E remained quiet at 23:47 UTC.",
                "Ligatures (office, conflict, fluid, flight), fractions (¼ ½ ¾), and math",
                "symbols (12 − 5 ≠ 8, ≤ ≥ ± × ÷) stay crisp even at compact UI sizes.",
            ],
            [40, 56, 74],
        );

        sc.rect(&mut c, 56, yy as i32 - 4, 1384, yy as i32 - 3, [220, 226, 234]);
        yy += 20.0;
        yy = draw_block(
            sc, &mut c, &mut r_semi, &mut r_reg, 56.0, yy,
            "GREEK (ΕΛΛΗΝΙΚΑ) — REGULAR 18PX & SEMIBOLD 18PX",
            18.0, 26.0,
            &[
                "Η Ελλάδα διατηρεί σταθερή συνεργασία με την Αθήνα, τη Θεσσαλονίκη και την Κρήτη.",
                "Ορισμός ζήτα (ζ) και ξι (ξ): ζώνη ασφαλείας, εξέλιξη, άμεση ένδειξη, ήλιος, όριο, ώρα.",
                "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ  •  αβγδεζηθικλμνξοπρςστυφχψω  •  ΆάΈέΉήΊίΌόΎύΏώ",
            ],
            [20, 34, 52],
        );
        yy = draw_block(
            sc, &mut c, &mut r_reg, &mut r_semi, 56.0, yy - 8.0,
            "",
            16.0, 24.0,
            &[
                "Στρατηγική εκτίμηση 2038: 0123456789 — έλεγχος ζεύξης, εξαίρεση, ισορροπία και ειρήνη.",
            ],
            [32, 82, 128],
        );

        sc.rect(&mut c, 56, yy as i32 - 6, 1384, yy as i32 - 5, [220, 226, 234]);
        yy += 18.0;
        yy = draw_block(
            sc, &mut c, &mut r_semi, &mut r_reg, 56.0, yy,
            "CYRILLIC (КИРИЛЛИЦА) — REGULAR 18PX & MEDIUM 16PX",
            18.0, 26.0,
            &[
                "Орбитальный мониторинг: Беларусь, Россия, Украина — Киев, Минск, Москва (2038).",
                "Проверка редких букв: Ёё, Єє, Іі, Її, Ґґ, Д, Ж, Й, Ц, Ч, Ш, Щ, Ъ, Ы, Ь, Э, Ю, Я.",
                "Сводка 04:15: системы 0123456789 работают штатно; отклонений не обнаружено.",
            ],
            [22, 30, 42],
        );
        yy = draw_block(
            sc, &mut c, &mut r_semi, &mut r_med, 56.0, yy - 8.0,
            "",
            16.0, 24.0,
            &[
                "ДИПЛОМАТИЯ И СТАБИЛЬНОСТЬ — ТОЧНЫЕ КОНТУРЫ, ЧЁТКИЙ КЕРНИНГ, СБАЛАНСИРОВАННЫЙ РИТМ.",
            ],
            [40, 56, 74],
        );

        sc.rect(&mut c, 56, yy as i32 - 6, 1384, yy as i32 - 5, [220, 226, 234]);
        yy += 18.0;
        yy = draw_block(
            sc, &mut c, &mut r_semi, &mut r_reg, 56.0, yy,
            "VIETNAMESE (TIẾNG VIỆT) — REGULAR 18PX & BOLD 16PX",
            18.0, 26.5,
            &[
                "Hệ thống giám sát toàn cầu hoạt động ổn định lúc 23:47 ngày 25 tháng 12 năm 2038.",
                "Kiểm tra dấu chồng: Tiếng Việt, Ơơ Ưư Đđ, nặng nhẹ, sắc huyền hỏi ngã: ệ ộ ử ắ ồ ữ ậ ằ ỳ ỹ.",
                "Báo cáo trực tuyến: 0123456789 — đầy đủ dấu thanh, rõ ràng ở cả kích thước nhỏ và lớn.",
            ],
            [22, 30, 42],
        );
        yy = draw_block(
            sc, &mut c, &mut r_semi, &mut r_bold, 56.0, yy - 8.0,
            "",
            16.0, 24.0,
            &[
                "ĐỘ RÕ NÉT CAO: Ấ Ầ Ẩ Ẫ Ậ  •  Ế Ề Ể Ễ Ệ  •  Ố Ồ Ổ Ỗ Ộ  •  Ớ Ờ Ở Ỡ Ợ  •  Ứ Ừ Ử Ữ Ự",
            ],
            [140, 92, 24],
        );

        sc.rect(&mut c, 56, yy as i32 + 4, 1384, yy as i32 + 5, [220, 226, 234]);
        let ny = yy + 44.0;
        sc.text(&mut r_reg, &mut c, 56.0, ny - 22.0, "ALL 10 NON-OVERLAPPING DIGITS ACROSS EVERY WEIGHT & STYLE", 11.0, 1.4, [96, 112, 132], true, false, false);
        sc.text(&mut r_reg, &mut c, 56.0, ny + 22.0, "0123456789", 36.0, 2.0, [20, 28, 40], true, false, false);
        sc.text(&mut r_med, &mut c, 325.0, ny + 22.0, "0123456789", 36.0, 2.0, [20, 28, 40], true, false, false);
        sc.text(&mut r_semi, &mut c, 594.0, ny + 22.0, "0123456789", 36.0, 2.0, [20, 28, 40], true, false, false);
        sc.text(&mut r_bold, &mut c, 863.0, ny + 22.0, "0123456789", 36.0, 2.0, [20, 28, 40], true, false, false);
        sc.text(&mut r_bita, &mut c, 1132.0, ny + 22.0, "0123456789", 36.0, 2.0, [32, 82, 128], true, false, false);

        let p = spec_dir.join("specimen_v0400_paragraphs.png");
        c.save_png(&p)?;
        println!("Rendered {} ({}x{})", p.display(), c.width, c.height);
    }

    Ok(())
}
