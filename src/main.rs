use std::fs;

struct Vertex {
    position: [f32; 2],
    color: [f32; 4],
}

fn main() {
    let indices: Box<[u32]> = vec![0, 1, 2, 3, 3, 4, 4, 5, 6, 7].into_boxed_slice();
    let indices_length: u32 = indices.len() as u32;
    
    let vertices: Box<[Vertex]> = vec![
        Vertex {position: [-5.0, -5.0], color: [0.1, 0.1, 0.1, 1.0]},
        Vertex {position: [10.0, -5.0], color: [0.1, 0.1, 0.1, 1.0]},
        Vertex {position: [-5.0, 10.0], color: [0.1, 0.1, 0.1, 1.0]},
        Vertex {position: [10.0, 10.0], color: [0.1, 0.1, 0.1, 1.0]},
        Vertex {position: [0.0, 0.0], color: [0.4, 0.4, 0.4, 1.0]},
        Vertex {position: [0.0, 10.0], color: [0.4, 0.4, 0.4, 1.0]},
        Vertex {position: [10.0, 0.0], color: [0.4, 0.4, 0.4, 1.0]},
        Vertex {position: [10.0, 10.0], color: [0.4, 0.4, 0.4, 1.0]}
    ].into_boxed_slice();
    
    let vertices_length: u32 = vertices.len() as u32;
    
    let mut bytes: Vec<u8> = Vec::with_capacity(4*(6*8+1));
    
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
    
    let _ = fs::write("beans.bin", bytes);
    println!("buh");
}