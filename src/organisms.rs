use crate::framebuffer::Framebuffer;
use raylib::prelude::*;

pub fn glider(
    framebuffer: &mut Framebuffer,
    x: i32,
    y: i32,
) {

    //Glider
    framebuffer.put_pixel(x + 1, y, Color::WHITE);

    framebuffer.put_pixel(x + 2, y + 1, Color::WHITE);

    framebuffer.put_pixel(x, y + 2, Color::WHITE);
    framebuffer.put_pixel(x + 1, y + 2, Color::WHITE);
    framebuffer.put_pixel(x + 2, y + 2, Color::WHITE);
}

pub fn block(
    framebuffer: &mut Framebuffer,
    x: i32,
    y: i32,
) {

    //Block
    framebuffer.put_pixel(x, y, Color::WHITE);
    framebuffer.put_pixel(x + 1, y, Color::WHITE);
    framebuffer.put_pixel(x, y + 1, Color::WHITE);
    framebuffer.put_pixel(x + 1, y + 1, Color::WHITE);
}

pub fn blinker(framebuffer: &mut Framebuffer, x: i32, y: i32) {
    framebuffer.put_pixel(x, y, Color::WHITE);
    framebuffer.put_pixel(x + 1, y, Color::WHITE);
    framebuffer.put_pixel(x + 2, y, Color::WHITE);
}

pub fn beacon(framebuffer: &mut Framebuffer, x: i32, y: i32) {

    framebuffer.put_pixel(x, y, Color::WHITE);
    framebuffer.put_pixel(x + 1, y, Color::WHITE);
    framebuffer.put_pixel(x, y + 1, Color::WHITE);
    framebuffer.put_pixel(x + 1, y + 1, Color::WHITE);

    framebuffer.put_pixel(x + 2, y + 2, Color::WHITE);
    framebuffer.put_pixel(x + 3, y + 2, Color::WHITE);
    framebuffer.put_pixel(x + 2, y + 3, Color::WHITE);
    framebuffer.put_pixel(x + 3, y + 3, Color::WHITE);

}

pub fn toad(framebuffer: &mut Framebuffer, x: i32, y: i32) {

    framebuffer.put_pixel(x + 1, y, Color::WHITE);
    framebuffer.put_pixel(x + 2, y, Color::WHITE);
    framebuffer.put_pixel(x + 3, y, Color::WHITE);

    framebuffer.put_pixel(x, y + 1, Color::WHITE);
    framebuffer.put_pixel(x + 1, y + 1, Color::WHITE);
    framebuffer.put_pixel(x + 2, y + 1, Color::WHITE);

}

pub fn boat(framebuffer: &mut Framebuffer, x: i32, y: i32) {

    framebuffer.put_pixel(x, y, Color::WHITE);
    framebuffer.put_pixel(x + 1, y, Color::WHITE);

    framebuffer.put_pixel(x, y + 1, Color::WHITE);
    framebuffer.put_pixel(x + 2, y + 1, Color::WHITE);

    framebuffer.put_pixel(x + 1, y + 2, Color::WHITE);

}

pub fn beehive(framebuffer: &mut Framebuffer, x: i32, y: i32) {

    framebuffer.put_pixel(x + 1, y, Color::WHITE);
    framebuffer.put_pixel(x + 2, y, Color::WHITE);

    framebuffer.put_pixel(x, y + 1, Color::WHITE);
    framebuffer.put_pixel(x + 3, y + 1, Color::WHITE);

    framebuffer.put_pixel(x + 1, y + 2, Color::WHITE);
    framebuffer.put_pixel(x + 2, y + 2, Color::WHITE);

}

pub fn loaf(framebuffer: &mut Framebuffer, x: i32, y: i32) {

    framebuffer.put_pixel(x + 1, y, Color::WHITE);
    framebuffer.put_pixel(x + 2, y, Color::WHITE);

    framebuffer.put_pixel(x, y + 1, Color::WHITE);
    framebuffer.put_pixel(x + 3, y + 1, Color::WHITE);

    framebuffer.put_pixel(x + 1, y + 2, Color::WHITE);
    framebuffer.put_pixel(x + 3, y + 2, Color::WHITE);

    framebuffer.put_pixel(x + 2, y + 3, Color::WHITE);

}

pub fn tub(framebuffer: &mut Framebuffer, x: i32, y: i32) {

    framebuffer.put_pixel(x + 1, y, Color::WHITE);

    framebuffer.put_pixel(x, y + 1, Color::WHITE);
    framebuffer.put_pixel(x + 2, y + 1, Color::WHITE);

    framebuffer.put_pixel(x + 1, y + 2, Color::WHITE);

}

pub fn lwss(framebuffer: &mut Framebuffer, x: i32, y: i32) {

    framebuffer.put_pixel(x + 1, y, Color::WHITE);
    framebuffer.put_pixel(x + 2, y, Color::WHITE);
    framebuffer.put_pixel(x + 3, y, Color::WHITE);
    framebuffer.put_pixel(x + 4, y, Color::WHITE);

    framebuffer.put_pixel(x, y + 1, Color::WHITE);
    framebuffer.put_pixel(x + 4, y + 1, Color::WHITE);

    framebuffer.put_pixel(x + 4, y + 2, Color::WHITE);

    framebuffer.put_pixel(x, y + 3, Color::WHITE);
    framebuffer.put_pixel(x + 3, y + 3, Color::WHITE);

}