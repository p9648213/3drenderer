use crate::vector::Vec2;

#[derive(Debug, Clone, Copy)]
pub struct Face {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub color: u32
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Triangle {
    pub point: [Vec2; 3],
    pub color: u32,
    pub avg_depth: f32,
}


