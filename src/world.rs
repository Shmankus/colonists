use crate::colonist::Colonist;
use crate::tile::{Tile, TileKind};
use enum_derived::Rand;
use rand::RngExt;
use std::collections::HashSet;

use std::collections::VecDeque;

const WIDTH: u64 = 1000;
const HEIGHT: u64 = 1000;

const TILE_SIZE: u64 = 30;

const HOR_TILES: u64 = WIDTH / TILE_SIZE;
const VER_TILES: u64 = HEIGHT / TILE_SIZE;

const DIRS_8: [(isize, isize); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

use std::cmp::Ordering;
use std::collections::BinaryHeap;

#[derive(Copy, Clone, Eq, PartialEq)]
struct Node {
    index: usize,
    f: u32, // Total estimated cost (g + h)
    g: u32, // Cost from start to this node
}

// Reverse ordering so BinaryHeap acts as a min-heap based on `f` cost (with `g` as tie-breaker)
impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        other.f.cmp(&self.f).then_with(|| self.g.cmp(&other.g))
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub struct World {
    pub window_width: u64,
    pub window_height: u64,
    pub rows: u64,
    pub cols: u64,

    pub tiles: Vec<Tile>,
}

impl World {
    pub fn new() -> Self {
        let rows = HOR_TILES as usize;
        let cols = VER_TILES as usize;

        let tiles = (0..rows)
            .flat_map(|y| {
                (0..cols).map(move |x| Tile {
                    x,
                    y,
                    kind: TileKind::Grass,
                })
            })
            .collect();

        Self {
            window_width: WIDTH,
            window_height: HEIGHT,
            rows: HOR_TILES,
            cols: VER_TILES,
            tiles,
        }
    }

    pub fn tile_from_coordinates(&self, x: u64, y: u64) -> Option<&Tile> {
        return Some(
            &self.tiles[((y.min(self.window_height - 1) / (self.window_height / self.rows))
                * self.cols
                + (x.min(self.window_width - 1) / (self.window_width / self.rows)))
                as usize],
        );
    }

    pub fn find_random_walkable(&self, rng: &mut rand::prelude::ThreadRng) -> Option<&Tile> {
        while true {
            let target = rng.random_range(0..self.tiles.len());
            if self.tiles[target].is_walkable() {
                return Some(&self.tiles[target]);
            }
        }

        return None;
    }

    pub fn randomize_world(&mut self) {
        for tile in &mut self.tiles {
            tile.randomize_kind();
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

        //  Fill background once
        pixels.fill(bg);

        //  Draw tiles
        let tile_w = w / self.rows as usize;
        let tile_h = h / self.cols as usize;

        for (idx, &tile) in self.tiles.iter().enumerate() {
            // grid coordinates of tiles from 1D array
            let tx = idx % self.rows as usize;
            let ty = idx / self.rows as usize;

            // start of tile in screen pixels
            let sx = tx * tile_w;
            let sy = ty * tile_h;

            //end of tile in screen pixels
            let ex = (sx + tile_w).min(w);
            let ey = (sy + tile_h).min(h);

            // Fill the rectangular area defined by (sx, sy) to (ex, ey)
            for y in sy..ey {
                let row_start = y * w + sx;
                pixels[row_start..row_start + (ex - sx)].fill(tile.color());
            }
        }

        // Draw tile borders (horizontal and vertical)
        for y in (0..h).step_by(tile_h.max(1)) {
            pixels[y * w..(y + 1) * w].fill(border);
        }
        for x in (0..w).step_by(tile_w.max(1)) {
            for y in 0..h {
                pixels[y * w + x] = border;
            }
        }

        // Draw each particle's box (clamped to screen bounds)
        for p in particles.iter() {
            let px = p.x.max(0.0) as usize + ((tile_w as u64 - p.size)/2) as usize;
            let py = p.y.max(0.0) as usize + ((tile_h as u64 - p.size)/2) as usize;
            let size = p.size.max(0) as usize;

            let x_start = px.min(w);
            let x_end = (px + size).min(w);
            let y_start = py.min(h);
            let y_end = (py + size).min(h);

            for y in y_start..y_end {
                let row_start = y * w;
                pixels[row_start + x_start..row_start + x_end].fill([0xff, 0xff, 0x00, 0xff]);
            }
        }
    }

    pub fn find_path(
        &self,
        start: (usize, usize),
        goal: (usize, usize),
    ) -> Option<Vec<(usize, usize)>> {
        let cols = self.cols as usize;
        let rows = self.rows as usize;
        let size = cols * rows;
        let start_idx = start.1 * cols + start.0;
        let goal_idx = goal.1 * cols + goal.0;

        if !self.tiles[start_idx].is_walkable() || !self.tiles[goal_idx].is_walkable() {
            return None;
        }

        let mut open_set = BinaryHeap::new();
        let mut g_score = vec![u32::MAX; size];
        let mut came_from = vec![usize::MAX; size];

        g_score[start_idx] = 0;
        open_set.push(Node {
            index: start_idx,
            f: Self::heuristic(start, goal),
            g: 0,
        });

        while let Some(current) = open_set.pop() {
            if current.index == goal_idx {
                let mut path = Vec::new();
                let mut curr = goal_idx;
                while curr != usize::MAX {
                    path.push((curr % cols, curr / cols));
                    if curr == start_idx {
                        break;
                    }
                    curr = came_from[curr];
                }
                path.reverse();
                return Some(path);
            }

            if current.g > g_score[current.index] {
                continue;
            }

            let cx = current.index % cols;
            let cy = current.index / cols;

            // (nx, ny, step_cost, is_diagonal)
            let neighbors = [
                (cx.wrapping_sub(1), cy, 10, false),
                (cx + 1, cy, 10, false),
                (cx, cy.wrapping_sub(1), 10, false),
                (cx, cy + 1, 10, false),
                (cx.wrapping_sub(1), cy.wrapping_sub(1), 14, true),
                (cx + 1, cy.wrapping_sub(1), 14, true),
                (cx.wrapping_sub(1), cy + 1, 14, true),
                (cx + 1, cy + 1, 14, true),
            ];

            for (nx, ny, cost, is_diagonal) in neighbors {
                if nx >= cols || ny >= rows {
                    continue;
                }

                let next_idx = ny * cols + nx;
                if !self.tiles[next_idx].is_walkable() {
                    continue;
                }

                // Prevent cutting corners around unwalkable tiles
                if is_diagonal {
                    let side1_walkable = self.tiles[cy * cols + nx].is_walkable();
                    let side2_walkable = self.tiles[ny * cols + cx].is_walkable();
                    if !side1_walkable || !side2_walkable {
                        continue;
                    }
                }

                let tentative_g = current.g + cost;

                if tentative_g < g_score[next_idx] {
                    came_from[next_idx] = current.index;
                    g_score[next_idx] = tentative_g;
                    let f = tentative_g + Self::heuristic((nx, ny), goal);
                    open_set.push(Node {
                        index: next_idx,
                        f,
                        g: tentative_g,
                    });
                }
            }
        }

        None
    }

    // Octile distance scaled by 10/14 to match step costs
    fn heuristic(a: (usize, usize), b: (usize, usize)) -> u32 {
        let dx = a.0.abs_diff(b.0) as u32;
        let dy = a.1.abs_diff(b.1) as u32;
        let (min, max) = if dx < dy { (dx, dy) } else { (dy, dx) };
        14 * min + 10 * (max - min)
    }

    pub fn find_nearest_tile_type(
        &self,
        start: (usize, usize),
        target: TileKind,
    ) -> Option<(usize, usize)> {
        let to_idx = |x: usize, y: usize| y * self.cols as usize + x;

        let mut queue = VecDeque::new();
        let mut visited = vec![false; self.cols as usize * self.rows as usize];

        visited[to_idx(start.0, start.1)] = true;
        queue.push_back(start);

        while let Some((x, y)) = queue.pop_front() {
            let curr_idx = to_idx(x, y);

            // Return the coordinates immediately on the first match
            if self.tiles[curr_idx].kind == target {
                return Some((x, y));
            }

            for (dx, dy) in DIRS_8 {
                let nx = x as isize + dx;
                let ny = y as isize + dy;

                if nx >= 0
                    && ny >= 0
                    && (nx as usize) < self.cols as usize
                    && (ny as usize) < self.rows as usize
                {
                    let nx = nx as usize;
                    let ny = ny as usize;
                    let next_idx = to_idx(nx, ny);

                    // Walkable if not visited and not a wall (1)
                    if !visited[next_idx] && self.tiles[next_idx].is_walkable() {
                        visited[next_idx] = true;
                        queue.push_back((nx, ny));
                    }
                }
            }
        }

        None
    }
}
