pub struct Point {
    pub position: (f32, f32),
}

pub struct Vertex {
    pub position: (f32, f32),
    pub color: (f32, f32, f32, f32),
}

pub fn push_byte(bytes: &mut Vec<u8>, value: u8) {
    bytes.push(value);
}

pub fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    let value_bytes = value.to_be_bytes();
    for i in 0..4 {
        push_byte(bytes, value_bytes[i]);
    }
}

pub fn push_f32(bytes: &mut Vec<u8>, value: f32) {
    let value_bytes = value.to_be_bytes();
    for i in 0..4 {
        push_byte(bytes, value_bytes[i]);
    }
}
