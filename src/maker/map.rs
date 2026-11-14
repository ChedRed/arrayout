// Map:
//   byte: ID
//   u32: indices len (a)
//   u32 * a: indices
//   u32: vertices len (b)
//   f32 * 6 * b: vertices
//   u32: collider indices len (c)
//   u32 * 3 * c: collider indices len
//   u32: colliders len (d)
//   f32 * 2 * d: colliders

use crate::utils::{Point, Vertex, push_byte, push_f32, push_u32};

pub struct Map {
    indices: Box<[u32]>,
    vertices: Box<[Vertex]>,
    collider_indices: Box<[(u32, u32, u32)]>,
    collider_points: Box<[Point]>,
}

impl Map {
    pub fn new(
        indices: Box<[u32]>,
        vertices: Box<[Vertex]>,
        collider_indices: Box<[(u32, u32, u32)]>,
        collider_points: Box<[Point]>,
    ) -> Self {
        Self {
            indices,
            vertices,
            collider_indices,
            collider_points,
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

        // Push collider indices
        push_u32(&mut bytes, self.collider_indices.len() as u32); // collider indices len (c)
        for index in self.collider_indices.iter() {
            push_u32(&mut bytes, index.0);
            push_u32(&mut bytes, index.1);
            push_u32(&mut bytes, index.2);
        }

        // Push collider points
        push_u32(&mut bytes, self.collider_points.len() as u32); // collider points len (d)
        for point in self.collider_points.iter() {
            push_f32(&mut bytes, point.position.0);
            push_f32(&mut bytes, point.position.1);
        }

        bytes
    }
}
