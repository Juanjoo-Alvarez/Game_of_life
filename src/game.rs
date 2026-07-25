use raylib::prelude::*;

use crate::framebuffer::Framebuffer;

fn count_neighbors(
    framebuffer: &Framebuffer,
    x: i32,
    y: i32,
) -> i32 {

    let mut count = 0;

    for dy in -1..=1 {

        for dx in -1..=1 {

            // Ignorar la propia célula
            if dx == 0 && dy == 0 {
                continue;
            }

            let color = framebuffer.get_color(
                x + dx,
                y + dy,
            );

            if color == Color::WHITE {
                count += 1;
            }
        }
    }

    count
}

pub fn update(
    current: &Framebuffer,
    next: &mut Framebuffer,
) {

    for y in 0..current.height {

        for x in 0..current.width {

            let alive =
                current.get_color(
                    x as i32,
                    y as i32,
                ) == Color::WHITE;

            let neighbors =
                count_neighbors(
                    current,
                    x as i32,
                    y as i32,
                );

            let new_color =
                if alive {

                    if neighbors < 2 {
                        Color::BLACK
                    }
                    else if neighbors == 2 || neighbors == 3 {
                        Color::WHITE
                    }
                    else {
                        Color::BLACK
                    }

                } else {

                    if neighbors == 3 {
                        Color::WHITE
                    }
                    else {
                        Color::BLACK
                    }

                };

            next.put_pixel(
                x as i32,
                y as i32,
                new_color,
            );

        }

    }

}