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

    // 1. Hero specimen (minimal 2:1 README banner)
    {
        let mut c = sc.canvas(1440, 720, [10, 14, 20]);

        // Quiet top corner metadata
        sc.text(
            &mut r_reg, &mut c, 72.0, 66.0,
            "GEOMETRIC SANS",
            13.0, 2.8, [106, 126, 148], true, false, false,
        );
        let right_meta = "V0.400  •  SIL OFL 1.1";
        let rm_w = r_reg.measure_text(right_meta, 13.0, 2.0, true, false, false);
        sc.text(
            &mut r_reg, &mut c, 1368.0 - rm_w, 66.0,
            right_meta,
            13.0, 2.0, [106, 126, 148], true, false, false,
        );

        // Large centered display wordmark
        let word = "DAMOCLES";
        let w_px = 136.0;
        let w_track = 22.0;
        let word_w = r_semi.measure_text(word, w_px, w_track, true, false, false);
        sc.text(
            &mut r_semi, &mut c, (1440.0 - word_w) * 0.5, 290.0,
            word, w_px, w_track, [242, 246, 250], true, false, false,
        );

        // Quiet one-line subtitle
        let sub = "Clean geometric type for screens, interfaces, and display.";
        let sub_w = r_reg.measure_text(sub, 22.0, 0.4, true, false, false);
        sc.text(
            &mut r_reg, &mut c, (1440.0 - sub_w) * 0.5, 354.0,
            sub, 22.0, 0.4, [146, 166, 188], true, false, false,
        );

        // Subtle centered hairline accent
        let rule_y = 398;
        sc.rect(&mut c, 520, rule_y, 920, rule_y + 1, [38, 50, 66]);
        sc.rect(&mut c, 692, rule_y - 1, 748, rule_y + 2, [225, 176, 98]);

        // Centered pangram
        let pangram = "The quick brown fox jumps over the lazy dog.";
        let pan_w = r_reg.measure_text(pangram, 28.0, 0.2, true, false, true);
        sc.text(
            &mut r_reg, &mut c, (1440.0 - pan_w) * 0.5, 466.0,
            pangram, 28.0, 0.2, [222, 232, 242], true, false, true,
        );

        // Weight & style showcase strip (each rendered in its own master)
        let items: [(&str, &mut FontRenderer); 5] = [
            ("Regular", &mut r_reg),
            ("Medium", &mut r_med),
            ("SemiBold", &mut r_semi),
            ("Bold", &mut r_bold),
            ("Italic", &mut r_ital),
        ];
        let gap = 46.0;
        let mut total_w = 0.0;
        let mut widths = [0.0; 5];
        for (i, (lbl, rr)) in items.iter().enumerate() {
            widths[i] = rr.measure_text(lbl, 21.0, 0.3, true, false, false);
            total_w += widths[i];
        }
        total_w += gap * (items.len() as f64 - 1.0);
        let mut sx = (1440.0 - total_w) * 0.5;
        for (i, (lbl, rr)) in items.into_iter().enumerate() {
            sc.text(rr, &mut c, sx, 540.0, lbl, 21.0, 0.3, [196, 210, 224], true, false, false);
            sx += widths[i] + gap;
        }

        // Subtle numeral line showcasing 0-9
        let digits_str = "0123456789";
        let dig_w = r_reg.measure_text(digits_str, 24.0, 10.0, true, false, false);
        sc.text(
            &mut r_reg, &mut c, (1440.0 - dig_w) * 0.5, 608.0,
            digits_str, 24.0, 10.0, [218, 174, 102], true, false, false,
        );

        let p = spec_dir.join("specimen_v0400c_hero.png");
        c.save_png(&p)?;
        println!("Rendered {} ({}x{})", p.display(), c.width, c.height);
    }

    // 2. Size ramp, kerning, ligatures, tabular numerals
    {
        let mut c = sc.canvas(1440, 960, [246, 248, 250]);
        sc.text(
            &mut r_semi, &mut c, 56.0, 48.0,
            "Damocles Sans v0.400 — Size Ramp, Kerning, Ligatures, Tabular Numerals & Italic",
            20.0, 0.0, [22, 30, 42], true, false, false,
        );
        sc.rect(&mut c, 56, 66, 1384, 67, [210, 218, 228]);

        let mut yy = 102.0;
        let sample = "Modern geometric typography for print, screens & interfaces  0123456789  ←↑→↓";
        for px in [12.0, 14.0, 16.0, 20.0, 30.0, 48.0] {
            let lbl = format!("{:2}px", px as u32);
            let txt = if px >= 48.0 { "DAMOCLES Sans — 2026  ←↑→↓" } else { sample };
            sc.text(&mut r_reg, &mut c, 56.0, yy, &lbl, 12.0, 0.0, [100, 112, 128], true, true, false);
            sc.text(&mut r_med, &mut c, 124.0, yy, txt, px, 0.0, [18, 24, 34], true, false, true);
            yy += px * 1.48 + 18.0;
        }

        sc.rect(&mut c, 56, yy as i32, 1384, yy as i32 + 1, [210, 218, 228]);
        yy += 72.0;
        sc.text(&mut r_semi, &mut c, 56.0, yy, "AVATAR  WATERWAY  TYPE  YO  To  Va  We  Lo", 54.0, 0.0, [18, 24, 34], true, false, false);
        yy += 62.0;
        sc.text(&mut r_med, &mut c, 56.0, yy, "Accented & Quote Kern:  ÀV  ÁW  Tà  Té  Vö  Ýo  L’  ’A  “Quotes” — En–Em…", 30.0, 0.0, [34, 48, 66], true, false, true);
        yy += 56.0;
        sc.text(&mut r_reg, &mut c, 56.0, yy, "Ligatures:  office  profile  fluid  flight  •  Math:  12 − 5 ≠ 8  ≤  ≥  ±  ×  ÷  •  Fractions:  ¼  ½  ¾", 26.0, 0.0, [40, 52, 68], true, false, true);
        yy += 58.0;

        sc.rect(&mut c, 56, (yy - 24.0) as i32, 1384, (yy - 23.0) as i32, [210, 218, 228]);
        sc.text(&mut r_semi, &mut c, 56.0, yy + 10.0, "PROPORTIONAL DIGITS", 13.0, 1.4, [110, 122, 138], true, false, false);
        sc.text(&mut r_semi, &mut c, 460.0, yy + 10.0, "TABULAR FIGURES", 13.0, 1.4, [32, 110, 168], true, false, false);
        sc.text(&mut r_semi, &mut c, 900.0, yy + 10.0, "ITALIC & BOLD ITALIC", 13.0, 1.4, [110, 122, 138], true, false, false);
        let nums = ["111,111.11", "888,888.88", "2026-12-25"];
        for (i, n) in nums.iter().enumerate() {
            let ny = yy + 48.0 + i as f64 * 38.0;
            sc.text(&mut r_semi, &mut c, 56.0, ny, n, 30.0, 0.0, [68, 80, 96], false, false, false);
            sc.text(&mut r_semi, &mut c, 460.0, ny, n, 30.0, 0.0, [14, 24, 38], false, true, false);
        }
        sc.text(&mut r_bita, &mut c, 900.0, yy + 84.0, "NORTHERN LIGHTS", 38.0, 0.0, [18, 24, 34], true, false, false);
        sc.text(&mut r_ital, &mut c, 900.0, yy + 132.0, "Quiet Architecture 8", 38.0, 0.0, [34, 48, 66], true, false, false);

        let p = spec_dir.join("specimen_v0400c_sizes_kerning.png");
        c.save_png(&p)?;
        println!("Rendered {} ({}x{})", p.display(), c.width, c.height);
    }

    // 3. v0.400 Highlights (numerals, Greek, Cyrillic, Vietnamese, Italic)
    {
        let mut c = sc.canvas(1440, 820, [10, 15, 22]);
        sc.rect(&mut c, 56, 66, 1384, 67, [34, 48, 66]);
        sc.rect(&mut c, 56, 65, 280, 68, [225, 176, 98]);
        sc.text(&mut r_semi, &mut c, 56.0, 48.0, "DAMOCLES SANS V0.400 — NUMERALS, GREEK, CYRILLIC, VIETNAMESE & ITALIC", 16.0, 1.8, [225, 176, 98], true, false, false);

        let mut yy = 128.0;
        sc.text(&mut r_reg, &mut c, 56.0, yy, "NUMERALS 0–9 — REGULAR / SEMIBOLD / BOLD / ITALIC / BOLD ITALIC", 12.0, 1.4, [110, 136, 162], true, false, false);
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

        let p = spec_dir.join("specimen_v0400c_highlights.png");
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

        let p = spec_dir.join("specimen_v0400c_glyph_map.png");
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
            "LATIN — REGULAR 18PX",
            18.0, 25.5,
            &[
                "At 04:15 on 25 December 2026, morning light crossed the quiet harbor beneath a pale winter sky.",
                "“Good lettering should stay out of the way,” the typographer said—“clear shapes carry the message",
                "without drawing attention to themselves.” Short notes, calm menus, and long stories all read easily.",
                "AVATAR, WATERWAY, TYPE, To, Va, We, Yo, L’état, ’twas—balanced rhythm across caps, lowercase & numerals.",
            ],
            [22, 30, 42],
        );

        sc.rect(&mut c, 56, yy as i32 - 8, 1384, yy as i32 - 7, [220, 226, 234]);
        yy += 16.0;
        let _ = draw_block(
            sc, &mut c, &mut r_semi, &mut r_reg, 56.0, yy,
            "LATIN — REGULAR 15PX",
            15.0, 22.0,
            &[
                "Damocles Sans is a modern geometric sans-serif designed for screens,",
                "interfaces, and display. Simple circular curves and crisp straight lines",
                "give it a calm, balanced voice from compact menus to large headlines,",
                "with clean lining numerals (0, 1, 2, 3, 4, 5, 6, 7, 8, 9) and tabular figures.",
            ],
            [32, 42, 56],
        );
        yy = draw_block(
            sc, &mut c, &mut r_semi, &mut r_ital, 740.0, yy,
            "LATIN — ITALIC 15PX",
            15.0, 22.0,
            &[
                "“The ferry leaves at half past nine from pier four,” the schedule read.",
                "Distances of 54.6 km and elevations of 252 m were marked along the trail.",
                "Ligatures (office, profile, fluid, flight), fractions (¼ ½ ¾), and math",
                "symbols (12 − 5 ≠ 8, ≤ ≥ ± × ÷) remain sharp even at small text sizes.",
            ],
            [40, 56, 74],
        );

        sc.rect(&mut c, 56, yy as i32 - 4, 1384, yy as i32 - 3, [220, 226, 234]);
        yy += 20.0;
        yy = draw_block(
            sc, &mut c, &mut r_semi, &mut r_reg, 56.0, yy,
            "GREEK (ΕΛΛΗΝΙΚΑ) — REGULAR 18PX & SEMIBOLD 16PX",
            18.0, 26.0,
            &[
                "Η Ελλάδα συνδυάζει τη θάλασσα με το φως στην Αθήνα, τη Θεσσαλονίκη και την Κρήτη.",
                "Καθαρά γράμματα για κάθε κείμενο: ζέστη, ξύλο, ήλιος, όριο, ώρα, άνοιξη, έργο.",
                "ΑΒΓΔΕΖΗΘΙΚΛΜΝΞΟΠΡΣΤΥΦΧΨΩ  •  αβγδεζηθικλμνξοπρςστυφχψω  •  ΆάΈέΉήΊίΌόΎύΏώ",
            ],
            [20, 34, 52],
        );
        yy = draw_block(
            sc, &mut c, &mut r_reg, &mut r_semi, 56.0, yy - 8.0,
            "",
            16.0, 24.0,
            &[
                "Καλοκαιρινή διαδρομή 2026: 0123456789 — απλότητα, ισορροπία, φως και ηρεμία.",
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
                "Светлые улицы и тихие парки: Минск, Киев, Москва, София и Белград (2026).",
                "Дополнительные знаки: Ёё, Єє, Іі, Її, Ўў, Ґґ, Д, Ж, Й, Ц, Ч, Ш, Щ, Ъ, Ы, Ь, Э, Ю, Я.",
                "Расписание 04:15: номера 0123456789 читаются ровно и чётко в любом размере.",
            ],
            [22, 30, 42],
        );
        yy = draw_block(
            sc, &mut c, &mut r_semi, &mut r_med, 56.0, yy - 8.0,
            "",
            16.0, 24.0,
            &[
                "ЯСНЫЕ ФОРМЫ И ЧИСТЫЙ РИТМ — ПРОСТАЯ ГЕОМЕТРИЯ ДЛЯ ЭКРАНОВ И ПЕЧАТИ.",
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
                "Buổi sáng mùa đông yên bình bên hồ lúc 07:45 ngày 25 tháng 12 năm 2026.",
                "Kiểm tra dấu chồng: Tiếng Việt, Ơơ Ưư Đđ, nặng nhẹ, sắc huyền hỏi ngã: ệ ộ ử ắ ồ ữ ậ ằ ỳ ỹ.",
                "Chữ số 0123456789 — đầy đủ dấu thanh, rõ ràng ở cả kích thước nhỏ và lớn.",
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
        sc.text(&mut r_reg, &mut c, 56.0, ny - 22.0, "NUMERALS 0–9 ACROSS WEIGHTS & ITALIC", 11.0, 1.4, [96, 112, 132], true, false, false);
        sc.text(&mut r_reg, &mut c, 56.0, ny + 22.0, "0123456789", 36.0, 2.0, [20, 28, 40], true, false, false);
        sc.text(&mut r_med, &mut c, 325.0, ny + 22.0, "0123456789", 36.0, 2.0, [20, 28, 40], true, false, false);
        sc.text(&mut r_semi, &mut c, 594.0, ny + 22.0, "0123456789", 36.0, 2.0, [20, 28, 40], true, false, false);
        sc.text(&mut r_bold, &mut c, 863.0, ny + 22.0, "0123456789", 36.0, 2.0, [20, 28, 40], true, false, false);
        sc.text(&mut r_bita, &mut c, 1132.0, ny + 22.0, "0123456789", 36.0, 2.0, [32, 82, 128], true, false, false);

        let p = spec_dir.join("specimen_v0400c_paragraphs.png");
        c.save_png(&p)?;
        println!("Rendered {} ({}x{})", p.display(), c.width, c.height);
    }

    Ok(())
}
