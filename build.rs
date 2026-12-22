use std::fs;
use std::path::Path;

fn sd_rounded_box(px: f32, py: f32, bx: f32, by: f32, r: f32) -> f32 {
    let qx = px.abs() - bx + r;
    let qy = py.abs() - by + r;
    let out = (qx.max(0.0).hypot(qy.max(0.0))) + qx.max(qy).min(0.0) - r;
    out
}

fn sd_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let pax = px - ax;
    let pay = py - ay;
    let bax = bx - ax;
    let bay = by - ay;
    let h = ((pax * bax + pay * bay) / (bax * bax + bay * bay)).clamp(0.0, 1.0);
    (pax - bax * h).hypot(pay - bay * h)
}

fn blend(dst: [f32; 4], src: [f32; 4], alpha: f32) -> [f32; 4] {
    let a = (src[3] * alpha).clamp(0.0, 1.0);
    let inv = 1.0 - a;
    [
        src[0] * a + dst[0] * inv,
        src[1] * a + dst[1] * inv,
        src[2] * a + dst[2] * inv,
        (a + dst[3] * inv).clamp(0.0, 1.0),
    ]
}

fn sample_icon(u: f32, v: f32) -> [f32; 4] {
    // u, v in [-1.0, 1.0]
    let mut col = [0.0_f32; 4];

    // iOS Squircle body
    let d_sq = sd_rounded_box(u, v, 0.90, 0.90, 0.40);
    if d_sq < 0.02 {
        let cov = ((-d_sq) / 0.02).clamp(0.0, 1.0);
        // Subtle Apple pearl vertical gradient
        let t = ((v + 0.90) / 1.80).clamp(0.0, 1.0);
        let bg = [
            1.0 - t * 0.065,
            1.0 - t * 0.055,
            1.0 - t * 0.025,
            1.0,
        ];
        col = blend(col, bg, cov);

        // Subtle inner rim
        let rim = (1.0 - ((d_sq + 0.018).abs() / 0.022)).clamp(0.0, 1.0);
        col = blend(col, [0.80, 0.83, 0.90, 0.55], rim * cov);

        // Three iOS colored dots + sleek bars
        let rows: [(f32, [f32; 4], f32); 3] = [
            (-0.40, [0.00, 0.48, 1.00, 1.0], 0.54), // iOS Blue
            (0.00, [1.00, 0.58, 0.00, 1.0], 0.54),  // iOS Orange
            (0.40, [1.00, 0.23, 0.19, 1.0], 0.34),  // iOS Red
        ];

        for (ry, dot_col, bar_end) in rows {
            // Dot
            let d_dot = (u + 0.46).hypot(v - ry) - 0.125;
            if d_dot < 0.025 {
                let c = ((-d_dot) / 0.025).clamp(0.0, 1.0);
                col = blend(col, dot_col, c * cov);
            }
            // Capsule bar
            let d_bar = sd_segment(u, v, -0.18, ry, bar_end, ry) - 0.058;
            if d_bar < 0.022 {
                let c = ((-d_bar) / 0.022).clamp(0.0, 1.0);
                col = blend(col, [0.76, 0.79, 0.85, 1.0], c * cov);
            }
        }
    }

    // Floating iOS Green Checkmark Badge at bottom-right
    let bx = 0.48_f32;
    let by = 0.48_f32;
    let d_ring = (u - bx).hypot(v - by) - 0.36;
    if d_ring < 0.025 {
        let c = ((-d_ring) / 0.025).clamp(0.0, 1.0);
        col = blend(col, [1.0, 1.0, 1.0, 1.0], c);
    }
    let d_badge = (u - bx).hypot(v - by) - 0.30;
    if d_badge < 0.025 {
        let c = ((-d_badge) / 0.025).clamp(0.0, 1.0);
        col = blend(col, [0.20, 0.78, 0.35, 1.0], c);
    }
    // Crisp white checkmark inside green badge
    let c1 = sd_segment(u, v, bx - 0.13, by + 0.01, bx - 0.03, by + 0.11);
    let c2 = sd_segment(u, v, bx - 0.03, by + 0.11, bx + 0.14, by - 0.09);
    let d_chk = c1.min(c2) - 0.045;
    if d_chk < 0.022 {
        let c = ((-d_chk) / 0.022).clamp(0.0, 1.0);
        col = blend(col, [1.0, 1.0, 1.0, 1.0], c);
    }

    col
}

fn render_rgba(size: u32) -> Vec<u8> {
    let mut out = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0_f32; 4];
            // 2x2 supersampling
            for sy in 0..2 {
                for sx in 0..2 {
                    let fx = (x as f32 + (sx as f32 + 0.5) * 0.5) / size as f32;
                    let fy = (y as f32 + (sy as f32 + 0.5) * 0.5) / size as f32;
                    let s = sample_icon(fx * 2.0 - 1.0, fy * 2.0 - 1.0);
                    for i in 0..4 {
                        acc[i] += s[i] * 0.25;
                    }
                }
            }
            let idx = ((y * size + x) * 4) as usize;
            out[idx] = (acc[0].clamp(0.0, 1.0) * 255.0).round() as u8;
            out[idx + 1] = (acc[1].clamp(0.0, 1.0) * 255.0).round() as u8;
            out[idx + 2] = (acc[2].clamp(0.0, 1.0) * 255.0).round() as u8;
            out[idx + 3] = (acc[3].clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
    out
}

fn encode_ico_frame(size: u32, rgba: &[u8]) -> Vec<u8> {
    let mut buf = Vec::new();
    let row_bytes = size * 4;
    let mask_row_bytes = ((size + 31) / 32) * 4;
    let img_bytes = row_bytes * size + mask_row_bytes * size;

    // BITMAPINFOHEADER (40 bytes)
    buf.extend_from_slice(&40u32.to_le_bytes());
    buf.extend_from_slice(&(size as i32).to_le_bytes());
    buf.extend_from_slice(&((size * 2) as i32).to_le_bytes()); // height * 2 for ICO
    buf.extend_from_slice(&1u16.to_le_bytes()); // planes
    buf.extend_from_slice(&32u16.to_le_bytes()); // 32bpp BGRA
    buf.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    buf.extend_from_slice(&img_bytes.to_le_bytes());
    buf.extend_from_slice(&0i32.to_le_bytes());
    buf.extend_from_slice(&0i32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());
    buf.extend_from_slice(&0u32.to_le_bytes());

    // Bottom-up BGRA pixels
    for y in (0..size).rev() {
        for x in 0..size {
            let idx = ((y * size + x) * 4) as usize;
            buf.push(rgba[idx + 2]); // B
            buf.push(rgba[idx + 1]); // G
            buf.push(rgba[idx]);     // R
            buf.push(rgba[idx + 3]); // A
        }
    }
    // AND mask (all zeros since 32-bit alpha channel is used)
    buf.resize(buf.len() + (mask_row_bytes * size) as usize, 0);
    buf
}

fn write_ico(path: &Path) {
    let sizes: [u32; 3] = [128, 64, 32];
    let frames: Vec<(u32, Vec<u8>)> = sizes
        .iter()
        .map(|&s| (s, encode_ico_frame(s, &render_rgba(s))))
        .collect();

    let mut ico = Vec::new();
    // ICONDIR
    ico.extend_from_slice(&0u16.to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes()); // type = ICO
    ico.extend_from_slice(&(frames.len() as u16).to_le_bytes());

    let mut offset = 6u32 + (frames.len() as u32) * 16;
    for (s, data) in &frames {
        let dim = if *s >= 256 { 0u8 } else { *s as u8 };
        ico.push(dim);
        ico.push(dim);
        ico.push(0);
        ico.push(0);
        ico.extend_from_slice(&1u16.to_le_bytes());
        ico.extend_from_slice(&32u16.to_le_bytes());
        ico.extend_from_slice(&(data.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in &frames {
        ico.extend_from_slice(data);
    }

    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, ico);
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let ico_path = Path::new("assets/app.ico");
    write_ico(ico_path);

    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/app.ico");
        let _ = res.compile();
    }
}
