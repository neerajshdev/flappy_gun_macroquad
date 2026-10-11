use macroquad::prelude::*;

pub struct JuiceManager {
    trauma: f32,
    shake_timer: f32,
    flash_color: Color,
    flash_timer: f32,
    flash_duration: f32,
    hit_stop_timer: f32,
    bullet_time: f32,
}

impl JuiceManager {
    pub fn new() -> Self {
        Self {
            trauma: 0.0,
            shake_timer: 0.0,
            flash_color: Color::new(1.0, 1.0, 1.0, 0.0),
            flash_timer: 0.0,
            flash_duration: 0.0,
            hit_stop_timer: 0.0,
            bullet_time: 1.0,
        }
    }

    pub fn add_trauma(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).clamp(0.0, 1.0);
    }

    pub fn flash(&mut self, color: Color, duration: f32) {
        self.flash_color = color;
        self.flash_timer = duration;
        self.flash_duration = duration;
    }

    pub fn hit_stop(&mut self, duration: f32) {
        self.hit_stop_timer = duration;
    }

    pub fn set_bullet_time(&mut self, scale: f32) {
        self.bullet_time = scale.clamp(0.45, 1.0);
    }

    pub fn bullet_time(&self) -> f32 {
        self.bullet_time
    }

    pub fn update(&mut self, raw_dt: f32) -> (bool, f32) {
        // Hit stop pause
        if self.hit_stop_timer > 0.0 {
            self.hit_stop_timer -= raw_dt;
            return (true, 0.0);
        }

        let effective_dt = raw_dt * self.bullet_time;

        // Trauma decay
        if self.trauma > 0.0 {
            self.trauma = (self.trauma - raw_dt * 1.5).max(0.0);
            self.shake_timer += raw_dt * 30.0;
        }

        // Screen flash timer
        if self.flash_timer > 0.0 {
            self.flash_timer -= raw_dt;
        }

        (false, effective_dt)
    }

    pub fn get_shake_offset(&self) -> Vec2 {
        if self.trauma <= 0.001 {
            return Vec2::ZERO;
        }
        let shake = self.trauma * self.trauma;
        let max_offset = 14.0;
        let x = (self.shake_timer.sin() * 1.7).sin() * max_offset * shake;
        let y = ((self.shake_timer * 1.3).cos() * 1.4).sin() * max_offset * shake;
        Vec2::new(x, y)
    }

    pub fn draw_flash(&self, screen_w: f32, screen_h: f32) {
        if self.flash_timer > 0.0 && self.flash_duration > 0.0 {
            let alpha = (self.flash_timer / self.flash_duration) * self.flash_color.a;
            draw_rectangle(
                0.0,
                0.0,
                screen_w,
                screen_h,
                Color::new(self.flash_color.r, self.flash_color.g, self.flash_color.b, alpha),
            );
        }
    }
}
