// Car:
//   byte: ID
//   u32: indices len (a)
//   u32 * a: indices
//   u32: vertices len (b)
//   f32 * 6 * b: vertices
//   u32: collider len (c)
//   f32 * 2 * c: collider
//   u32: wheels len (d)
//   f32 * 8 * d + (u8 * d): wheels

use crate::utils::{Point, Vertex, push_byte, push_f32, push_u32};

pub struct Wheel {
    pub position: (f32, f32),
    pub rotation: f32,
    pub range: (f32, f32),
    pub base: f32,
    pub diameter: f32,
    pub friction: f32,
    pub power: f32,
}

pub struct Car {
    indices: Box<[u32]>,
    vertices: Box<[Vertex]>,
    collider: Box<[Point]>,
    wheels: Box<[Wheel]>,
}

impl Car {
    pub fn new(
        indices: Box<[u32]>,
        vertices: Box<[Vertex]>,
        collider: Box<[Point]>,
        wheels: Box<[Wheel]>,
    ) -> Self {
        Self {
            indices,
            vertices,
            collider,
            wheels,
        }
    }

    pub fn process(&mut self) -> Vec<u8> {
        let mut bytes: Vec<u8> = Vec::new();

        // Push ID
        push_byte(&mut bytes, 0u8); // TODO: RESOLVE

        // Push indices
        push_u32(&mut bytes, self.indices.len() as u32); // indices len (a)
        for index in self.indices.iter() {
            push_u32(&mut bytes, *index);
        }

        // Push vertices
        push_u32(&mut bytes, self.vertices.len() as u32); // vertices len (b)
        for vertex in self.vertices.iter() {
            push_f32(&mut bytes, vertex.position.0);
            push_f32(&mut bytes, vertex.position.1);

            push_f32(&mut bytes, vertex.color.0);
            push_f32(&mut bytes, vertex.color.1);
            push_f32(&mut bytes, vertex.color.2);
            push_f32(&mut bytes, vertex.color.3);
        }

        // Push collider
        push_u32(&mut bytes, self.collider.len() as u32); // collider len (c)
        for point in self.collider.iter() {
            push_f32(&mut bytes, point.position.0);
            push_f32(&mut bytes, point.position.1);
        }

        // Push wheels
        push_u32(&mut bytes, self.wheels.len() as u32); // wheel len (c)
        for wheel in self.wheels.iter() {
            push_f32(&mut bytes, wheel.position.0);
            push_f32(&mut bytes, wheel.position.1);

            push_f32(&mut bytes, wheel.rotation);

            push_f32(&mut bytes, wheel.range.0);
            push_f32(&mut bytes, wheel.range.1);

            push_f32(&mut bytes, wheel.base);
            push_f32(&mut bytes, wheel.diameter);
            push_f32(&mut bytes, wheel.friction);

            push_f32(&mut bytes, wheel.power);
        }

        bytes
    }
}
