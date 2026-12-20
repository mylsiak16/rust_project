use macroquad::prelude::*;
const YARD_LINE_SPACING: f32 = 120.0;

pub struct Background {
    scroll_offset: f32,
}

impl Background {
    pub fn new() -> Self {
        Self { scroll_offset: 0.0 }
    }
    
    pub fn update(&mut self, dt: f32, speed: f32) {
        self.scroll_offset = (self.scroll_offset + speed * dt) % (YARD_LINE_SPACING * 2.0);
    }

    pub fn draw(&self, ground_y: f32) {
        let width = screen_width();
        let height = screen_height();
        let grass_height = height - ground_y;

        clear_background(Color::from_rgba(30, 40, 60, 255));

        let grass_dark = Color::from_rgba(25, 106, 60, 255);
        let grass_light = Color::from_rgba(30, 130, 70, 255);

        let mut x = -self.scroll_offset;
        let mut stripe_index = 0;

        while x < width {
            let color = if stripe_index % 2 == 0 {
                grass_dark
            } else {
                grass_light
            };

            draw_rectangle(x, ground_y, YARD_LINE_SPACING, grass_height, color);
            draw_line(x, ground_y, x, height, 2.0, WHITE);

            x += YARD_LINE_SPACING;
            stripe_index += 1;
        }

        draw_line(0.0, ground_y, width, ground_y, 4.0, WHITE);
    }
}