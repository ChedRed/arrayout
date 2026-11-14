pub mod maker;
pub mod utils;

use maker::{Maker, car::Wheel};
use utils::Vertex;

use crate::utils::Point;

fn main() {
    let mut maker = Maker::new();

    let map_indices: Box<[u32]> = vec![0, 1, 2, 3, 3, 4, 4, 5, 6, 7].into_boxed_slice();
    let map_vertices: Box<[Vertex]> = vec![
        Vertex {
            position: (-5.0, -5.0),
            color: (0.1, 0.1, 0.1, 1.0),
        },
        Vertex {
            position: (10.0, -5.0),
            color: (0.1, 0.1, 0.1, 1.0),
        },
        Vertex {
            position: (-5.0, 10.0),
            color: (0.1, 0.1, 0.1, 1.0),
        },
        Vertex {
            position: (10.0, 10.0),
            color: (0.1, 0.1, 0.1, 1.0),
        },
        Vertex {
            position: (0.0, 0.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
        Vertex {
            position: (0.0, 10.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
        Vertex {
            position: (10.0, 0.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
        Vertex {
            position: (10.0, 10.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
    ]
    .into_boxed_slice();
    let map_collider_indices: Box<[(u32, u32, u32)]> =
        vec![(0, 1, 2), (2, 1, 3)].into_boxed_slice();
    let map_collider_points: Box<[Point]> = vec![
        Point {
            position: (0., 00.),
        },
        Point {
            position: (10., 0.),
        },
        Point {
            position: (0., 10.),
        },
        Point {
            position: (10., 10.),
        },
    ]
    .into_boxed_slice();

    maker.add_map(
        format!("out/map_0.vec"),
        map_indices,
        map_vertices,
        map_collider_indices,
        map_collider_points,
    );

    let car_indices: Box<[u32]> = vec![0, 1, 2, 3].into_boxed_slice();
    let car_vertices: Box<[Vertex]> = vec![
        Vertex {
            position: (0., 0.),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            position: (2., 0.),
            color: (1., 0., 0., 1.),
        },
        Vertex {
            position: (0., 1.),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            position: (2., 1.),
            color: (1., 0., 0., 1.),
        },
    ]
    .into_boxed_slice();
    let car_wheels: Box<[Wheel]> = vec![
        Wheel {
            position: (0., 0.),
            rotation: 90.,
            range: (0., 0.),
            base: 0.2,
            diameter: 0.6,
            friction: 1.,
            power: 1.,
        },
        Wheel {
            position: (2., 0.),
            rotation: 90.,
            range: (-30., 30.),
            base: 0.2,
            diameter: 0.6,
            friction: 1.,
            power: 0.,
        },
        Wheel {
            position: (0., 1.),
            rotation: 90.,
            range: (0., 0.),
            base: 0.2,
            diameter: 0.6,
            friction: 1.,
            power: 1.,
        },
        Wheel {
            position: (2., 1.),
            rotation: 90.,
            range: (-30., 30.),
            base: 0.2,
            diameter: 0.6,
            friction: 1.,
            power: 0.,
        },
    ]
    .into_boxed_slice();
    let car_collider: Box<[Point]> = vec![
        Point { position: (0., 0.) },
        Point { position: (2., 0.) },
        Point { position: (0., 1.) },
        Point { position: (2., 1.) },
    ]
    .into_boxed_slice();

    maker.add_car(
        format!("out/car_0.vec"),
        car_indices,
        car_vertices,
        car_collider,
        car_wheels,
    );

    maker.process();
    maker.write();
}
