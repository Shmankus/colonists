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
    pub path: Vec<(usize, usize)>,
    pub path_step: usize,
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

        // Calculate the tile's pixel-space target and move toward it for this frame.
        let speed = self.move_speed * dt;
        let target = (
            (gx as u64 * (world.window_width / world.rows)) as u64,
            (gy as u64 * (world.window_height / world.cols)) as u64,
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

    pub fn live(&mut self, dt: f64, rng: &mut rand::prelude::ThreadRng, world: &World) {
        // Find and begin a new path when the colonist is not already traveling.
        if !self.in_transit {
            self.path = world
                .find_path(
                    self.get_tile_coords(world),
                    (5, 5),
                )
                .unwrap_or_else(|| vec![(0, 0)]);
            self.path_step = 0;
            self.in_transit = true;
        }

        // Advance along the active path for this update.
        self.move_to_dest(dt, world);
    }
}
