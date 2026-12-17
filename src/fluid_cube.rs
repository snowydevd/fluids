use crate::solver::{
    advect,
    diffuse,
    project,
    Campo
};

const ITER_DIFFUSE: usize = 4;
const ITER_PROJECT: usize = 20;

pub struct FluidCube {
    pub size: usize,  
    pub dt: f32,
    pub diff: f32,
    pub visc: f32,
    
    pub s: Vec<f32>,
    pub density: Vec<f32>,

    pub v_x: Vec<f32>,
    pub v_y: Vec<f32>,
    pub v_z: Vec<f32>,

    pub v_x0: Vec<f32>,
    pub v_y0: Vec<f32>,
    pub v_z0: Vec<f32>,
}


impl FluidCube {
    pub fn new(
        size: usize,
        dt: f32,
        diff: f32,
        visc: f32,
    ) -> Self {
        let total = size * size * size;

        Self {
            size: size,
            dt: dt,
            diff: diff,
            visc: visc,
            
            s: vec![0.0; total],
            density: vec![0.0; total],

            v_x: vec![0.0; total],
            v_y: vec![0.0; total],
            v_z: vec![0.0; total],

            v_x0: vec![0.0; total],
            v_y0: vec![0.0; total], 
            v_z0: vec![0.0; total],
        }
    }

    pub fn ix(&self, x: usize, y: usize, z: usize) -> usize {
        x + y * self.size + z * self.size * self.size
    }

    pub fn step(&mut self) {
        let n = self.size;
        let dt = self.dt;

        // Viscocidad
        diffuse(Campo::Velx, &mut self.v_x0, &self.v_x, self.visc, dt, ITER_DIFFUSE, n);
        diffuse(Campo::Vely, &mut self.v_y0, &self.v_y, self.visc, dt, ITER_DIFFUSE, n);
        diffuse(Campo::Velz, &mut self.v_z0, &self.v_z, self.visc, dt, ITER_DIFFUSE, n);

        // limpiar divergencia de v_*0
        project(
            &mut self.v_x0, &mut self.v_y0, &mut self.v_z0,
            &mut self.v_x, &mut self.v_y,
            ITER_PROJECT, n,
        );

        // auto adveccion
        advect(Campo::Velx, &mut self.v_x, &self.v_x0, &self.v_x0, &self.v_y0, &self.v_z0, dt, n);
        advect(Campo::Vely, &mut self.v_y, &self.v_y0, &self.v_x0, &self.v_y0, &self.v_z0, dt, n);
        advect(Campo::Velz, &mut self.v_z, &self.v_z0, &self.v_x0, &self.v_y0, &self.v_z0, dt, n);
   
        // limpiar divergencia de v_*
        project(
            &mut self.v_x, &mut self.v_y, &mut self.v_z,
            &mut self.v_x0, &mut self.v_y0,
            ITER_PROJECT, n,
        );

        // Densidad
        diffuse(Campo::Escalar, &mut self.s, &self.density, self.diff, dt, ITER_DIFFUSE, n);

        advect(Campo::Escalar, &mut self.density, &self.s,&self.v_x, &self.v_y, &self.v_z, dt, n);
    }

    pub fn add_density(&mut self, x: usize, y: usize, z: usize, amount: f32) {
        let idx = self.ix(x, y, z);
        self.density[idx] += amount;
    }

    pub fn add_velocity(&mut self, x: usize, y: usize, z: usize, amount_x: f32, amount_y: f32, amount_z: f32) {
        let idx = self.ix(x, y, z);
        self.v_x[idx] += amount_x;
        self.v_y[idx] += amount_y;
        self.v_z[idx] += amount_z;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_origen_es_cero() {
        let cubo = FluidCube::new(4, 0.1, 0.0, 0.0);
        assert_eq!(cubo.ix(0, 0, 0), 0);
    }

    #[test]
    fn la_ultima_celda_es_total_menos_uno() {
        let cubo = FluidCube::new(4, 0.1, 0.0, 0.0);
        assert_eq!(cubo.ix(3, 3, 3), 4 * 4 * 4 - 1);
    }
}

