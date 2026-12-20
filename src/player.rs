use macroquad::prelude::*;

const GRAVITY: f32 = 5000.0;
const JUMP_VELOCITY: f32 = -1250.0;
const SLIDE_DURATION: f32 = 0.5;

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
    slide_timer: f32,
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
            slide_timer: 0.0,
        }
    }

    pub fn draw(&self) {
            let (width, height) = match self.state {
                PlayerState::Sliding => (75.0, 40.0),
                _ => (50.0, 75.0),
            };
            let top_y = self.bottom_y - height;
            draw_rectangle(self.x, top_y, width, height, BLUE);
        }

    pub fn jump(&mut self) {
        if self.state == PlayerState::Running {
            self.velocity_y = JUMP_VELOCITY;
            self.state = PlayerState::Jumping;
        }
    }

    pub fn slide(&mut self) {
        if self.state == PlayerState::Running {
            self.state = PlayerState::Sliding;
            self.slide_timer = SLIDE_DURATION;
        }
    }

    pub fn update(&mut self, dt: f32, ground_y: f32) {
        match self.state {
            PlayerState::Running => {}
            PlayerState::Jumping => {
                self.velocity_y += GRAVITY * dt;
                self.bottom_y += self.velocity_y * dt;
                if self.bottom_y >= ground_y {
                    self.bottom_y = ground_y;
                    self.velocity_y = 0.0;
                    self.state = PlayerState::Running;
                }
            }
            PlayerState::Sliding => {
                self.slide_timer -= dt;
                if self.slide_timer <= 0.0 {
                    self.slide_timer = 0.0;
                    self.state = PlayerState::Running;
                }
            }
            PlayerState::Trucking => {}
        }
    }

}