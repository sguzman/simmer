mod ai;
mod app;
mod audio;
mod core;
mod export;
mod render;
mod scenario;
mod sim;
mod ui;

fn main() {
    let mut app = app::build_app();
    app.run();
}
