//! Pure-Rust PNG specimen generator for Damocles Sans v0.200.

use std::fs;
use std::path::Path;

use crate::png::Canvas;
use crate::raster::FontRenderer;
use crate::ttf::parse_font;

pub fn render_all(dist_dir: &Path) -> Result<(), String> {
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

    let f_reg = parse_font(&b_reg)?;
    let f_med = parse_font(&b_med)?;
    let f_semi = parse_font(&b_semi)?;
    let f_bold = parse_font(&b_bold)?;

    let mut r_reg = FontRenderer::new(&f_reg);
    let mut r_med = FontRenderer::new(&f_med);
    let mut r_semi = FontRenderer::new(&f_semi);
    let mut r_bold = FontRenderer::new(&f_bold);

    // 1. Hero specimen (dark DAMOCLES brand feel)
    {
        let mut c = Canvas::new(1440, 940, [8, 12, 18]);
        c.fill_rect(64, 72, 1376, 73, [36, 52, 72]);
        c.fill_rect(64, 71, 240, 74, [120, 190, 235]);
        r_reg.draw_text(
            &mut c, 64.0, 56.0,
            "DAMOCLES SANS  //  PURE RUST GEOMETRIC SANS  //  SIL OFL 1.1  //  V0.200",
            15.0, 2.2, [130, 175, 210], true, false, false,
        );

        let mut y = 186.0;
        let styles: [(&str, &mut FontRenderer); 4] = [
            ("REGULAR", &mut r_reg),
            ("MEDIUM", &mut r_med),
            ("SEMIBOLD", &mut r_semi),
            ("BOLD", &mut r_bold),
        ];
        // Render weight labels separately with Regular
        let label_ys: [f64; 4] = [186.0, 318.0, 450.0, 582.0];
        for (idx, (tag, rr)) in styles.into_iter().enumerate() {
            let by = label_ys[idx];
            rr.draw_text(&mut c, 230.0, by, "DAMOCLES", 80.0, 18.0, [238, 245, 252], true, false, false);
            c.fill_rect(64, (by + 36.0) as i32, 1376, (by + 37.0) as i32, [22, 32, 46]);
            let _ = tag;
            y = by;
        }
        for (idx, tag) in ["REGULAR", "MEDIUM", "SEMIBOLD", "BOLD"].iter().enumerate() {
            r_reg.draw_text(&mut c, 64.0, label_ys[idx] - 22.0, tag, 14.0, 2.0, [110, 130, 152], true, false, false);
        }

        let yb = y + 116.0;
        r_med.draw_text(
            &mut c, 64.0, yb,
            "2039: Fracture — The quick brown fox jumps over the lazy dog.",
            35.0, 0.0, [215, 228, 242], true, false, true,
        );
        r_semi.draw_text(
            &mut c, 64.0, yb + 74.0,
            "DEFCON 5 → 4 → 3 → 2 → 1   |   0123456789   |   € £ ¥ ₹ ₽ ₩ ₺ ₴ ₫",
            31.0, 0.0, [225, 176, 98], true, true, false,
        );
        r_reg.draw_text(
            &mut c, 64.0, yb + 138.0,
            "ABCDEFGHIJKLMNOPQRSTUVWXYZ  abcdefghijklmnopqrstuvwxyz  ﬁ ﬂ",
            27.0, 0.0, [165, 184, 205], true, false, true,
        );
        r_reg.draw_text(
            &mut c, 64.0, yb + 190.0,
            "527 glyphs (165 composite)  •  481 codepoints  •  GDEF / GSUB [case,frac,liga,tnum] / GPOS [kern] / gasp  •  0 FAIL",
            16.0, 0.8, [96, 128, 158], true, false, false,
        );

        let p = spec_dir.join("specimen_hero.png");
        c.save_png(&p)?;
        println!("Rendered {}", p.display());
    }

    // 2. Size ramp, kerning, ligatures, and tabular vs proportional numerals (light theme)
    {
        let mut c = Canvas::new(1440, 960, [246, 248, 250]);
        r_semi.draw_text(
            &mut c, 56.0, 48.0,
            "Damocles Sans v0.200 — Size Ramp, Class Kerning, Ligatures & Tabular Numerals",
            20.0, 0.0, [22, 30, 42], true, false, false,
        );
        c.fill_rect(56, 66, 1384, 67, [210, 218, 228]);

        let mut yy = 102.0;
        let sample = "DAMOCLES Orbital Command — Global Deterrence & Diplomacy  0123456789  ←↑→↓";
        for px in [12.0, 14.0, 16.0, 20.0, 30.0, 48.0] {
            let lbl = format!("{:2}px", px as u32);
            let txt = if px >= 48.0 { "DAMOCLES Orbital Command — 2039  ←↑→↓" } else { sample };
            r_reg.draw_text(&mut c, 56.0, yy, &lbl, 12.0, 0.0, [100, 112, 128], true, true, false);
            r_med.draw_text(&mut c, 124.0, yy, txt, px, 0.0, [18, 24, 34], true, false, true);
            yy += px * 1.48 + 18.0;
        }

        c.fill_rect(56, yy as i32, 1384, yy as i32 + 1, [210, 218, 228]);
        yy += 72.0;
        r_semi.draw_text(&mut c, 56.0, yy, "AVATAR  WARFARE  TREATY  YO  To  Va  We  Lo", 54.0, 0.0, [18, 24, 34], true, false, false);
        yy += 62.0;
        r_med.draw_text(&mut c, 56.0, yy, "Accented & Quote Kern:  ÀV  ÁW  Tà  Té  Vö  Ýo  L’  ’A  “Quotes” — En–Em…", 30.0, 0.0, [34, 48, 66], true, false, true);
        yy += 56.0;
        r_reg.draw_text(&mut c, 56.0, yy, "Ligatures (liga):  office  conflict  fluid  flight  •  Math:  12 − 5 ≠ 8  ≤  ≥  ±  ×  ÷  •  Fractions:  ¼  ½  ¾", 26.0, 0.0, [40, 52, 68], true, false, true);
        yy += 58.0;

        // Proportional vs Tabular Numerals alignment comparison
        c.fill_rect(56, (yy - 24.0) as i32, 1384, (yy - 23.0) as i32, [210, 218, 228]);
        r_semi.draw_text(&mut c, 56.0, yy + 10.0, "PROPORTIONAL DIGITS", 13.0, 1.4, [110, 122, 138], true, false, false);
        r_semi.draw_text(&mut c, 520.0, yy + 10.0, "TABULAR FIGURES (GSUB tnum)", 13.0, 1.4, [32, 110, 168], true, false, false);
        let nums = ["111,111.11", "888,888.88", "2039-12-25"];
        for (i, n) in nums.iter().enumerate() {
            let ny = yy + 48.0 + i as f64 * 38.0;
            r_semi.draw_text(&mut c, 56.0, ny, n, 30.0, 0.0, [68, 80, 96], false, false, false);
            r_semi.draw_text(&mut c, 520.0, ny, n, 30.0, 0.0, [14, 24, 38], false, true, false);
        }
        r_bold.draw_text(&mut c, 940.0, yy + 86.0, "NUCLEAR ARSENAL", 38.0, 0.0, [18, 24, 34], true, false, false);
        r_bold.draw_text(&mut c, 940.0, yy + 132.0, "BLOCS & CHRONICLE", 38.0, 0.0, [18, 24, 34], true, false, false);

        let p = spec_dir.join("specimen_sizes_kerning.png");
        c.save_png(&p)?;
        println!("Rendered {}", p.display());
    }

    // 3. v0.200 Highlights (redesigned glyphs, currencies, Latin Ext-A, Romanian, distinct arrows)
    {
        let mut c = Canvas::new(1440, 780, [10, 15, 22]);
        c.fill_rect(56, 66, 1384, 67, [34, 48, 66]);
        c.fill_rect(56, 65, 260, 68, [225, 176, 98]);
        r_semi.draw_text(&mut c, 56.0, 48.0, "DAMOCLES SANS V0.200 — REDESIGNED GLYPHS, CURRENCIES, LATIN EXT-A & ARROWS", 16.0, 1.8, [225, 176, 98], true, false, false);

        let sections: &[(&str, &str, f64, [u8; 3])] = &[
            ("SMOOTH BÉZIER S/s/$ & REDESIGNED LATIN-1 / LIGATURES", "S  s  $  Þ  ß  ẞ  ð  §  ~  ˜  Æ  æ  Œ  œ  ﬁ  ﬂ", 56.0, [238, 245, 252]),
            ("GLOBAL CURRENCIES & MATH OPERATORS", "€  £  ¥  $  ¢  ¤  ₹  ₽  ₩  ₺  ₴  ₫   |   −  ≠  ≤  ≥  ±  ×  ÷  ‰", 44.0, [225, 176, 98]),
            ("LATIN EXTENDED-A & ROMANIAN (128/128 + 4/4)", "Ąą Ćć Čč Ďď Ěě Ğğ İı Łł Ńń Ňň Őő Řř Śś Şş Šš Ťť Űű Źź Żż Žž Șș Țț", 34.0, [160, 212, 245]),
            ("SMOOTH TILDES & COMPOSITE DIACRITICS (165 COMPOSITE)", "ÀÁÂÃÄÅ  Ç  ÈÉÊË  ÌÍÎÏ  Ñ  ÒÓÔÕÖØ  ÙÚÛÜ  ÝŸ  àáâãäå  éêë  ñ  öø  üÿ", 34.0, [215, 228, 242]),
            ("DISTINCT ARROWS SAMPLE (112/112 UNIQUE IN U+2190..U+21FF)", "← ↑ → ↓ ↔ ↕ ↖ ↗ ↘ ↙ ⇞ ⇟ ↯ ⇴ ⇶ ⇷ ⇸ ⇹ ⇺ ⇻ ⇼ ⇧ ⇮ ⇄ ⇆ ⇕ ⇐ ⇒ ⇔", 34.0, [130, 196, 228]),
        ];
        let mut yy = 128.0;
        for &(title, chars, px, col) in sections {
            r_reg.draw_text(&mut c, 56.0, yy, title, 12.0, 1.8, [110, 136, 162], true, false, false);
            r_semi.draw_text(&mut c, 56.0, yy + px + 14.0, chars, px, 0.0, col, true, false, false);
            c.fill_rect(56, (yy + px + 36.0) as i32, 1384, (yy + px + 37.0) as i32, [22, 32, 46]);
            yy += px + 84.0;
        }

        let p = spec_dir.join("specimen_v0200_highlights.png");
        c.save_png(&p)?;
        println!("Rendered {}", p.display());
    }

    // 4. Complete glyph map (all 481 mapped codepoints, SemiBold)
    {
        let cps: Vec<u32> = f_semi.cmap.keys().copied().collect();
        let cols = 16usize;
        let rows = (cps.len() + cols - 1) / cols;
        let cell_w = 84usize;
        let cell_h = 72usize;
        let pad_x = 48usize;
        let pad_y = 86usize;
        let w = pad_x * 2 + cols * cell_w;
        let h = pad_y + rows * cell_h + 40;
        let mut c = Canvas::new(w, h, [14, 19, 27]);
        let title = format!("Damocles Sans SemiBold v0.200 — {} Mapped Codepoints (ASCII, Latin-1, Ext-A, Romanian, Punct, Currencies, Arrows)", cps.len());
        r_semi.draw_text(&mut c, pad_x as f64, 52.0, &title, 18.0, 0.0, [228, 238, 248], true, false, false);

        for (i, &cp) in cps.iter().enumerate() {
            let r = i / cols;
            let col = i % cols;
            let x = (pad_x + col * cell_w) as i32;
            let y = (pad_y + r * cell_h) as i32;
            c.fill_rect(x, y, x + cell_w as i32 - 6, y + cell_h as i32 - 6, [18, 25, 35]);
            c.stroke_rect(x, y, x + cell_w as i32 - 6, y + cell_h as i32 - 6, [30, 42, 58]);
            if let Some(ch) = char::from_u32(cp) {
                let s = ch.to_string();
                let tw = r_semi.measure_text(&s, 29.0, 0.0, false, false, false);
                let gx = x as f64 + (cell_w as f64 - 6.0 - tw) * 0.5;
                r_semi.draw_text(&mut c, gx, y as f64 + 38.0, &s, 29.0, 0.0, [235, 244, 252], false, false, false);
            }
            let hex = format!("{cp:04X}");
            r_reg.draw_text(&mut c, x as f64 + 5.0, y as f64 + cell_h as f64 - 12.0, &hex, 9.0, 0.4, [92, 118, 145], false, true, false);
        }

        let p = spec_dir.join("specimen_glyph_map.png");
        c.save_png(&p)?;
        println!("Rendered {} ({} codepoints, {}x{})", p.display(), cps.len(), w, h);
    }

    Ok(())
}
