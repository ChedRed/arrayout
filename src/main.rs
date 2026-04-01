use std::fs;

struct Point {
    position: [f32; 2],
}

struct Vertex {
    position: [f32; 2],
    color: [f32; 4],
}

struct Wheel {
    position: [f32; 2],
    rotation: f32,
    base: f32,
    diameter: f32,
    friction: f32,
    powered: bool,
    steering: bool, // stimulus packet article
}

fn process_map(name: &str, indices: Box<[u32]>, vertices: Box<[Vertex]>){
    
    let indices_length: u32 = indices.len() as u32;
    let vertices_length: u32 = vertices.len() as u32;
    
    let mut bytes: Vec<u8> = Vec::with_capacity(4*(6*(vertices.len())+indices.len()+4));
    
    for i in 0..2 {
        let new_bytes: [u8; 4] = center[i].to_be_bytes();
        for j in 0..4 {
            bytes.push(new_bytes[j]);
        }
    }
    
    let indices_bytes: [u8; 4] = indices_length.to_be_bytes();
    for j in 0..4 {
        bytes.push(indices_bytes[j]);
    }
    
    for i in 0..indices.len() {
        let new_bytes: [u8; 4] = indices[i].to_be_bytes();
        for j in 0..4 {
            bytes.push(new_bytes[j]);
        }
    }
    
    let vertices_bytes: [u8; 4] = vertices_length.to_be_bytes();
    for j in 0..4 {
        bytes.push(vertices_bytes[j]);
    }
    
    for i in 0..vertices.len() {
        for j in 0..2 {
            let new_bytes: [u8; 4] = vertices[i].position[j].to_bits().to_be_bytes();
            for k in 0..4 {
                bytes.push(new_bytes[k]);
            }
        }
        
        for j in 0..4 {
            let new_bytes: [u8; 4] = vertices[i].color[j].to_bits().to_be_bytes();
            for k in 0..4 {
                bytes.push(new_bytes[k]);
            }
        }
    }
    
    let _ = fs::write(name, bytes);
}

fn process_car(name: &str, indices: Box<[u32]>, vertices: Box<[Vertex]>, center: [f32; 2]){
    
    let indices_length: u32 = indices.len() as u32;
    let vertices_length: u32 = vertices.len() as u32;
    
    let mut bytes: Vec<u8> = Vec::with_capacity(4*(6*(vertices.len())+indices.len()+4));
    
    for i in 0..2 {
        let new_bytes: [u8; 4] = center[i].to_be_bytes();
        for j in 0..4 {
            bytes.push(new_bytes[j]);
        }
    }
    
    let indices_bytes: [u8; 4] = indices_length.to_be_bytes();
    for j in 0..4 {
        bytes.push(indices_bytes[j]);
    }
    
    for i in 0..indices.len() {
        let new_bytes: [u8; 4] = indices[i].to_be_bytes();
        for j in 0..4 {
            bytes.push(new_bytes[j]);
        }
    }
    
    let vertices_bytes: [u8; 4] = vertices_length.to_be_bytes();
    for j in 0..4 {
        bytes.push(vertices_bytes[j]);
    }
    
    for i in 0..vertices.len() {
        for j in 0..2 {
            let new_bytes: [u8; 4] = vertices[i].position[j].to_bits().to_be_bytes();
            for k in 0..4 {
                bytes.push(new_bytes[k]);
            }
        }
        
        for j in 0..4 {
            let new_bytes: [u8; 4] = vertices[i].color[j].to_bits().to_be_bytes();
            for k in 0..4 {
                bytes.push(new_bytes[k]);
            }
        }
    }
    
    let _ = fs::write(name, bytes);
}

fn main() {
    let car_indices: Box<[u32]> = vec![0, 1, 2, 3].into_boxed_slice();
    let car_vertices: Box<[Vertex]> = vec![
        Vertex {position: [0., 0.], color: [0.1, 0., 0., 1.]},
        Vertex {position: [2., 0.], color: [1., 0., 0., 1.]},
        Vertex {position: [0., 1.], color: [0.1, 0., 0., 1.]},
        Vertex {position: [2., 1.], color: [1., 0., 0., 1.]},
    ].into_boxed_slice();
    let car_center: [f32; 2] = [1., 0.5];
    let car_wheels: Box<[Wheel]> = vec![
        Wheel {position: [0., 0.], rotation: 90., base: 0.2, diameter: 0.6, friction: 1., powered: false, steering: true},
    ].into_boxed_slice();
    process_object("out/car_0.vec", car_indices, car_vertices, car_center);
    
    let map_indices: Box<[u32]> = vec![0, 1, 2, 3, 3, 4, 4, 5, 6, 7].into_boxed_slice();
    let map_vertices: Box<[Vertex]> = vec![
        Vertex {position: [-5.0, -5.0], color: [0.1, 0.1, 0.1, 1.0]},
        Vertex {position: [10.0, -5.0], color: [0.1, 0.1, 0.1, 1.0]},
        Vertex {position: [-5.0, 10.0], color: [0.1, 0.1, 0.1, 1.0]},
        Vertex {position: [10.0, 10.0], color: [0.1, 0.1, 0.1, 1.0]},
        Vertex {position: [0.0, 0.0], color: [0.4, 0.4, 0.4, 1.0]},
        Vertex {position: [0.0, 10.0], color: [0.4, 0.4, 0.4, 1.0]},
        Vertex {position: [10.0, 0.0], color: [0.4, 0.4, 0.4, 1.0]},
        Vertex {position: [10.0, 10.0], color: [0.4, 0.4, 0.4, 1.0]},
    ].into_boxed_slice();
    let map_center: [f32; 2] = [0., 0.];
    process_object("../rageriders/src/vectors/map_0.vec", map_indices, map_vertices, map_center);
}