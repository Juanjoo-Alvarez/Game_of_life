use raylib::prelude::*;

pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub scale: i32,
    pixels: Vec<Color>,
}

impl Framebuffer {

    pub fn new(width: usize, height: usize, scale: i32) -> Self {
        Self {
            width,
            height,
            scale,
            pixels: vec![Color::BLACK; width * height],
        }
    }

    pub fn clear(&mut self, color: Color) {
        self.pixels.fill(color);
    }

    pub fn put_pixel(&mut self, x: i32, y: i32, color: Color) {

        if x < 0 || y < 0 {
            return;
        }

        let x = x as usize;
        let y = y as usize;

        if x >= self.width || y >= self.height {
            return;
        }

        self.pixels[y * self.width + x] = color;
    }

    pub fn get_color(&self, x: i32, y: i32) -> Color {

        if x < 0 || y < 0 {
            return Color::BLACK;
        }

        let x = x as usize;
        let y = y as usize;

        if x >= self.width || y >= self.height {
            return Color::BLACK;
        }

        self.pixels[y * self.width + x]
    }

    pub fn render(&self, d: &mut RaylibDrawHandle) {

        for y in 0..self.height {

            for x in 0..self.width {

                let color = self.pixels[y * self.width + x];

                d.draw_rectangle(
                    (x as i32) * self.scale,
                    (y as i32) * self.scale,
                    self.scale,
                    self.scale,
                    color,
                );
            }
        }
    }
}