#![deny(clippy::all)]
#![forbid(unsafe_code)]

use error_iter::ErrorIter as _;
use log::error;
use pixels::{Error, Pixels, SurfaceTexture};
use rand::RngExt;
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

mod colonist;
use colonist::Colonist;

mod world;
use world::World;

/// How much simulated time one physics step covers (60 steps per second).
const PHYSICS_DT: Duration = Duration::from_micros(16_667);
/// Most real time we'll try to catch up on in one frame. Stops a long stall
/// (e.g. dragging the window) from triggering hundreds of physics steps at once.
const MAX_FRAME_TIME: Duration = Duration::from_millis(250);



const NUM_COLONISTS: u64 = 50;





struct Mouse {
    x: f64,
    y: f64,
    x_vel: f64,
    y_vel: f64,
    left_mouse_down: bool,
    left_mouse_pressed: bool,
}

fn main() -> Result<(), Error> {
    let mut rng: rand::prelude::ThreadRng = rand::rng();

    let world = World::new();

    // spawning random particles
    let mut colonists: Vec<Colonist> = Vec::with_capacity(NUM_COLONISTS as usize);
    let size = world.window_width / world.horizontal_tiles;

    let max_x = (world.window_width as f64 - size as f64).max(0.0);
    let max_y = (world.window_height as f64 - size as f64).max(0.0);

    for _ in 0..NUM_COLONISTS {
        let mut p = Colonist {
            size,
            x: rng.random_range(0.0..=max_x),
            y: rng.random_range(0.0..=max_y),
            stress: 0.0,
            destination: (0, 0),
            in_transit: false,
            move_speed: 15.0,
        };
        p.pick_random_dest(&mut rng, world.window_width, world.window_height);
        colonists.push(p);
    }
    println!("Particles Spawned: {}", colonists.len());

    // println!("Obstacles Spawned: {}", obstacles.len());

    let mut mouse = Mouse {
        x: 0.0,
        y: 0.0,
        x_vel: 0.0,
        y_vel: 0.0,
        left_mouse_down: false,
        left_mouse_pressed: false,
    };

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

    let mut dragged_obstacle: Option<(usize, f64, f64)> = None;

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
                    // Save current mouse x and y
                    if let Some((x, y)) = input.cursor() {
                        mouse.x = x as f64;
                        mouse.y = y as f64;
                    }
                    // left mouse button down
                    mouse.left_mouse_down = input.mouse_held(MouseButton::Left);
                    // left mouse button pressed
                    mouse.left_mouse_pressed = input.mouse_pressed(MouseButton::Left);
                    // closes app
                    if input.key_pressed(KeyCode::Escape) || input.close_requested() {
                        elwt.exit();
                        return;
                    }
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

                    if !mouse.left_mouse_down {
                        dragged_obstacle = None;
                    }

                    while accumulator >= PHYSICS_DT {
                        let dt = PHYSICS_DT.as_secs_f64();

                        let start = Instant::now();
                        for p in &mut colonists {
                            p.move_to_dest(dt);
                        }
                        world_physics_time += start.elapsed();

                        accumulator -= PHYSICS_DT;
                    }

                    let start = Instant::now();
                    world.draw(pixels.frame_mut(), &colonists, &[0x00, 0x44, 0x00, 0xff]);
                    draw_duration += start.elapsed();

                    let mut out = io::stdout().lock();
                    write!(
                        out,
                        "\r\x1b[Object: {:.2} Mouse_Held: {:.5} | World: {:.2}ms | P2P: {:.2}ms | \
                        Draw: {:.2}ms |",
                        // physics_steps,
                        obstacle_physics_time.as_secs_f64() * 1000.0,
                        mouse.left_mouse_down,
                        world_physics_time.as_secs_f64() * 1000.0,
                        particle_physics_time.as_secs_f64() * 1000.0,
                        draw_duration.as_secs_f64() * 1000.0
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
