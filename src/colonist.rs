use crate::TileKind;
use crate::World;
use rand::RngExt;
#[derive(Clone, PartialEq)]
pub struct Colonist {
    pub x: f64,
    pub y: f64,
    pub size: u64,
    pub stress: f64,
    pub in_transit: bool,
    pub move_speed: f64, // pixels per second
    pub effective_speed: f64, // pixels per second
    pub path: Vec<(usize, usize)>,
    pub path_step: usize,
    pub food: i16,
    pub alive: bool,
}

fn step_toward(current: (f64, f64), target: (u64, u64), speed: f64) -> (f64, f64) {
    let dx = target.0 as f64 - current.0 as f64;
    let dy = target.1 as f64 - current.1 as f64;
    let dist = (dx * dx + dy * dy).sqrt();

    // Snap directly to the target if it is reached within this movement step.
    if dist <= speed || dist == 0.0 {
        return (target.0 as f64, target.1 as f64);
    }

    let nx = dx / dist;
    let ny = dy / dist;

    (current.0 + nx * speed, current.1 + ny * speed)
}

impl Colonist {
    pub fn get_tile_coords(&mut self, world: &World) -> (usize, usize) {
        // Convert the colonist's pixel position into its current world tile.
        return (
            (self.x as u64 / (world.window_width / world.rows)) as usize,
            (self.y as u64 / (world.window_width / world.rows)) as usize,
        );
    }

    pub fn move_to_dest(&mut self, dt: f64, world: &World) {
        // Do nothing unless the colonist is currently following a path.
        if !self.in_transit {
            return;
        }

        // Get the next tile in the path, or finish the trip if the path is exhausted.
        let Some(&(gx, gy)) = self.path.get(self.path_step) else {
            self.in_transit = false;
            self.path.clear();
            self.path_step = 0;
            return;
        };

        //Calculate current occupying tile speed based on 4 corners of the colonist's position. // fix corner detection on non-tile sized npcs
        let tile_w = (world.window_width / world.cols) as f64;
        let tile_h = (world.window_height / world.rows) as f64;
        // top left
        let col = (self.x / tile_w as f64) as usize;
        let row = (self.y / tile_h as f64) as usize;
        let tile_idx_tl = row * world.cols as usize + col;
        let speed_mod_tl = world.tiles[tile_idx_tl].speed_modifier();
        //top right
        let col = ((self.x + tile_w - 1.0) / tile_w as f64) as usize;
        let row = (self.y / tile_h as f64) as usize;
        let tile_idx_tr = row * world.cols as usize + col;
        let speed_mod_tr = world.tiles[tile_idx_tr].speed_modifier();
        //bottom left
        let col = (self.x / tile_w as f64) as usize;
        let row = ((self.y + tile_h - 1.0) / tile_h as f64) as usize;
        let tile_idx_bl = row * world.cols as usize + col;
        let speed_mod_bl = world.tiles[tile_idx_bl].speed_modifier();
        //bottom right
        let col = ((self.x + tile_w - 1.0) / tile_w as f64) as usize;
        let row = ((self.y + tile_h - 1.0) / tile_h as f64) as usize;
        let tile_idx_br = row * world.cols as usize + col;
        let speed_mod_br = world.tiles[tile_idx_br].speed_modifier();

        let speed = self.move_speed
            * dt
            * speed_mod_tl
                .min(speed_mod_tr)
                .min(speed_mod_bl)
                .min(speed_mod_br);
        self.effective_speed = speed / dt;

        // Calculate the tile's pixel-space target and move toward it for this frame.
        let target = (
            (gx as u64 * (world.window_width / world.cols)) as u64,
            (gy as u64 * (world.window_height / world.rows)) as u64,
        );
        let (nx, ny) = step_toward((self.x, self.y), target, speed);
        self.x = nx;
        self.y = ny;

        // Snap to the waypoint once close enough, then advance to the next path step.
        if (target.0 as f64 - self.x).hypot(target.1 as f64 - self.y) <= 0.05 {
            self.x = target.0 as f64;
            self.y = target.1 as f64;
            self.path_step += 1;

            // Clear the completed path and stop transit after reaching the final waypoint.
            if self.path_step >= self.path.len() {
                self.in_transit = false;
                self.path.clear();
                self.path_step = 0;
            }
        }
    }

    pub fn live(&mut self, dt: f64, rng: &mut rand::prelude::ThreadRng, world: &World, tick: u32) {
        // Find and begin a new path when the colonist is not already traveling.

        if self.food <= 0 {
            self.alive = false;
        }

        if tick % 60 == 0 {
            self.food -= 1;
        }

        if !self.in_transit {
            while true {
                print!("{:?}", self.path);
                let valid_tile = world.find_random_walkable(rng).unwrap_or(&world.tiles[0]);
                let mut path =
                    world.find_path(self.get_tile_coords(world), (valid_tile.x, valid_tile.y));

                if self.food < 50 {
                    let food_tile = world
                        .find_nearest_tile_type(self.get_tile_coords(world), TileKind::Food)
                        .unwrap_or((0, 0));
                    path = world.find_path(self.get_tile_coords(world), (food_tile.0, food_tile.1));
                } else {
                }

                if path.is_some() {
                    self.path = path.unwrap();
                    self.path_step = 0;
                    self.in_transit = true;
                    return;
                }
            }
        }

        // Advance along the active path for this update.
        self.move_to_dest(dt, world);
    }
}
