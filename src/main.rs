pub mod maker;
pub mod utils;

use eframe::App;
use maker::{Maker, car::Wheel};
use utils::Vertex;

use crate::{maker::car::CarPrefs, utils::Point};

fn main() {
    // eframe::run_native("Array Out", , app_creator)

    let mut maker = Maker::new();

    let map_indices: Box<[u32]> = vec![
        0, 1, 2, 3, 3, 4, 4, 5, 6, 7, 7, 8, 8, 9, 10, 11, 11, 12, 12, 13, 14, 15, 15, 16, 16, 17,
        18, 19,
    ]
    .into_boxed_slice();
    let map_vertices: Box<[Vertex]> = vec![
        Vertex {
            // Background road
            position: (0.0, 0.0),
            color: (0.1, 0.1, 0.1, 1.0),
        },
        Vertex {
            position: (100.0, 0.0),
            color: (0.1, 0.1, 0.1, 1.0),
        },
        Vertex {
            position: (0.0, 100.0),
            color: (0.1, 0.1, 0.1, 1.0),
        },
        Vertex {
            position: (100.0, 100.0),
            color: (0.1, 0.1, 0.1, 1.0),
        },
        Vertex {
            // Bottom Object
            position: (5.0, 5.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
        Vertex {
            position: (5.0, 15.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
        Vertex {
            position: (15.0, 5.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
        Vertex {
            position: (15.0, 15.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
        Vertex {
            // Bottom Object
            position: (20.0, 20.0),
            color: (0.05, 0.05, 0.05, 1.0),
        },
        Vertex {
            position: (20.0, 30.0),
            color: (0.05, 0.05, 0.05, 1.0),
        },
        Vertex {
            position: (30.0, 20.0),
            color: (0.05, 0.05, 0.05, 1.0),
        },
        Vertex {
            position: (30.0, 30.0),
            color: (0.05, 0.05, 0.05, 1.0),
        },
        Vertex {
            // Bottom Object
            position: (35.0, 35.0),
            color: (0.05, 0.05, 0.05, 1.0),
        },
        Vertex {
            position: (35.0, 45.0),
            color: (0.05, 0.05, 0.05, 1.0),
        },
        Vertex {
            position: (45.0, 35.0),
            color: (0.05, 0.05, 0.05, 1.0),
        },
        Vertex {
            position: (45.0, 45.0),
            color: (0.05, 0.05, 0.05, 1.0),
        },
        Vertex {
            // Top Object
            position: (95.0, 95.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
        Vertex {
            position: (95.0, 85.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
        Vertex {
            position: (85.0, 95.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
        Vertex {
            position: (85.0, 85.0),
            color: (0.4, 0.4, 0.4, 1.0),
        },
    ]
    .into_boxed_slice();
    let map_collider_indices: Box<[(u32, u32, u32)]> =
        vec![(0, 1, 2), (2, 1, 3), (4, 5, 6), (6, 5, 7)].into_boxed_slice();
    let map_collider_points: Box<[Point]> = vec![
        Point {
            // Bottom Object
            position: (5., 5.),
        },
        Point {
            position: (15., 5.),
        },
        Point {
            position: (5., 15.),
        },
        Point {
            position: (15., 15.),
        },
        Point {
            // Top Object
            position: (95., 95.),
        },
        Point {
            position: (85., 95.),
        },
        Point {
            position: (95., 85.),
        },
        Point {
            position: (85., 85.),
        },
    ]
    .into_boxed_slice();

    maker.add_map(
        format!("../rage-riders/src/vectors/map_0.vec"),
        map_indices,
        map_vertices,
        map_collider_indices,
        map_collider_points,
    );

    let car_values: CarPrefs = CarPrefs {
        name: "MK-1",
        desc: "The debug car that has been put through heaven and hell.",
    };
    let car_indices: Box<[u32]> = vec![
        3, 2, 1, 0, 0, 4, 6, 5, 5, 7, 7, 8, 1, 9, 9, 10, 10, 11, 2, 12, 12, 13, 13, 3, 14, 15,
    ]
    .into_boxed_slice();
    let car_vertices: Box<[Vertex]> = vec![
        Vertex {
            // 0
            position: (0., 0.),
            color: (1., 0., 0., 1.),
        },
        Vertex {
            // 1
            position: (2.4, 0.),
            color: (1., 0., 0., 1.),
        },
        Vertex {
            // 2
            position: (0., 1.),
            color: (1., 0., 0., 1.),
        },
        Vertex {
            // 3
            position: (2.4, 1.),
            color: (1., 0., 0., 1.),
        },
        Vertex {
            // 4
            position: (0.2, -0.2),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            // 5
            position: (0.6, -0.2),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            // 6
            position: (0.8, 0.),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            // 7
            position: (2.4 - 0.8, 0.),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            // 8
            position: (2.4 - 0.6, -0.2),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            // 9
            position: (2.4 - 0.2, -0.2),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            // 10
            position: (0.2, 1.2),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            // 11
            position: (0.6, 1.2),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            // 12
            position: (0.8, 1.),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            // 13
            position: (2.4 - 0.8, 1.),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            // 14
            position: (2.4 - 0.6, 1.2),
            color: (0.5, 0., 0., 1.),
        },
        Vertex {
            // 15
            position: (2.4 - 0.2, 1.2),
            color: (0.5, 0., 0., 1.),
        },
    ]
    .into_boxed_slice();
    let car_wheels: Box<[Wheel]> = vec![
        Wheel {
            position: (0.4, -0.15),
            rotation: 0.,
            range: (0., 0.),
            base: 0.2,
            diameter: 0.3,
            friction: 3.6,
            power: 24.,
            locks: true,
        },
        Wheel {
            position: (2.0, -0.15),
            rotation: 0.,
            range: (-35., 35.),
            base: 0.2,
            diameter: 0.3,
            friction: 3.6,
            power: 0.,
            locks: false,
        },
        Wheel {
            position: (0.4, 1.15),
            rotation: 0.,
            range: (0., 0.),
            base: 0.2,
            diameter: 0.3,
            friction: 3.6,
            power: 24.,
            locks: true,
        },
        Wheel {
            position: (2.0, 1.15),
            rotation: 0.,
            range: (-35., 35.),
            base: 0.2,
            diameter: 0.3,
            friction: 3.6,
            power: 0.,
            locks: false,
        },
    ]
    .into_boxed_slice();
    let car_collider: Box<[Point]> = vec![
        Point { position: (0., 0.) },
        Point {
            position: (2.4, 0.),
        },
        Point { position: (0., 1.) },
        Point {
            position: (2.4, 1.),
        },
        Point {
            position: (0.2, -0.2),
        },
        Point {
            position: (0.6, -0.2),
        },
        Point {
            position: (0.8, 0.),
        },
        Point {
            position: (2.4 - 0.8, 0.),
        },
        Point {
            position: (2.4 - 0.6, -0.2),
        },
        Point {
            position: (2.4 - 0.2, -0.2),
        },
        Point {
            position: (0.2, 1.2),
        },
        Point {
            position: (0.6, 1.2),
        },
        Point {
            position: (0.8, 1.),
        },
        Point {
            position: (2.4 - 0.8, 1.),
        },
        Point {
            position: (2.4 - 0.6, 1.2),
        },
        Point {
            position: (2.4 - 0.2, 1.2),
        },
    ]
    .into_boxed_slice();

    maker.add_car(
        format!("../rage-riders/src/vectors/car_0.vec"),
        car_indices,
        car_vertices,
        car_collider,
        car_wheels,
        car_values,
    );

    maker.process();
    maker.write();
}
