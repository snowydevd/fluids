mod fluid_cube;

use fluid_cube::*;

fn main() {
    let size: usize = 2;
    let dt: f32 = 0.01;
    let diff: f32 = 5.0;
    let visc: f32 = 0.5;

    let fc = FluidCube::new(size, dt, diff, visc);
}