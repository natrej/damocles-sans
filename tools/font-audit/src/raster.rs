//! 4x4 supersampled anti-aliased TrueType text rasterizer (supports composites, kern, GSUB tnum/liga).

use std::collections::HashMap;

use crate::png::Canvas;
use crate::ttf::Font;

pub struct FontRenderer<'a> {
    pub font: &'a Font<'a>,
    kern: HashMap<(u16, u16), i16>,
    tnum_map: HashMap<u16, u16>,
    liga_fi: Option<(u16, u16, u16)>,
    liga_fl: Option<(u16, u16, u16)>,
    contour_cache: Vec<Option<Vec<Vec<(f64, f64)>>>>,
}

impl<'a> FontRenderer<'a> {
    pub fn new(font: &'a Font<'a>) -> Self {
        let mut kern = HashMap::with_capacity(font.kern_pairs.len());
        for &(l, r, v) in &font.kern_pairs {
            kern.insert((l, r), v);
        }
        let mut tnum_map = HashMap::new();
        let mut liga_fi = None;
        let mut liga_fl = None;

        // Discover tnum alternates via post glyph names (`zero.tf`..`nine.tf`) & `fi`/`fl`
        let mut name_to_gid = HashMap::new();
        for (gid, name) in font.glyph_names.iter().enumerate() {
            name_to_gid.insert(name.as_str(), gid as u16);
        }
        for d in ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine"] {
            let tf_name = format!("{d}.tf");
            if let (Some(&src), Some(&dst)) = (name_to_gid.get(d), name_to_gid.get(tf_name.as_str())) {
                tnum_map.insert(src, dst);
            }
        }
        if let (Some(&fg), Some(&ig), Some(&fig)) = (name_to_gid.get("f"), name_to_gid.get("i"), name_to_gid.get("fi")) {
            liga_fi = Some((fg, ig, fig));
        }
        if let (Some(&fg), Some(&lg), Some(&flg)) = (name_to_gid.get("f"), name_to_gid.get("l"), name_to_gid.get("fl")) {
            liga_fl = Some((fg, lg, flg));
        }

        let contour_cache = vec![None; font.glyphs.len()];
        Self { font, kern, tnum_map, liga_fi, liga_fl, contour_cache }
    }

    fn flatten_glyph_uncached(&self, gid: u16, dx: f64, dy: f64, out: &mut Vec<Vec<(f64, f64)>>) {
        let Some(g) = self.font.glyphs.get(gid as usize) else { return };
        if g.is_composite {
            if let (Some(loca), Some(glyf)) = (self.font.tables.get(b"loca"), self.font.tables.get(b"glyf")) {
                let lb = &self.font.data[loca.offset as usize..loca.offset as usize + loca.length as usize];
                let gb = &self.font.data[glyf.offset as usize..glyf.offset as usize + glyf.length as usize];
                let get_off = |idx: usize| -> usize {
                    if self.font.head.index_to_loc_format == 0 {
                        (u16::from_be_bytes([lb[idx * 2], lb[idx * 2 + 1]]) as usize) * 2
                    } else {
                        u32::from_be_bytes([lb[idx * 4], lb[idx * 4 + 1], lb[idx * 4 + 2], lb[idx * 4 + 3]]) as usize
                    }
                };
                let s = get_off(gid as usize);
                let e = get_off(gid as usize + 1);
                if s + 10 <= e && e <= gb.len() {
                    let raw = &gb[s..e];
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
                        self.flatten_glyph_uncached(cgid, dx + cx, dy + cy, out);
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

    fn get_contours(&mut self, gid: u16) -> &Vec<Vec<(f64, f64)>> {
        if self.contour_cache[gid as usize].is_none() {
            let mut v = Vec::new();
            self.flatten_glyph_uncached(gid, 0.0, 0.0, &mut v);
            self.contour_cache[gid as usize] = Some(v);
        }
        self.contour_cache[gid as usize].as_ref().unwrap()
    }

    pub fn shape(&self, text: &str, use_tnum: bool, use_liga: bool) -> Vec<u16> {
        let mut gids: Vec<u16> = text
            .chars()
            .map(|ch| self.font.cmap.get(&(ch as u32)).copied().unwrap_or(0))
            .collect();
        if use_tnum {
            for g in &mut gids {
                if let Some(&tf) = self.tnum_map.get(g) {
                    *g = tf;
                }
            }
        }
        if use_liga {
            let mut out = Vec::with_capacity(gids.len());
            let mut i = 0;
            while i < gids.len() {
                if i + 1 < gids.len() {
                    if let Some((f, ii, fi)) = self.liga_fi {
                        if gids[i] == f && gids[i + 1] == ii {
                            out.push(fi);
                            i += 2;
                            continue;
                        }
                    }
                    if let Some((f, ll, fl)) = self.liga_fl {
                        if gids[i] == f && gids[i + 1] == ll {
                            out.push(fl);
                            i += 2;
                            continue;
                        }
                    }
                }
                out.push(gids[i]);
                i += 1;
            }
            gids = out;
        }
        gids
    }

    pub fn measure_text(&self, text: &str, px: f64, tracking: f64, use_kern: bool, use_tnum: bool, use_liga: bool) -> f64 {
        let scale = px / self.font.head.units_per_em as f64;
        let gids = self.shape(text, use_tnum, use_liga);
        let mut x = 0.0;
        let mut prev = None;
        for (idx, &gid) in gids.iter().enumerate() {
            if use_kern {
                if let Some(p) = prev {
                    if let Some(&kv) = self.kern.get(&(p, gid)) {
                        x += kv as f64 * scale;
                    }
                }
            }
            let adv = self.font.hmtx.get(gid as usize).map_or(0, |m| m.0);
            x += adv as f64 * scale;
            if idx + 1 < gids.len() {
                x += tracking;
            }
            prev = Some(gid);
        }
        x
    }

    pub fn draw_glyph_aa(&mut self, canvas: &mut Canvas, gid: u16, origin_x: f64, baseline_y: f64, px: f64, color: [u8; 3]) {
        let g = &self.font.glyphs[gid as usize];
        if g.number_of_contours == 0 {
            return;
        }
        let scale = px / self.font.head.units_per_em as f64;
        let x0 = (origin_x + g.x_min as f64 * scale).floor() as i32 - 1;
        let x1 = (origin_x + g.x_max as f64 * scale).ceil() as i32 + 1;
        let y0 = (baseline_y - g.y_max as f64 * scale).floor() as i32 - 1;
        let y1 = (baseline_y - g.y_min as f64 * scale).ceil() as i32 + 1;
        if x1 <= 0 || y1 <= 0 || x0 >= canvas.width as i32 || y0 >= canvas.height as i32 {
            return;
        }

        let contours = self.get_contours(gid).clone();
        const SS: usize = 4; // 4x4 supersampling
        let inv_ss = 1.0 / SS as f64;
        let inv_total = 1.0 / (SS * SS) as f32;

        // Scratch buffer of winding crossings for a single subpixel scanline
        let mut events: Vec<(f64, i32)> = Vec::with_capacity(32);

        for py in y0.max(0)..y1.min(canvas.height as i32) {
            let mut row_cov = vec![0u8; (x1.min(canvas.width as i32) - x0.max(0)).max(0) as usize];
            let xa = x0.max(0);
            let xb = x1.min(canvas.width as i32);
            if xa >= xb { continue; }

            for sy in 0..SS {
                let scan_y_px = py as f64 + (sy as f64 + 0.5) * inv_ss;
                let fy = (baseline_y - scan_y_px) / scale;
                events.clear();
                for poly in &contours {
                    for i in 0..poly.len().saturating_sub(1) {
                        let (ax, ay) = poly[i];
                        let (bx, by) = poly[i + 1];
                        if (ay <= fy && by > fy) || (by <= fy && ay > fy) {
                            let t = (fy - ay) / (by - ay);
                            let ix = ax + t * (bx - ax);
                            let dir = if by > ay { 1 } else { -1 };
                            events.push((origin_x + ix * scale, dir));
                        }
                    }
                }
                if events.is_empty() { continue; }
                events.sort_unstable_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

                let mut wn = 0i32;
                let mut prev_x = 0.0;
                for &(ex, dir) in &events {
                    if wn != 0 && ex > prev_x {
                        // Accumulate subpixel hits for each covered pixel column
                        let c0 = ((prev_x - xa as f64) * SS as f64).ceil() as i32;
                        let c1 = ((ex - xa as f64) * SS as f64).floor() as i32;
                        let max_c = (row_cov.len() * SS) as i32 - 1;
                        let s_lo = c0.max(0);
                        let s_hi = c1.min(max_c);
                        if s_lo <= s_hi {
                            for sx in s_lo..=s_hi {
                                row_cov[(sx as usize) / SS] += 1;
                            }
                        }
                    }
                    wn += dir;
                    prev_x = ex;
                }
            }

            for (i, &hits) in row_cov.iter().enumerate() {
                if hits > 0 {
                    canvas.blend_px(xa + i as i32, py, color, hits as f32 * inv_total);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_text(
        &mut self,
        canvas: &mut Canvas,
        x: f64,
        baseline_y: f64,
        text: &str,
        px: f64,
        tracking: f64,
        color: [u8; 3],
        use_kern: bool,
        use_tnum: bool,
        use_liga: bool,
    ) {
        let scale = px / self.font.head.units_per_em as f64;
        let gids = self.shape(text, use_tnum, use_liga);
        let mut cx = x;
        let mut prev = None;
        for &gid in &gids {
            if use_kern {
                if let Some(p) = prev {
                    if let Some(&kv) = self.kern.get(&(p, gid)) {
                        cx += kv as f64 * scale;
                    }
                }
            }
            self.draw_glyph_aa(canvas, gid, cx, baseline_y, px, color);
            let adv = self.font.hmtx.get(gid as usize).map_or(0, |m| m.0);
            cx += adv as f64 * scale + tracking;
            prev = Some(gid);
        }
    }
}
