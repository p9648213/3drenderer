use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

use crate::{triangle::Face, vector::Vec3};

#[derive(Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<Vec3>,
    pub faces: Vec<Face>,
    pub rotation: Vec3,
}

impl Mesh {
    pub fn load_obj_file_data(&mut self, path: &Path) {
        let file = File::open(path).unwrap();
        let mut reader = BufReader::new(file);
        let mut line_buffer = String::new();

        loop {
            let bytes_read = reader.read_line(&mut line_buffer).unwrap();
            if bytes_read == 0 {
                break;
            }

            if line_buffer.starts_with("v ") {
                let mut vertices = line_buffer.split_whitespace();
                vertices.next();
                self.vertices.push(Vec3 {
                    x: vertices.next().unwrap().parse::<f32>().unwrap(),
                    y: vertices.next().unwrap().parse::<f32>().unwrap(),
                    z: vertices.next().unwrap().parse::<f32>().unwrap(),
                });
            }

            if line_buffer.starts_with("f ") {
                let mut faces = line_buffer.split_whitespace();
                faces.next();
                let mut vertex_index_arr: [i32; 3] = [0, 0, 0];
                (0..3).for_each(|i| {
                    let face: Vec<&str> = faces.next().unwrap().split('/').collect();
                    let vertex_index = face[0].parse::<i32>().unwrap();
                    let _texture_index = face[1].parse::<i32>().unwrap();
                    let _normal_index = face[2].parse::<i32>().unwrap();
                    vertex_index_arr[i] = vertex_index;
                });
                self.faces.push(Face {
                    a: vertex_index_arr[0],
                    b: vertex_index_arr[1],
                    c: vertex_index_arr[2],
                });
            }

            line_buffer.clear();
        }
    }
}
