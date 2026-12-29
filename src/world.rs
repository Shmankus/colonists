use crate::colonist::Colonist;
const WIDTH: u64 = 1000;
const HEIGHT: u64 = 1000;

const HOR_TILES: u64 = 50;
const VER_TILES: u64 = 50;

pub struct World {
    pub window_width: u64,
    pub window_height: u64,
    pub horizontal_tiles: u64,
    pub vertical_tiles: u64,
}

fn map_color(stress: f64, cold: [u8; 4], hot: [u8; 4]) -> [u8; 4] {
    let r1 = cold[0] as f32;
    let g1 = cold[1] as f32;
    let b1 = cold[2] as f32;
    let a1 = cold[3] as f32;

    let r2 = hot[0] as f32;
    let g2 = hot[1] as f32;
    let b2 = hot[2] as f32;
    let a2 = hot[3] as f32;

    let r = (r1 + (r2 - r1) * stress as f32).round() as u8;
    let g = (g1 + (g2 - g1) * stress as f32).round() as u8;
    let b = (b1 + (b2 - b1) * stress as f32).round() as u8;
    let a = (a1 + (a2 - a1) * stress as f32).round() as u8;

    return [r, g, b, a];
}

impl World {
    pub fn new() -> Self {
        Self {
            window_width: WIDTH,
            window_height: HEIGHT,

            horizontal_tiles: HOR_TILES,
            vertical_tiles: VER_TILES,
        }
    }

    /// Draw the `World` state to the frame buffer.
    ///
    /// Assumes the default texture format: `wgpu::TextureFormat::Rgba8UnormSrgb`
    pub fn draw(&self, frame: &mut [u8], particles: &[Colonist], color: &[u8; 4]) {
        let bg: [u8; 4] = [0x00, 0x00, 0x00, 0xff];
        let border: [u8; 4] = [0x44, 0x44, 0x44, 0xff];

        let w = self.window_width as usize;
        let h = self.window_height as usize;
        let pixels = frame.as_chunks_mut::<4>().0;

        // 1. Fill background once
        pixels.fill(bg);

        // 2. Draw tile borders (horizontal and vertical)
        let tile_w = w / self.vertical_tiles as usize;
        let tile_h = h / self.horizontal_tiles as usize;

        for y in (0..h).step_by(tile_h.max(1)) {
            let row_start = y * w;
            pixels[row_start..row_start + w].fill(border);
        }

        for y in 0..h {
            for x in (0..w).step_by(tile_w.max(1)) {
                pixels[y * w + x] = border;
            }
        }

        // 3. Draw each particle's box (clamped to screen bounds)
        for p in particles.iter() {
            let px = p.x.max(0.0) as usize;
            let py = p.y.max(0.0) as usize;
            let size = p.size.max(0) as usize;

            let x_start = px.min(w);
            let x_end = (px + size).min(w);
            let y_start = py.min(h);
            let y_end = (py + size).min(h);

            // Optional: wire up your `map_color` helper using `p.stress`
            let p_color = map_color(p.stress, *color, [0xff, 0x00, 0x00, 0xff]);

            for y in y_start..y_end {
                let row_start = y * w;
                pixels[row_start + x_start..row_start + x_end].fill(p_color);
            }
        }
    }
}
