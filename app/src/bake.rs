//! Drawing per-texel values into the layout made by `unwrap`, and PNG output.
use glam::Vec2;

pub struct Image {
    pub size: u32,
    pub rgba: Vec<u8>,
}

/// Fill the texels whose centres lie in a triangle. `shade` gets the triangle
/// and the barycentric weights of the texel centre.
/// Returns the image, which texels were drawn, and how many were drawn twice.
pub fn draw(size: u32, corners: &[[Vec2; 3]], mut shade: impl FnMut(usize, [f32; 3]) -> [u8; 4]) -> (Image, Vec<bool>, usize) {
    let n = size as usize;
    let mut rgba = vec![0u8; n * n * 4];
    let mut drawn = vec![false; n * n];
    let mut twice = 0;
    for (f, [a, b, c]) in corners.iter().enumerate() {
        let area = (*b - *a).perp_dot(*c - *a);
        if area.abs() < 1e-12 { continue; }
        let low = a.min(*b).min(*c).floor().max(Vec2::ZERO);
        let high = a.max(*b).max(*c).ceil().min(Vec2::splat(size as f32 - 1.));
        for y in low.y as usize..=high.y as usize {
            for x in low.x as usize..=high.x as usize {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let w = [(*b - p).perp_dot(*c - p) / area, (*c - p).perp_dot(*a - p) / area, (*a - p).perp_dot(*b - p) / area];
                // Edges shared by two faces are drawn by both; the slack closes hairline gaps.
                if w.iter().any(|&v| v < -1e-4) { continue; }
                let i = y * n + x;
                if drawn[i] && w.iter().all(|&v| v > 0.02) { twice += 1; }
                drawn[i] = true;
                rgba[4 * i..4 * i + 4].copy_from_slice(&shade(f, w));
            }
        }
    }
    // Texel centres miss faces thinner than a texel (a whisker) and the tips of slivers:
    // every face also colours the still empty texels along its edges.
    for (f, corners) in corners.iter().enumerate() {
        for k in 0..3 {
            let (from, to) = (corners[k], corners[(k + 1) % 3]);
            let steps = ((to - from).length() * 2.).ceil().max(1.) as usize;
            for step in 0..=steps {
                let t = step as f32 / steps as f32;
                let p = from.lerp(to, t);
                if p.min_element() < 0. || p.max_element() >= size as f32 { continue; }
                let i = p.y as usize * n + p.x as usize;
                if drawn[i] { continue; }
                let mut w = [0.; 3];
                w[k] = 1. - t;
                w[(k + 1) % 3] = t;
                drawn[i] = true;
                rgba[4 * i..4 * i + 4].copy_from_slice(&shade(f, w));
            }
        }
    }
    (Image { size, rgba }, drawn, twice)
}

/// Spread drawn texels outwards by `passes` texels, so that filtering and
/// mip levels at a chart's edge read the chart's own values.
pub fn spread(image: &mut Image, drawn: &mut [bool], passes: u32) {
    let n = image.size as usize;
    for _ in 0..passes {
        let before = drawn.to_vec();
        for y in 0..n {
            for x in 0..n {
                if before[y * n + x] { continue; }
                let mut sum = [0u32; 4];
                let mut count = 0;
                for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)] {
                    let (u, v) = (x as i32 + dx, y as i32 + dy);
                    if u < 0 || v < 0 || u >= n as i32 || v >= n as i32 || !before[v as usize * n + u as usize] { continue; }
                    let j = 4 * (v as usize * n + u as usize);
                    for k in 0..4 { sum[k] += image.rgba[j + k] as u32; }
                    count += 1;
                }
                if count > 0 {
                    let i = y * n + x;
                    for k in 0..4 { image.rgba[4 * i + k] = ((sum[k] + count / 2) / count) as u8; }
                    drawn[i] = true;
                }
            }
        }
    }
}

/// CRC-32 as PNG and gzip use it.
pub(crate) fn crc(bytes: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in bytes {
        c ^= b as u32;
        for _ in 0..8 { c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 }; }
    }
    !c
}

/// An RGBA PNG. The pixel data is stored without compression: the file is
/// zipped again inside the package it ships in.
pub fn png(image: &Image) -> Vec<u8> {
    png_rows(image, |_| {})
}

// Map the outgoing scanline in place. No second atlas or changes to the shared bake.
pub(crate) fn png_rows(image: &Image, map: impl Fn(&mut [u8])) -> Vec<u8> {
    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend((data.len() as u32).to_be_bytes());
        let start = out.len();
        out.extend(kind);
        out.extend(data);
        let sum = crc(&out[start..]);
        out.extend(sum.to_be_bytes());
    }
    let n = image.size as usize;
    let mut raw = Vec::with_capacity(n * (n * 4 + 1));
    for row in image.rgba.chunks_exact(n * 4) {
        raw.push(0);
        let start = raw.len();
        raw.extend(row);
        map(&mut raw[start..]);
    }
    let mut data = vec![0x78, 0x01];
    let mut blocks = raw.chunks(65535).peekable();
    while let Some(block) = blocks.next() {
        data.push(blocks.peek().is_none() as u8);
        data.extend((block.len() as u16).to_le_bytes());
        data.extend((!(block.len() as u16)).to_le_bytes());
        data.extend(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &v in &raw { a = (a + v as u32) % 65521; b = (b + a) % 65521; }
    data.extend((b << 16 | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut header = Vec::new();
    header.extend(image.size.to_be_bytes());
    header.extend(image.size.to_be_bytes());
    header.extend([8, 6, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    chunk(&mut out, b"IDAT", &data);
    chunk(&mut out, b"IEND", &[]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec2;

    #[test]
    fn two_triangles_fill_a_square_once_and_spread_past_it() {
        let quad = [[vec2(2., 2.), vec2(10., 2.), vec2(10., 10.)], [vec2(2., 2.), vec2(10., 10.), vec2(2., 10.)]];
        let (mut image, mut drawn, twice) = draw(16, &quad, |f, w| [f as u8 * 100 + 50, (w[0] * 255.) as u8, 0, 255]);
        // 8 x 8 texel centres inside, and the texels under the far edges.
        assert_eq!(drawn.iter().filter(|&&d| d).count(), 81);
        assert_eq!(twice, 0);
        spread(&mut image, &mut drawn, 2);
        assert_eq!(drawn.iter().filter(|&&d| d).count(), 169);
        assert_eq!(image.rgba[4 * (16 + 1) + 3], 255);
    }

    #[test]
    fn png_has_valid_checksums() {
        let image = Image { size: 2, rgba: vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 9, 9, 9, 255] };
        let file = png(&image);
        assert_eq!(&file[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&file[12..16], b"IHDR");
        // The empty IEND chunk always carries this checksum.
        assert_eq!(&file[file.len() - 8..], b"IEND\xae\x42\x60\x82");
        // One stored block: 2 rows of 9 bytes, then the Adler-32 of those bytes.
        let idat = &file[8 + 25 + 8..file.len() - 16];
        assert_eq!(&idat[..7], &[0x78, 0x01, 1, 18, 0, !18u8, 0xff]);
        assert_eq!(idat.len(), 2 + 5 + 18 + 4);
    }
}
