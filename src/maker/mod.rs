pub mod car;
pub mod map;

use std::fs;

use car::{Car, Wheel};
use map::Map;

use crate::{
    maker::car::CarPrefs,
    utils::{Point, Vertex},
};

pub struct Maker {
    maps: Vec<(String, Map, Option<Vec<u8>>)>,
    cars: Vec<(String, Car, Option<Vec<u8>>)>,
}

impl Maker {
    pub fn new() -> Self {
        Self {
            maps: Vec::new(),
            cars: Vec::new(),
        }
    }

    pub fn add_map(
        &mut self,
        dst: String,
        indices: Box<[u32]>,
        vertices: Box<[Vertex]>,
        collider_indices: Box<[(u32, u32, u32)]>,
        collider_points: Box<[Point]>,
    ) {
        self.maps.push((
            dst,
            Map::new(indices, vertices, collider_indices, collider_points),
            None,
        ));
    }

    pub fn add_car(
        &mut self,
        dst: String,
        indices: Box<[u32]>,
        vertices: Box<[Vertex]>,
        collider: Box<[Point]>,
        wheels: Box<[Wheel]>,
        prefs: CarPrefs,
    ) {
        self.cars.push((
            dst,
            Car::new(indices, vertices, collider, wheels, prefs),
            None,
        ));
    }

    pub fn process(&mut self) {
        for map in self.maps.iter_mut() {
            map.2 = Some(map.1.process());
        }

        for car in self.cars.iter_mut() {
            car.2 = Some(car.1.process());
        }
    }

    pub fn write(&mut self) {
        for map in self.maps.iter_mut() {
            if let Some(real_map) = map.2.clone() {
                let write_result = fs::write(map.0.clone(), real_map);
                if write_result.is_err() {
                    eprintln!(
                        "Failed to write to path '{}': {}",
                        map.0.clone(),
                        write_result.err().unwrap()
                    );
                }
            } else {
                println!("Could not write a map, it was not processed yet!");
                break;
            }
        }

        for car in self.cars.iter_mut() {
            if let Some(real_car) = car.2.clone() {
                let write_result = fs::write(car.0.clone(), real_car);
                if write_result.is_err() {
                    eprintln!(
                        "Failed to write to path '{}': {}",
                        car.0.clone(),
                        write_result.err().unwrap()
                    );
                }
            } else {
                println!("Could not write a car, it was not processed yet!");
                break;
            }
        }
    }
}
