pub struct Canvas<'a> {
    buffer: &'a mut [u32],
    width: usize,
    height: usize,
}

impl<'a> Canvas<'a> {
    pub fn new(buffer: &'a mut [u32], width: usize, height: usize) -> Self {
        Self {
            buffer,
            width,
            height,
        }
    }

    pub fn clear(&mut self, color: u32) {
        self.buffer.fill(color);
    }

    pub fn draw_pixel(&mut self, x: i32, y: i32, color: u32) {
        if x < 0 || y < 0 {
            return;
        }

        let (x, y) = (x as usize, y as usize);

        if x < self.width && y < self.height {
            self.buffer[y * self.width + x] = color;
        }
    }

    pub fn draw_grid(&mut self, color: u32) {
        for y in (0..self.height as i32).step_by(10) {
            for x in (0..self.width as i32).step_by(10) {
                self.draw_pixel(x, y, color);
            }
        }
    }

    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: u32) {
        let delta_x = (x1 - x0) as f32;
        let delta_y = (y1 - y0) as f32;

        let longest_side_length = if delta_x.abs() >= delta_y.abs() {
            delta_x.abs()
        } else {
            delta_y.abs()
        };

        if longest_side_length == 0.0 {
            self.draw_pixel(x0, y0, color);
            return;
        }

        let x_inc = delta_x / longest_side_length;
        let y_inc = delta_y / longest_side_length;

        let mut current_x = x0 as f32;
        let mut current_y = y0 as f32;

        for _ in 0..=longest_side_length as u32 {
            self.draw_pixel(current_x.round() as i32, current_y.round() as i32, color);
            current_x += x_inc;
            current_y += y_inc;
        }
    }

    pub fn draw_rect(
        &mut self,
        x: usize,
        y: usize,
        rect_width: usize,
        rect_height: usize,
        color: u32,
    ) {
        let max_x = (x + rect_width).min(self.width);
        let max_y = (y + rect_height).min(self.height);

        for current_y in y..max_y {
            let row_offset = current_y * self.width;
            for current_x in x..max_x {
                self.buffer[row_offset + current_x] = color;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_triangle(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        color: u32,
    ) {
        self.draw_line(x0, y0, x1, y1, color);
        self.draw_line(x1, y1, x2, y2, color);
        self.draw_line(x2, y2, x0, y0, color);
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_flat_bottom_triangle(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        color: u32,
    ) {
        if y0 == y2 {
            return;
        }

        let inv_slope_1 = (x1 - x0) as f32 / (y1 - y0) as f32;
        let inv_slope_2 = (x2 - x0) as f32 / (y2 - y0) as f32;

        let mut x_start = x0 as f32;
        let mut x_end = x0 as f32;

        for y in y0..=y2 {
            self.draw_line(x_start.round() as i32, y, x_end.round() as i32, y, color);
            x_start += inv_slope_1;
            x_end += inv_slope_2;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_flat_top_triangle(
        &mut self,
        x0: i32,
        y0: i32,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        color: u32,
    ) {
        if y0 == y2 {
            return;
        }

        let inv_slope_1 = (x2 - x0) as f32 / (y2 - y0) as f32;
        let inv_slope_2 = (x2 - x1) as f32 / (y2 - y1) as f32;

        let mut x_start = x2 as f32;
        let mut x_end = x2 as f32;

        for y in (y0..=y2).rev() {
            self.draw_line(x_start.round() as i32, y, x_end.round() as i32, y, color);
            x_start -= inv_slope_1;
            x_end -= inv_slope_2;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_filled_triangle(
        &mut self,
        mut x0: i32,
        mut y0: i32,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
        color: u32,
    ) {
        if y0 > y1 {
            std::mem::swap(&mut y0, &mut y1);
            std::mem::swap(&mut x0, &mut x1);
        }
        if y1 > y2 {
            std::mem::swap(&mut y1, &mut y2);
            std::mem::swap(&mut x1, &mut x2);
        }
        if y0 > y1 {
            std::mem::swap(&mut y0, &mut y1);
            std::mem::swap(&mut x0, &mut x1);
        }

        if y1 == y2 {
            self.fill_flat_bottom_triangle(x0, y0, x1, y1, x2, y2, color);
        } else if y0 == y1 {
            self.fill_flat_top_triangle(x0, y0, x1, y1, x2, y2, color);
        } else {
            let mx = ((x2 - x0) as f32 * (y1 - y0) as f32 / (y2 - y0) as f32) + x0 as f32;
            let my = y1;

            self.fill_flat_bottom_triangle(x0, y0, x1, y1, mx.round() as i32, my, color);
            self.fill_flat_top_triangle(x1, y1, mx.round() as i32, my, x2, y2, color);
        }
    }
}
