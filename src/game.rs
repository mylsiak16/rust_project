use crate::enemy::Opponent;
use crate::player::Player;

use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GameState {
    Menu,
    Playing,
    Paused,
    GameOver,
}

pub struct Game {
    state: GameState,
    player: Player,
    opponents: Vec<Opponent>,
    world_speed: f32,
    distance: f32,
    bonus_points: f32,
    enemy_spawn_timer: f32,
    field_offset: f32,
}

impl Game {
    pub fn new() -> Self {
        let ground_y = screen_height() * 0.8;
        Self {
            state: GameState::Playing,
            player: Player::new(160.0, ground_y),
            opponents: Vec::new(),
            world_speed: 350.0,
            distance: 0.0,
            bonus_points: 0,    //touchdown, przejscie przeciwnika?
            enemy_spawn_timer: 0.0,
            field_offset: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32) {}

    pub fn draw(&self) {
        clear_background(DARKGREEN);

        let ground_y = screen_height() * 0.8;
        draw_line(0.0, ground_y, screen_width(), ground_y, 4.0, WHITE);

        self.player.draw();
    }
}