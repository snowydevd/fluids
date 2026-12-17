#[derive(Clone, Copy, PartialEq)]
pub enum Campo {
    Escalar,
    Velx,
    Vely,
    Velz
}

// indice 1D de una celda (x,y,z) Es una funcion libre, no un metodo
pub fn ix(i: usize, j: usize, k: usize, n: usize) -> usize {
    i + j * n + k * n * n
}

// rellenar las paraedes del campo `x` copiando su vecina anterior.
// b = 0 -> escalar (densidad, presion): copia normal
// b = 1 -> velocidad x: invierte en las paredes x
// b = 2 -> velocidad x: invierte en las paredes y
// b = 3 -> velocidad x: invierte en las paredes z
pub fn set_boundaries(b: Campo, x: &mut [f32], n: usize) {
    let sign = |axis: Campo| if b == axis { -1.0 } else { 1.0 };

    // caras de z:
    for j in 1..n - 1 {
        for i in 1..n - 1 {
            x[ix(i, j, 0, n)] = sign(Campo::Velz) * x[ix(i, j, 1, n)];
            x[ix(i, j, n - 1, n)] = sign(Campo::Velz) * x[ix(i, j, n-2, n)];
        }
    }

    // caras de y:
    for k in 1..n - 1 {
        for i in 1..n - 1 {
            x[ix(i, 0, k, n)] = sign(Campo::Vely) * x[ix(i, 1, k, n)];
            x[ix(i, n - 1, k, n)] = sign(Campo::Vely) * x[ix(i, n - 2, k, n)];
        }
    }

    // caras de x:
    for k in 1..n - 1 {
        for j in 1..n - 1 {
            x[ix(0, j, k, n)] = sign(Campo::Velx) * x[ix(1, j, k, n)];
            x[ix(n - 1, j, k, n)] = sign(Campo::Velx) * x[ix(n-2, j, k, n)];
        }
    }

    // 8 esquinas --- recorre todas las esquinas y a cada una le asigna el promedio de las 3 esquinas vecinas
    for &k in &[0, n-1] {
        for &j in &[0, n-1] {
            for &i in &[0, n-1] {
                let ii = if i == 0 { 1 } else { n - 2 };
                let jj = if j == 0 { 1 } else { n - 2 };
                let kk = if k == 0 { 1 } else { n - 2 };

                x[ix(i, j, k, n)] = (x[ix(ii, j, k, n)]
                                    + x[ix(i, jj, k, n)]
                                    + x[ix(i, j, kk, n)]) / 3.0;
            }
        }
    }


}

pub fn lin_solve(b: Campo, x: &mut [f32], x0: &[f32], a: f32, c: f32, iter: usize, n: usize){
    let c_recip = 1.0 / c;

    for _ in 0..iter {
        for k in 1..n-1  {
            for j in 1..n-1  {
                for i in 1..n-1  {
                    let vecinas = x[ix(i + 1, j, k, n)]
                                        + x[ix(i - 1, j, k, n)]
                                        + x[ix(i, j + 1, k, n)]
                                        + x[ix(i, j - 1, k, n)]
                                        + x[ix(i, j, k + 1, n)]
                                        + x[ix(i, j, k - 1, n)];
                    x[ix(i, j, k, n)] = (x0[ix(i,j,k,n)] + a * vecinas) * c_recip;
                }
            }   
        }

        set_boundaries(b, x, n); // actualizar paredes despues de cada pasada
    }
}

// esparcir -- toma un campo y lo esparce, cada celda se parece un poco a sus vecinas.
pub fn diffuse(b: Campo, x: &mut [f32], x0: &[f32], diff: f32, dt: f32, iter: usize, n: usize){
    let scale = (n - 2) as f32;
    let a = dt * diff * scale * scale;
    let c = 1.0 + 6.0 * a;
    lin_solve(b, x, x0, a, c, iter, n);
}

// interpolacion lineal
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

// mover el campo d0 siguiendo la velocidad en vector (x,y,z) 
pub fn advect( 
    b: Campo,
    d: &mut [f32],
    d0: &[f32],
    vx: &[f32],
    vy: &[f32],
    vz: &[f32],
    dt: f32,
    n: usize) {
    let dt0 = dt * (n - 2) as f32;
    let max = n as f32 - 1.5;

    // using trilinear interpolation
    for k in 1..n-1  {
        for j in 1..n-1  {
            for i in 1..n-1  {
                let idx = ix(i, j, k, n);
                
                // de donde vino? Ir hacia atras y no salirse de la celda
                let x = (i as f32 - dt0 * vx[idx]).clamp(0.5, max);
                let y = (j as f32 - dt0 * vy[idx]).clamp(0.5, max);
                let z = (k as f32 - dt0 * vz[idx]).clamp(0.5, max);

                // 8 celdas que rodean el origen
                let i0 = x.floor() as usize;
                let j0 = y.floor() as usize;
                let k0 = z.floor() as usize;
                let (i1, j1, k1) = (i0 + 1, j0 + 1, k0 + 1);

                // que tan cerca esta de la celda siguiente
                let tx = x - i0 as f32;
                let ty = y - j0 as f32;
                let tz = z - k0 as f32;

                // interpolacion trilinear
                let c00 = lerp(d0[ix(i0, j0, k0, n)], d0[ix(i1, j0, k0, n)], tx);
                let c01 = lerp(d0[ix(i0, j1, k0, n)], d0[ix(i1, j1, k0, n)], tx);
                let c10 = lerp(d0[ix(i0, j0, k1, n)], d0[ix(i1, j0, k1, n)], tx);
                let c11 = lerp(d0[ix(i0, j1, k1, n)], d0[ix(i1, j1, k1, n)], tx);

                let c0 = lerp(c00, c01, ty); // plano k0
                let c1 = lerp(c10, c11, ty); // plano k1

                d[idx] = lerp(c0, c1, tz);
            }
        }   
    }

    set_boundaries(b, d, n);
}

// el fluido no se comprime
pub fn project(vx: &mut [f32], vy: &mut [f32], vz: &mut [f32], p: &mut [f32], div: &mut [f32], iter: usize, n: usize) {
    let scale = (n - 2) as f32;

    for k in 1..n - 1 {
        for j in 1..n - 1 {
            for i in 1..n - 1 {
                let idx = ix(i, j, k, n);
                div[idx] = -0.5
                    * (vx[ix(i + 1, j, k, n)] - vx[ix(i - 1, j, k, n)]
                    + vy[ix(i, j + 1, k, n)] - vy[ix(i, j - 1, k, n)]
                    + vz[ix(i, j, k + 1, n)] - vz[ix(i, j, k - 1, n)]) / scale;

                p[idx] = 0.0; // primera estimacion    
            }
        }   
    }

    set_boundaries(Campo::Escalar, div, n);
    set_boundaries(Campo::Escalar, p, n);

    lin_solve(Campo::Escalar, p, div, 1.0, 6.0, iter, n);

    for k in 1..n - 1 {
        for j in 1..n - 1 {
            for i in 1..n - 1 {
                let idx = ix(i, j, k, n);
                vx[idx] -= 0.5 * (p[ix(i + 1, j, k, n)] - p[ix(i - 1, j, k, n)]) * scale;
                vy[idx] -= 0.5 * (p[ix(i, j + 1, k, n)] - p[ix(i, j - 1, k, n)]) * scale;
                vz[idx] -= 0.5 * (p[ix(i, j, k + 1, n)] - p[ix(i, j, k - 1, n)]) * scale;
            }
        }   
    }

    set_boundaries(Campo::Velx, vx, n);
    set_boundaries(Campo::Vely, vy, n);
    set_boundaries(Campo::Velz, vz, n);
}
