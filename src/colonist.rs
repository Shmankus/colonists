use crate::World;
use rand::RngExt;
#[derive(Clone, PartialEq, Copy)]
pub struct Colonist {
    pub x: f64,
    pub y: f64,
    pub size: u64,
    pub stress: f64,
    pub in_transit: bool,
    pub destination: (u64, u64),
    pub move_speed: f64, // pixels per second
}

fn step_toward(current: (f64, f64), target: (u64, u64), speed: f64) -> (f64, f64) {
    let dx = target.0 as f64 - current.0 as f64;
    let dy = target.1 as f64 - current.1 as f64;
    let dist = (dx * dx + dy * dy).sqrt();

    // Snap directly to target if within one step
    if dist <= speed || dist == 0.0 {
        return (target.0 as f64, target.1 as f64);
    }

    let nx = dx / dist;
    let ny = dy / dist;

    (current.0 + nx * speed, current.1 + ny * speed)
}

impl Colonist {
    /// Move the particle one step and bounce it off the walls.
    pub fn move_to_dest(&mut self, dt: f64) {
        let speed = self.move_speed * dt;
        let movement = step_toward(
            (self.x, self.y),
            (self.destination.0, self.destination.1),
            speed,
        );
        self.x = movement.0;
        self.y = movement.1;

        if (self.destination.0 as f64 - self.x).abs() <= f64::EPSILON
            && (self.destination.1 as f64 - self.y).abs() <= f64::EPSILON
        {
            self.in_transit = false;
        }
    }

    pub fn pick_random_dest(&mut self, rng: &mut rand::prelude::ThreadRng, world: &World) {
        if !self.in_transit {
            let x_tile = rng.random_range(0..world.vertical_tiles);
            let y_tile = rng.random_range(0..world.horizontal_tiles);

            let tile_width = world.window_width / world.vertical_tiles;
            let tile_height = world.window_height / world.horizontal_tiles;
            let x_dest = tile_width * x_tile + tile_width / 2;
            let y_dest = tile_height * y_tile + tile_height / 2;
            let x_dest = x_dest.saturating_sub(self.size / 2);
            let y_dest = y_dest.saturating_sub(self.size / 2);

            self.destination = (x_dest, y_dest);
            self.in_transit = true;
        }
    }

    pub fn live(&mut self, dt: f64, rng: &mut rand::prelude::ThreadRng, world: &World) {
        self.move_to_dest(dt);
        self.pick_random_dest(rng, world);

    }
}

// fn particle_to_mouse_physics(
//     &mut self,
//     particles: &mut [Particle],
//     mousePos: (f32, f32),
//     dt: f64,
// ) {
// }
