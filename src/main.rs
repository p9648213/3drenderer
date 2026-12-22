use crate::app::run_event_loop;

mod app;
#[allow(dead_code)]
mod canvas;
#[allow(dead_code)]
mod vector;
#[allow(dead_code)]
mod mesh;
mod triangle;

fn main() {
    run_event_loop();
}
