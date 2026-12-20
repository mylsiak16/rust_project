mod background;
mod game;
mod player;
mod enemy;

use game::Game;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        fullscreen: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();

    loop {
        let dt = get_frame_time();
        game.update(dt);
        game.draw();

        next_frame().await;
        if is_key_pressed(KeyCode::Escape) { break; }
    }
}