use crate::enemy::Opponent;
use crate::player::Player;
use crate::background::Background;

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
    background: Background,
    world_speed: f32,
    distance: f32,
    bonus_points: f32,
    enemy_spawn_timer: f32,
    field_offset: f32,
}

impl Game {
    pub fn new() -> Self {
        Self {
            state: GameState::Playing,
            player: Player::new(160.0, Self::ground_y()),
            opponents: Vec::new(),
            background: Background::new(),
            world_speed: 200.0,
            distance: 0.0,
            bonus_points: 0.0,    //touchdown, przejscie przeciwnika?
            enemy_spawn_timer: 0.0,
            field_offset: 0.0,
        }
    }

    fn ground_y() -> f32 {
        screen_height() * 0.7
    }

    pub fn update(&mut self, dt: f32) {
        if self.state == GameState::Playing {
            self.background.update(dt, self.world_speed);
            self.distance += self.world_speed * dt;
            if is_key_pressed(KeyCode::Up) {
                self.player.jump();
            }
            if is_key_pressed(KeyCode::Down) {
                self.player.slide();
            }            
            self.player.update(dt, Self::ground_y());
        }
    }

    pub fn draw(&self) {
        self.background.draw(Self::ground_y());
        self.player.draw();
    }
}