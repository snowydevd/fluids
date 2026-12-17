mod fluid_cube;
mod solver;

use fluid_cube::*;
use solver::*;
use minifb::*;

const SIZE: usize = 32;
const SCALE: usize = 16;
const HEIGHT: usize = SIZE * SCALE;
const TINT: f32 = 50.0;
const STRENGTH: f32 = 2.0;


fn pixel_to_cell(mx: f32, my: f32) -> (usize, usize) {
    let i = (mx as usize / SCALE).clamp(1, SIZE - 2);
    let row = (my as usize / SCALE).clamp(1, SIZE - 2);
    let j = SIZE - 1 - row;
    (i, j)
}

fn draw_cut(fc: &FluidCube, buffer: &mut [u32], z:usize) {
    for py in 0..HEIGHT {
        for px in 0..HEIGHT {
            let i = px / SCALE;
            let j = SIZE - 1 - py / SCALE;
            let d = fc.density[fc.ix(i, j, z)];
            let g = (d.clamp(0.0, 1.0) * 255.0) as u32;
            buffer[px + py * HEIGHT] = (g << 16) | (g << 8) | g; // gris: mismo valor en R, G y B
        }
    }
}

fn main() {
    let size: usize = 32;
    let dt: f32 = 0.1;
    let diff: f32 = 0.0001;
    let visc: f32 = 0.0001;

    let mut fc = FluidCube::new(size, dt, diff, visc);
    let z = SIZE / 2;
    let dt0 = dt * (SIZE - 2) as f32;

    // ventana
    let mut window = Window::new("Fluidos", HEIGHT, HEIGHT, WindowOptions::default()).expect("no se abrio la ventana");
    window.set_target_fps(60);
    let mut buffer = vec![0u32; HEIGHT * HEIGHT];
    let mut mouse_prev: Option<(f32, f32)> = None;

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let mouse = window.get_mouse_pos(MouseMode::Discard);
        if let Some((mx, my)) = mouse {
            if window.get_mouse_down(MouseButton::Left) {
                let (i, j) = pixel_to_cell(mx, my);
                fc.add_density(i, j, z, TINT);
                
                if let Some((ax, ay)) = mouse_prev {
                    let vx = (mx - ax) / SCALE as f32 / dt0 * STRENGTH;
                    let vy = -(my - ay) / SCALE as f32 / dt0 * STRENGTH;
                    fc.add_velocity(i, j, z, vx, vy, 0.0);
                }
            }
        }

        mouse_prev = mouse;

        fc.step();
        draw_cut(&fc, &mut buffer, z);
        window.update_with_buffer(&buffer, HEIGHT, HEIGHT);
    }

}