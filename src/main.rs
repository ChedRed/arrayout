use std::fs;

struct Vertex {
    position: [f32; 2],
    color: [f32; 4],
}

fn main() {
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
    
    let mut bytes: Vec<u8> = Vec::with_capacity(4*6*8);
    for i in 0..8 {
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