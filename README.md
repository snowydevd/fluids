# fluids

Simulación de fluidos en tiempo real escrita en Rust, basada en el método de
*Stable Fluids* de Jos Stam. El solver trabaja sobre una grilla 3D y la ventana
muestra un corte 2D (el plano `z = SIZE / 2`) en escala de grises, donde podés
"pintar" tinta y empujar el fluido con el mouse.

## Requisitos

- Rust (edición 2024, `rustc` 1.85 o más nuevo)
- En Linux, las librerías de X11/Wayland que usa [`minifb`](https://crates.io/crates/minifb)

## Cómo correrlo

```sh
cargo run --release
```

Usá `--release`: en modo debug la simulación va bastante más lenta.

Para correr los tests:

```sh
cargo test
```

## Controles

| Acción                      | Efecto                                                 |
|-----------------------------|--------------------------------------------------------|
| Click izquierdo             | Agrega densidad (tinta) en la celda del cursor         |
| Click izquierdo + arrastrar | Además empuja el fluido en la dirección del movimiento |
| `Esc`                       | Cierra la ventana                                      |

## Cómo funciona

El estado del fluido vive en `FluidCube`: una grilla de `size³` celdas, guardada
en vectores planos (`Vec<f32>`) e indexada con `ix(x, y, z) = x + y·n + z·n²`.
Las celdas del borde funcionan como paredes.

En cada frame, `FluidCube::step` hace:

1. **Difusión de la velocidad** (viscosidad): cada celda se parece un poco más a
   sus vecinas.
2. **Proyección**: quita la divergencia para que el fluido sea incompresible.
3. **Advección de la velocidad**: la velocidad se transporta a sí misma.
4. **Proyección** de nuevo.
5. **Difusión y advección de la densidad**: la tinta se esparce y es arrastrada
   por el campo de velocidad.

### Piezas del solver (`src/solver.rs`)

- `set_boundaries`: rellena las paredes. Para los campos escalares copia la
  celda vecina; para la velocidad invierte la componente normal a la pared, así
  el fluido rebota en vez de atravesarla.
- `lin_solve`: resuelve el sistema lineal con iteraciones de Gauss-Seidel.
- `diffuse`: difusión implícita (estable con cualquier `dt`).
- `advect`: advección semi-lagrangiana: mira hacia atrás en el tiempo y toma el
  valor con interpolación trilineal.
- `project`: calcula la divergencia, resuelve la presión y se la resta a la
  velocidad.

## Estructura

```
src/
├── main.rs        # ventana (minifb), mouse y dibujado del corte 2D
├── fluid_cube.rs  # struct FluidCube: estado, step, add_density, add_velocity
└── solver.rs      # set_boundaries, lin_solve, diffuse, advect, project
```

## Parámetros

En `src/main.rs`:

| Constante / variable | Valor  | Qué controla                           |
|----------------------|--------|----------------------------------------|
| `SIZE`               | 32     | Celdas por lado de la grilla           |
| `SCALE`              | 16     | Píxeles por celda (ventana de 512×512) |
| `TINT`               | 50.0   | Densidad que agrega cada click         |
| `STRENGTH`           | 2.0    | Cuánto empuja el arrastre del mouse    |
| `dt`                 | 0.1    | Paso de tiempo                         |
| `diff`               | 0.0001 | Difusión de la tinta                   |
| `visc`               | 0.0001 | Viscosidad del fluido                  |

En `src/fluid_cube.rs`, `ITER_DIFFUSE` (4) e `ITER_PROJECT` (20) definen cuántas
iteraciones hace `lin_solve`: más iteraciones dan más precisión, pero la
simulación va más lenta.

## Referencias

- Jos Stam, *Real-Time Fluid Dynamics for Games* (GDC 2003)
- Mike Ash, *Fluid Simulation for Dummies* (versión 3D del método de Stam)
