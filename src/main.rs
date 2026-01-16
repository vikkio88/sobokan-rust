use std::path;

use ggez::{GameResult, conf, event};

use crate::game::Game;

mod game;

fn main() -> GameResult {
    let bld = ggez::ContextBuilder::new("sobo", "sobo")
        .window_setup(conf::WindowSetup::default().title("Rust Sobokan"))
        .window_mode(conf::WindowMode::default().dimensions(800., 600.))
        .add_resource_path(path::PathBuf::from("./resources"));
    let (ctx, el) = bld.build()?;
    let game = Game::new();
    event::run(ctx, el, game)
}
