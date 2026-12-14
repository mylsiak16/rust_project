use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PlayerState {
    Running,
    Jumping,
    Sliding,
    Trucking,
}

pub struct Player {
    x: f32,
    bottom_y: f32,
    velocity_y: f32,
    state: PlayerState,
    stamina: f32,
    max_stamina: f32,
}

impl Player {
    pub fn new(x: f32, ground_y: f32) -> Self {
        Self {
            x,
            bottom_y: ground_y,
            velocity_y: 0.0,
            state: PlayerState::Running,
            stamina: 100.0,
            max_stamina: 100.0,
        }
    }

    pub fn draw(&self) {
        let width = 30.0;
        let height = 50.0;
        let top_y = self.bottom_y - height;
        draw_rectangle(self.x, top_y, width, height, BLUE);
    }
}