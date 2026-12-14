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

