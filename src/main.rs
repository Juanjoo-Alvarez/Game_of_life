use raylib::prelude::*;

mod framebuffer;
mod game;
mod organisms;

use framebuffer::Framebuffer;
use organisms::*;

fn main() {

    const WIDTH: usize = 100;
    const HEIGHT: usize = 100;
    const SCALE: i32 = 8;

    let mut frame = 0;

    let (mut rl, thread) = raylib::init()
        .size(
            (WIDTH as i32) * SCALE,
            (HEIGHT as i32) * SCALE,
        )
        .title("Game of Life")
        .build();

    rl.set_target_fps(10);

    let mut current = Framebuffer::new(
        WIDTH,
        HEIGHT,
        SCALE,
    );

    let mut next = Framebuffer::new(
        WIDTH,
        HEIGHT,
        SCALE,
    );

    // =========================
    // Still Lifes
    // =========================

    block(&mut current, 5, 5);
    boat(&mut current, 25, 5);
    beehive(&mut current, 45, 5);
    loaf(&mut current, 65, 5);
    tub(&mut current, 85, 5);

    block(&mut current, 5, 90);
    boat(&mut current, 35, 90);
    beehive(&mut current, 60, 90);

    // =========================
    // Oscillators
    // =========================

    blinker(&mut current, 10, 35);
    blinker(&mut current, 80, 40);

    toad(&mut current, 35, 35);
    toad(&mut current, 55, 55);

    beacon(&mut current, 60, 35);
    beacon(&mut current, 15, 60);

    // =========================
    // Spaceships
    // =========================

    glider(&mut current, 10, 70);
    glider(&mut current, 40, 70);
    glider(&mut current, 75, 15);
    glider(&mut current, 90, 75);

    lwss(&mut current, 70, 70);
    lwss(&mut current, 20, 50);

    // =========================
    // Bucle principal
    // =========================

    while !rl.window_should_close() {

        game::update(
            &current,
            &mut next,
        );

        std::mem::swap(
            &mut current,
            &mut next,
        );

        {
            let mut d = rl.begin_drawing(&thread);

            d.clear_background(Color::BLACK);

            current.render(&mut d);
        }

        // Guarda únicamente los primeros 150 frames
        if frame < 150 {

            let filename = format!(
                "frames/frame_{:04}.png",
                frame,
            );

            rl.take_screenshot(&thread, &filename);
        }

        frame += 1;
    }

}