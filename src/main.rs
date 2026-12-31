#![deny(clippy::all)]
#![forbid(unsafe_code)]

use error_iter::ErrorIter as _;
use log::error;
use pixels::{Error, Pixels, SurfaceTexture};
use std::io::{self, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::dpi::LogicalSize;
use winit::event::MouseButton;
use winit::event::{Event, WindowEvent};
use winit::event_loop::EventLoop;
use winit::keyboard::KeyCode;
use winit::window::Window;
use winit_input_helper::WinitInputHelper;

mod tile;
use tile::TileKind;

mod colonist;
use colonist::Colonist;

mod world;
use world::World;

/// How much simulated time one physics step covers (60 steps per second).
const TICK_MICROS: u64 = 16_667;
const PHYSICS_DT: Duration = Duration::from_micros(TICK_MICROS);
const tps: u32 = 1_000_000 / TICK_MICROS as u32; // ~59.9988
/// Most real time we'll try to catch up on in one frame. Stops a long stall
/// (e.g. dragging the window) from triggering hundreds of physics steps at once.
const MAX_FRAME_TIME: Duration = Duration::from_millis(250);

const NUM_COLONISTS: u64 = 1;

struct Mouse {
    x: u64,
    y: u64,
    left_mouse_down: bool,
    left_mouse_pressed: bool,
}

fn main() -> Result<(), Error> {
    let mut rng: rand::prelude::ThreadRng = rand::rng();
    let mut world = World::new();
    world.randomize_world();

    let closest = world
        .find_nearest_tile_type(
            ((world.cols / 2) as usize, (world.rows / 2) as usize),
            TileKind::Food,
        )
        .unwrap();

    println!("Closest food from center is: {:?}", closest);

    let mut mouse = Mouse {
        x: 0,
        y: 0,
        left_mouse_down: false,
        left_mouse_pressed: false,
    };

    // spawning random particles
    let mut colonists: Vec<Colonist> = Vec::with_capacity(NUM_COLONISTS as usize);
    let tile_width = world.window_width / world.cols;
    let tile_height = world.window_height / world.rows;
    let size = (tile_width.min(tile_height) as f64 * 0.2) as u64;

    let max_x = (world.window_width as f64 - size as f64).max(0.0);
    let max_y = (world.window_height as f64 - size as f64).max(0.0);

    for i in 0..NUM_COLONISTS {
        let valid_tile = world
            .find_random_walkable(&mut rng)
            .unwrap_or(&world.tiles[0]);

        let mut p = Colonist {
            size,
            x: (valid_tile.x as u64 * (world.window_width / world.cols)) as f64,
            y: (valid_tile.y as u64 * (world.window_height / world.rows)) as f64,
            stress: 0.0,
            in_transit: false,
            move_speed: 55.0,
            effective_speed: 55.0,
            path: vec![(0, 0)],
            path_step: 0,
            food: 100,
            alive: true,
        };
        // p.pick_random_dest(&mut rng, &world);
        colonists.push(p);
    }

    println!("Particles Spawned: {}", colonists.len());

    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    let mut input = WinitInputHelper::new();
    let window = {
        let size = LogicalSize::new(world.window_width as f64, world.window_height as f64);
        #[allow(deprecated)]
        Arc::new(
            event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("Hello Pixels")
                        .with_inner_size(size)
                        .with_min_inner_size(size),
                )
                .unwrap(),
        )
    };

    let mut pixels = {
        let window_size = window.inner_size();
        let surface_texture = SurfaceTexture::new(window_size.width, window_size.height, &window);
        Pixels::new(
            world.window_width as u32,
            world.window_height as u32,
            surface_texture,
        )?
    };

    // Fixed-timestep bookkeeping: real time that has passed but hasn't been simulated yet.
    let mut last_frame = Instant::now();
    let mut accumulator = Duration::ZERO;
    let mut tick: u32 = 0;

    #[allow(deprecated)]
    let res = event_loop.run(|event, elwt| {
        match event {
            Event::Resumed => {}
            Event::NewEvents(_) => input.step(),
            Event::AboutToWait => input.end_step(),
            Event::DeviceEvent { event, .. } => {
                input.process_device_event(&event);
            }
            Event::WindowEvent { event, .. } => {
                if input.process_window_event(&event) {
                    if input.key_pressed(KeyCode::Escape) || input.close_requested() {
                        elwt.exit();
                        return;
                    }
                    if let Some((x, y)) = input.cursor() {
                        mouse.x = x as u64;
                        mouse.y = y as u64;
                    }
                    // left mouse button down
                    mouse.left_mouse_down = input.mouse_held(MouseButton::Left);
                    // left mouse button pressed
                    mouse.left_mouse_pressed = input.mouse_pressed(MouseButton::Left);
                    // closes app
                }

                // Draw the current frame
                if event == WindowEvent::RedrawRequested {
                    // Add the real time since the last frame to the accumulator
                    let now = Instant::now();
                    accumulator += (now - last_frame).min(MAX_FRAME_TIME);
                    last_frame = now;

                    let mut world_physics_time = Duration::ZERO;
                    let mut particle_physics_time = Duration::ZERO;
                    let mut obstacle_physics_time = Duration::ZERO;
                    let mut draw_duration = Duration::ZERO;
                    // let mut physics_steps = 0u32;

                    while accumulator >= PHYSICS_DT {
                        let dt = PHYSICS_DT.as_secs_f64();

                        let start = Instant::now();
                        for p in &mut colonists {
                            p.live(dt, &mut rng, &world, tick);
                        }
                        world_physics_time += start.elapsed();
                        tick += 1;
                        accumulator -= PHYSICS_DT;
                    }

                    let start = Instant::now();
                    world.draw(pixels.frame_mut(), &colonists, &[0x00, 0x44, 0x00, 0xff]);
                    draw_duration += start.elapsed();
                    if mouse.left_mouse_pressed {
                        print!("{:?}", world.tile_from_coordinates(mouse.x, mouse.y));
                    }

                    // removes dead from vector
                    colonists.retain(|colonist| colonist.alive);

                    let mut out = io::stdout().lock();
                    write!(
                        out,
                        "\r\x1b  [Tick {:.2} | Effective_Speed {:.2} |  Food {:.2}]",
                        // physics_steps,
                        tick,
                        colonists[0].effective_speed,
                        colonists[0].food,
                    )
                    .ok();
                    let _ = out.flush();

                    if let Err(err) = pixels.render() {
                        log_error("pixels.render", err);
                        elwt.exit();
                        return;
                    }

                    // Ask for the next frame
                    window.request_redraw();
                }
            }
            _ => {}
        }
    });
    res.map_err(|e| Error::UserDefined(Box::new(e)))
}

fn log_error<E: std::error::Error + 'static>(method_name: &str, err: E) {
    error!("{method_name}() failed: {err}");
    for source in err.sources().skip(1) {
        error!("  Caused by: {source}");
    }
}
