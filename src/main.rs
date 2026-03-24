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
    
    let bytes: Vec<u8> = Vec::with_capacity(4*6*8);
    bytes.push(vertices[0].position[0].to_bits().to_be_bytes());
    
    fs::write("beans.bin", bytes
    );
    println!("buh");
}