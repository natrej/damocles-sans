//! Zero-dependency RGB PNG encoder with Sub filtering + fixed-Huffman LZ77 deflate (RFC 1951).

use std::fs;
use std::path::Path;

pub struct Canvas {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>, // RGB row-major, 3 bytes per pixel
}

impl Canvas {
    pub fn new(width: usize, height: usize, bg: [u8; 3]) -> Self {
        let mut pixels = Vec::with_capacity(width * height * 3);
        for _ in 0..(width * height) {
            pixels.extend_from_slice(&bg);
        }
        Self { width, height, pixels }
    }

    #[inline]
    pub fn blend_px(&mut self, x: i32, y: i32, color: [u8; 3], alpha: f32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 || alpha <= 0.0 {
            return;
        }
        let a = alpha.clamp(0.0, 1.0);
        let idx = (y as usize * self.width + x as usize) * 3;
        for c in 0..3 {
            let dst = self.pixels[idx + c] as f32;
            let src = color[c] as f32;
            self.pixels[idx + c] = (dst + (src - dst) * a).round().clamp(0.0, 255.0) as u8;
        }
    }

    pub fn fill_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 3]) {
        let xa = x0.max(0);
        let ya = y0.max(0);
        let xb = x1.min(self.width as i32);
        let yb = y1.min(self.height as i32);
        for y in ya..yb {
            let row = y as usize * self.width * 3;
            for x in xa..xb {
                let i = row + x as usize * 3;
                self.pixels[i] = color[0];
                self.pixels[i + 1] = color[1];
                self.pixels[i + 2] = color[2];
            }
        }
    }

    pub fn stroke_rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: [u8; 3]) {
        self.fill_rect(x0, y0, x1, y0 + 1, color);
        self.fill_rect(x0, y1 - 1, x1, y1, color);
        self.fill_rect(x0, y0, x0 + 1, y1, color);
        self.fill_rect(x1 - 1, y0, x1, y1, color);
    }

    pub fn save_png(&self, path: &Path) -> Result<(), String> {
        // Apply PNG Sub filter (type 1) to every row for massive zero runs on flat backgrounds
        let row_bytes = self.width * 3;
        let mut raw = Vec::with_capacity((row_bytes + 1) * self.height);
        for y in 0..self.height {
            raw.push(1); // Sub filter
            let row = &self.pixels[y * row_bytes..(y + 1) * row_bytes];
            for i in 0..row_bytes {
                let left = if i >= 3 { row[i - 3] } else { 0 };
                raw.push(row[i].wrapping_sub(left));
            }
        }

        let compressed = zlib_compress_fixed(&raw);
        let mut png = Vec::with_capacity(compressed.len() + 128);
        png.extend_from_slice(&[137, 80, 78, 71, 13, 10, 26, 10]);

        let mut ihdr = Vec::with_capacity(13);
        ihdr.extend_from_slice(&(self.width as u32).to_be_bytes());
        ihdr.extend_from_slice(&(self.height as u32).to_be_bytes());
        ihdr.push(8); // bit depth
        ihdr.push(2); // color type RGB
        ihdr.push(0); // compression
        ihdr.push(0); // filter
        ihdr.push(0); // interlace
        write_chunk(&mut png, b"IHDR", &ihdr);
        write_chunk(&mut png, b"IDAT", &compressed);
        write_chunk(&mut png, b"IEND", &[]);

        fs::write(path, png).map_err(|e| format!("Failed writing {}: {e}", path.display()))
    }
}

fn write_chunk(out: &mut Vec<u8>, tag: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let start = out.len();
    out.extend_from_slice(tag);
    out.extend_from_slice(data);
    let crc = crc32(&out[start..]);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn adler32(data: &[u8]) -> u32 {
    let mut a = 1u32;
    let mut b = 0u32;
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

struct BitWriter {
    buf: Vec<u8>,
    cur: u32,
    bits: u8,
}

impl BitWriter {
    fn new() -> Self {
        Self { buf: Vec::new(), cur: 0, bits: 0 }
    }
    #[inline]
    fn put_lsb(&mut self, val: u32, n: u8) {
        self.cur |= val << self.bits;
        self.bits += n;
        while self.bits >= 8 {
            self.buf.push((self.cur & 0xFF) as u8);
            self.cur >>= 8;
            self.bits -= 8;
        }
    }
    #[inline]
    fn put_msb(&mut self, val: u32, n: u8) {
        // Reverse bits for Huffman codes (RFC 1951 §3.1.1)
        let mut r = 0u32;
        for i in 0..n {
            r = (r << 1) | ((val >> i) & 1);
        }
        self.put_lsb(r, n);
    }
    fn finish(mut self) -> Vec<u8> {
        if self.bits > 0 {
            self.buf.push((self.cur & 0xFF) as u8);
        }
        self.buf
    }
}

fn write_lit(bw: &mut BitWriter, sym: u16) {
    // Fixed Huffman literal/length codes (RFC 1951 §3.2.6)
    if sym <= 143 {
        bw.put_msb(0b0011_0000 + sym as u32, 8);
    } else if sym <= 255 {
        bw.put_msb(0b1_1001_0000 + (sym as u32 - 144), 9);
    } else if sym <= 279 {
        bw.put_msb(sym as u32 - 256, 7);
    } else {
        bw.put_msb(0b1100_0000 + (sym as u32 - 280), 8);
    }
}

fn write_match(bw: &mut BitWriter, length: usize, dist: usize) {
    const LEN_BASE: [u16; 29] = [
        3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31,
        35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258,
    ];
    const LEN_EXTRA: [u8; 29] = [
        0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2,
        3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
    ];
    const DIST_BASE: [u16; 30] = [
        1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193,
        257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
    ];
    const DIST_EXTRA: [u8; 30] = [
        0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6,
        7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13,
    ];

    let mut li = 28;
    for i in 0..28 {
        if (length as u16) < LEN_BASE[i + 1] {
            li = i;
            break;
        }
    }
    write_lit(bw, 257 + li as u16);
    if LEN_EXTRA[li] > 0 {
        bw.put_lsb(length as u32 - LEN_BASE[li] as u32, LEN_EXTRA[li]);
    }

    let mut di = 29;
    for i in 0..29 {
        if (dist as u16) < DIST_BASE[i + 1] {
            di = i;
            break;
        }
    }
    bw.put_msb(di as u32, 5);
    if DIST_EXTRA[di] > 0 {
        bw.put_lsb(dist as u32 - DIST_BASE[di] as u32, DIST_EXTRA[di]);
    }
}

fn zlib_compress_fixed(data: &[u8]) -> Vec<u8> {
    let mut bw = BitWriter::new();
    bw.put_lsb(1, 1); // BFINAL = 1
    bw.put_lsb(1, 2); // BTYPE = 01 (fixed Huffman)

    // Fast hash table LZ77 (3-byte key -> last index)
    let mut head = vec![u32::MAX; 32768];
    let n = data.len();
    let mut pos = 0usize;
    while pos < n {
        let mut best_len = 0usize;
        let mut best_dist = 0usize;
        if pos + 3 <= n {
            // Fast RLE check first (distance 1 or 3 dominates Sub-filtered RGB backgrounds!)
            for cand_dist in [3usize, 1usize] {
                if pos >= cand_dist {
                    let max_l = (n - pos).min(258);
                    let mut l = 0usize;
                    while l < max_l && data[pos + l] == data[pos + l - cand_dist] {
                        l += 1;
                    }
                    if l > best_len {
                        best_len = l;
                        best_dist = cand_dist;
                    }
                }
            }
            if best_len < 64 {
                let h = (((data[pos] as usize) << 10) ^ ((data[pos + 1] as usize) << 5) ^ data[pos + 2] as usize) & 32767;
                let prev = head[h];
                head[h] = pos as u32;
                if prev != u32::MAX {
                    let p = prev as usize;
                    let dist = pos - p;
                    if dist >= 1 && dist <= 32768 {
                        let max_l = (n - pos).min(258);
                        let mut l = 0usize;
                        while l < max_l && data[pos + l] == data[p + l] {
                            l += 1;
                        }
                        if l > best_len {
                            best_len = l;
                            best_dist = dist;
                        }
                    }
                }
            }
        }
        if best_len >= 3 {
            write_match(&mut bw, best_len, best_dist);
            pos += best_len;
        } else {
            write_lit(&mut bw, data[pos] as u16);
            pos += 1;
        }
    }
    write_lit(&mut bw, 256); // End of block

    let deflate = bw.finish();
    let mut out = Vec::with_capacity(deflate.len() + 6);
    out.push(0x78); // CMF: DEFLATE, 32K window
    out.push(0x01); // FLG: fastest, valid check bits (0x7801 % 31 == 0)
    out.extend_from_slice(&deflate);
    out.extend_from_slice(&adler32(data).to_be_bytes());
    out
}
