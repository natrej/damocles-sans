mod audit;
mod png;
mod raster;
mod specimen;
mod ttf;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use audit::{audit_font, AuditReport, Severity};
use ttf::parse_font;

fn collect_ttfs(args: &[String]) -> Vec<PathBuf> {
    if args.len() > 1 {
        return args[1..].iter().map(PathBuf::from).collect();
    }
    let dir = Path::new("dist");
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("ttf"))
                .collect()
        })
        .unwrap_or_default();
    paths.sort();
    paths
}

fn print_report(r: &AuditReport) {
    let fails = r.findings.iter().filter(|f| f.severity == Severity::Fail).count();
    let warns = r.findings.iter().filter(|f| f.severity == Severity::Warn).count();
    let passes = r.findings.iter().filter(|f| f.severity == Severity::Pass).count();

    println!("\n=== {} (weight={}, {:.1} KB) ===", r.file_name, r.stats.weight_class, r.stats.file_bytes as f64 / 1024.0);
    println!(
        "    glyphs={} (composite={}, empty={})  cmap={}  kern={}  GPOS={} GSUB={} GDEF={} gasp={} hint={}",
        r.stats.num_glyphs,
        r.stats.composite_glyphs,
        r.stats.empty_glyphs,
        r.stats.cmap_count,
        r.stats.kern_pairs,
        if r.stats.has_gpos { "Y" } else { "N" },
        if r.stats.has_gsub { "Y" } else { "N" },
        if r.stats.has_gdef { "Y" } else { "N" },
        if r.stats.has_gasp { "Y" } else { "N" },
        if r.stats.has_hinting { "Y" } else { "N" },
    );
    println!("    summary: {fails} FAIL, {warns} WARN, {passes} PASS");

    for sev in [Severity::Fail, Severity::Warn, Severity::Info, Severity::Pass] {
        for f in r.findings.iter().filter(|f| f.severity == sev) {
            println!("  [{:<4}] {:<10} {}", f.severity.label(), f.category, f.message);
        }
    }
}

fn compare_fonts(path_a: &Path, path_b: &Path) -> ExitCode {
    let data_a = match fs::read(path_a) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Error reading {}: {e}", path_a.display());
            return ExitCode::FAILURE;
        }
    };
    let data_b = match fs::read(path_b) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Error reading {}: {e}", path_b.display());
            return ExitCode::FAILURE;
        }
    };
    let fa = match parse_font(&data_a) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error parsing {}: {e}", path_a.display());
            return ExitCode::FAILURE;
        }
    };
    let fb = match parse_font(&data_b) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error parsing {}: {e}", path_b.display());
            return ExitCode::FAILURE;
        }
    };

    let mut diffs = 0usize;
    let name_a = path_a.file_name().and_then(|s| s.to_str()).unwrap_or("A");
    let name_b = path_b.file_name().and_then(|s| s.to_str()).unwrap_or("B");

    if fa.cmap.len() != fb.cmap.len() || fa.cmap != fb.cmap {
        let only_a: Vec<u32> = fa.cmap.keys().filter(|k| !fb.cmap.contains_key(k)).copied().collect();
        let only_b: Vec<u32> = fb.cmap.keys().filter(|k| !fa.cmap.contains_key(k)).copied().collect();
        if !only_a.is_empty() || !only_b.is_empty() {
            println!("DIFF cmap keys: only_a={:?} only_b={:?}", only_a, only_b);
            diffs += 1;
        }
    }

    let mut adv_diffs = 0usize;
    let mut bbox_diffs = 0usize;
    let mut max_bbox_delta = 0i32;
    let mut contour_diffs = 0usize;
    for (&cp, &gid_a) in &fa.cmap {
        if let Some(&gid_b) = fb.cmap.get(&cp) {
            let ma = fa.hmtx.get(gid_a as usize).copied();
            let mb = fb.hmtx.get(gid_b as usize).copied();
            if ma != mb {
                adv_diffs += 1;
                if adv_diffs <= 5 {
                    println!("  hmtx diff U+{cp:04X}: A={ma:?} B={mb:?}");
                }
            }
            let ga = &fa.glyphs[gid_a as usize];
            let gb = &fb.glyphs[gid_b as usize];
            if ga.number_of_contours != gb.number_of_contours {
                contour_diffs += 1;
                if contour_diffs <= 5 {
                    println!("  contour diff U+{cp:04X}: A={} B={}", ga.number_of_contours, gb.number_of_contours);
                }
            }
            let d = (ga.x_min as i32 - gb.x_min as i32)
                .abs()
                .max((ga.y_min as i32 - gb.y_min as i32).abs())
                .max((ga.x_max as i32 - gb.x_max as i32).abs())
                .max((ga.y_max as i32 - gb.y_max as i32).abs());
            if d > 0 {
                bbox_diffs += 1;
                max_bbox_delta = max_bbox_delta.max(d);
                if bbox_diffs <= 5 {
                    println!(
                        "  bbox diff U+{cp:04X} (Δ={d}): A=[{},{}..{},{}] B=[{},{}..{},{}]",
                        ga.x_min, ga.y_min, ga.x_max, ga.y_max,
                        gb.x_min, gb.y_min, gb.x_max, gb.y_max,
                    );
                }
            }
        }
    }

    let kern_diff = fa.kern_pairs.len() != fb.kern_pairs.len()
        || fa.kern_pairs.iter().collect::<std::collections::BTreeSet<_>>()
            != fb.kern_pairs.iter().collect::<std::collections::BTreeSet<_>>();

    if adv_diffs > 0 || contour_diffs > 0 || kern_diff || max_bbox_delta > 1 {
        diffs += adv_diffs + contour_diffs + usize::from(kern_diff) + usize::from(max_bbox_delta > 1);
    }

    println!(
        "COMPARE {name_a} vs {name_b}: glyphs={}/{} cmap={}/{} hmtx_diffs={adv_diffs} contour_diffs={contour_diffs} bbox_diffs={bbox_diffs}(maxΔ={max_bbox_delta}u) kern_match={} -> {}",
        fa.maxp.num_glyphs,
        fb.maxp.num_glyphs,
        fa.cmap.len(),
        fb.cmap.len(),
        !kern_diff,
        if diffs == 0 { "PARITY OK" } else { "DIFFS FOUND" }
    );
    if diffs == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn flatten_glyph(font: &ttf::Font, gid: u16, dx: f64, dy: f64, out: &mut Vec<Vec<(f64, f64)>>) {
    let Some(g) = font.glyphs.get(gid as usize) else { return };
    if g.is_composite {
        // Parse component offsets directly from glyf bytes isn't stored in GlyphData; read from table
        if let (Some(loca), Some(glyf)) = (font.tables.get(b"loca"), font.tables.get(b"glyf")) {
            let lbytes = &font.data[loca.offset as usize..loca.offset as usize + loca.length as usize];
            let gbytes = &font.data[glyf.offset as usize..glyf.offset as usize + glyf.length as usize];
            let get_off = |idx: usize| -> usize {
                if font.head.index_to_loc_format == 0 {
                    (u16::from_be_bytes([lbytes[idx * 2], lbytes[idx * 2 + 1]]) as usize) * 2
                } else {
                    u32::from_be_bytes([lbytes[idx * 4], lbytes[idx * 4 + 1], lbytes[idx * 4 + 2], lbytes[idx * 4 + 3]]) as usize
                }
            };
            let s = get_off(gid as usize);
            let e = get_off(gid as usize + 1);
            if s + 10 <= e && e <= gbytes.len() {
                let raw = &gbytes[s..e];
                let mut pos = 10;
                loop {
                    if pos + 4 > raw.len() { break; }
                    let flags = u16::from_be_bytes([raw[pos], raw[pos + 1]]);
                    let cgid = u16::from_be_bytes([raw[pos + 2], raw[pos + 3]]);
                    pos += 4;
                    let (cx, cy) = if flags & 0x0001 != 0 {
                        let ax = i16::from_be_bytes([raw[pos], raw[pos + 1]]) as f64;
                        let ay = i16::from_be_bytes([raw[pos + 2], raw[pos + 3]]) as f64;
                        pos += 4;
                        (ax, ay)
                    } else {
                        let ax = raw[pos] as i8 as f64;
                        let ay = raw[pos + 1] as i8 as f64;
                        pos += 2;
                        (ax, ay)
                    };
                    if flags & 0x0008 != 0 { pos += 2; }
                    else if flags & 0x0040 != 0 { pos += 4; }
                    else if flags & 0x0080 != 0 { pos += 8; }
                    flatten_glyph(font, cgid, dx + cx, dy + cy, out);
                    if flags & 0x0020 == 0 { break; }
                }
            }
        }
        return;
    }
    for c in &g.contours {
        let n = c.len();
        if n < 2 { continue; }
        let mut exp = Vec::with_capacity(n * 2);
        for i in 0..n {
            let p = c[i];
            let nxt = c[(i + 1) % n];
            exp.push((p.x as f64 + dx, p.y as f64 + dy, p.on_curve));
            if !p.on_curve && !nxt.on_curve {
                exp.push(((p.x as f64 + nxt.x as f64) * 0.5 + dx, (p.y as f64 + nxt.y as f64) * 0.5 + dy, true));
            }
        }
        let s0 = exp.iter().position(|p| p.2).unwrap_or(0);
        let m = exp.len();
        let mut poly = vec![(exp[s0].0, exp[s0].1)];
        let mut i = 1;
        while i <= m {
            let cur = exp[(s0 + i) % m];
            if cur.2 {
                poly.push((cur.0, cur.1));
                i += 1;
            } else {
                let prev = *poly.last().unwrap();
                let end = exp[(s0 + i + 1) % m];
                for s in 1..=8 {
                    let t = s as f64 / 8.0;
                    let mt = 1.0 - t;
                    poly.push((
                        mt * mt * prev.0 + 2.0 * mt * t * cur.0 + t * t * end.0,
                        mt * mt * prev.1 + 2.0 * mt * t * cur.1 + t * t * end.1,
                    ));
                }
                i += 2;
            }
        }
        out.push(poly);
    }
}

fn winding_inside(px: f64, py: f64, contours: &[Vec<(f64, f64)>]) -> bool {
    let mut wn = 0i32;
    for poly in contours {
        for i in 0..poly.len().saturating_sub(1) {
            let (x1, y1) = poly[i];
            let (x2, y2) = poly[i + 1];
            if y1 <= py {
                if y2 > py && (x2 - x1) * (py - y1) - (px - x1) * (y2 - y1) > 0.0 {
                    wn += 1;
                }
            } else if y2 <= py && (x2 - x1) * (py - y1) - (px - x1) * (y2 - y1) < 0.0 {
                wn -= 1;
            }
        }
    }
    wn != 0
}

fn preview_glyphs(path: &Path, chars: &str) -> ExitCode {
    let data = match fs::read(path) {
        Ok(d) => d,
        Err(e) => { eprintln!("Error reading {}: {e}", path.display()); return ExitCode::FAILURE; }
    };
    let font = match parse_font(&data) {
        Ok(f) => f,
        Err(e) => { eprintln!("Error parsing {}: {e}", path.display()); return ExitCode::FAILURE; }
    };
    let (w, h) = (32usize, 32usize);
    for ch in chars.chars() {
        let Some(&gid) = font.cmap.get(&(ch as u32)) else {
            println!("=== '{ch}' (U+{:04X}) MISSING ===", ch as u32);
            continue;
        };
        let g = &font.glyphs[gid as usize];
        let mut contours = Vec::new();
        flatten_glyph(&font, gid, 0.0, 0.0, &mut contours);
        let pad = 40.0;
        let x0 = (g.x_min as f64).min(0.0) - pad;
        let x1 = (g.x_max as f64).max(400.0) + pad;
        let y0 = (g.y_min as f64).min(-200.0) - pad;
        let y1 = (g.y_max as f64).max(860.0) + pad;
        let scale = (y1 - y0).max(x1 - x0);
        let cx = (x0 + x1) * 0.5;
        let cy = (y0 + y1) * 0.5;
        let pts: usize = g.contours.iter().map(|c| c.len()).sum();
        println!(
            "=== '{ch}' (U+{:04X}, gid={gid}, {}, pts={pts}, bbox=[{},{}..{},{}], adv={}) ===",
            ch as u32,
            if g.is_composite { "composite" } else { "simple" },
            g.x_min, g.y_min, g.x_max, g.y_max,
            font.hmtx.get(gid as usize).map_or(0, |m| m.0),
        );
        for row in (0..h).step_by(2).rev() {
            let mut line = String::with_capacity(w);
            for col in 0..w {
                let px = cx + ((col as f64 + 0.5) / w as f64 - 0.5) * scale;
                let py_top = cy + ((row as f64 + 1.5) / h as f64 - 0.5) * scale;
                let py_bot = cy + ((row as f64 + 0.5) / h as f64 - 0.5) * scale;
                let t = winding_inside(px, py_top, &contours);
                let b = winding_inside(px, py_bot, &contours);
                line.push(match (t, b) {
                    (true, true) => '█',
                    (true, false) => '▀',
                    (false, true) => '▄',
                    (false, false) => ' ',
                });
            }
            println!("{line}");
        }
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() == 4 && args[1] == "--compare" {
        return compare_fonts(Path::new(&args[2]), Path::new(&args[3]));
    }
    if args.len() == 4 && args[1] == "--preview" {
        return preview_glyphs(Path::new(&args[2]), &args[3]);
    }
    if args.len() >= 2 && args[1] == "--specimens" {
        let mut dir = Path::new("dist");
        let mut scale = 2.0_f64;
        let mut i = 2usize;
        while i < args.len() {
            if args[i] == "--scale" {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("Error: --scale requires a numeric argument");
                    return ExitCode::FAILURE;
                };
                scale = match val.parse::<f64>() {
                    Ok(v) => v,
                    Err(_) => {
                        eprintln!("Error: invalid --scale value '{val}'");
                        return ExitCode::FAILURE;
                    }
                };
                i += 2;
            } else {
                dir = Path::new(&args[i]);
                i += 1;
            }
        }
        return match specimen::render_all(dir, scale) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("Error rendering specimens: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let mut strict = false;
    let mut file_args = vec![args[0].clone()];
    for a in &args[1..] {
        if a == "--strict" {
            strict = true;
        } else {
            file_args.push(a.clone());
        }
    }
    let paths = collect_ttfs(&file_args);
    if paths.is_empty() {
        eprintln!("No .ttf files found (pass paths as args or run from repo root with dist/*.ttf)");
        return ExitCode::FAILURE;
    }

    let mut total_fails = 0usize;
    let mut total_warns = 0usize;
    let mut reports = Vec::new();

    for path in &paths {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("?").to_string();
        let data = match fs::read(path) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("Error reading {}: {e}", path.display());
                return ExitCode::FAILURE;
            }
        };
        let font = match parse_font(&data) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("Error parsing {}: {e}", path.display());
                return ExitCode::FAILURE;
            }
        };
        let rep = audit_font(&name, &font);
        total_fails += rep.findings.iter().filter(|f| f.severity == Severity::Fail).count();
        total_warns += rep.findings.iter().filter(|f| f.severity == Severity::Warn).count();
        print_report(&rep);
        reports.push(rep);
    }

    println!("\n=== FAMILY SUMMARY ({} fonts) ===", reports.len());
    println!(
        "{:<28} {:>5} {:>6} {:>5} {:>5} {:>7} {:>6} {:>5}",
        "File", "Wt", "Glyphs", "Ovrlp", "Poly", "Pts", "Kern", "Dups"
    );
    for rep in &reports {
        let s = &rep.stats;
        println!(
            "{:<28} {:>5} {:>6} {:>5} {:>5} {:>7} {:>6} {:>5}",
            rep.file_name, s.weight_class, s.num_glyphs, s.overlapping_glyphs, s.polygonized_glyphs, s.total_points, s.kern_pairs, s.duplicate_shape_groups
        );
    }
    println!("\nTotal findings across family: {total_fails} FAIL, {total_warns} WARN");
    if strict && total_fails > 0 {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
