use macroquad::prelude::*;

pub struct Viewport {
    pub scale: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub width: f32,
    pub height: f32,
}

impl Viewport {
    pub const VIRTUAL_WIDTH: f32 = 480.0;
    pub const VIRTUAL_HEIGHT: f32 = 800.0;

    pub fn compute() -> Self {
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / Self::VIRTUAL_WIDTH).min(sh / Self::VIRTUAL_HEIGHT);
        let width = Self::VIRTUAL_WIDTH * scale;
        let height = Self::VIRTUAL_HEIGHT * scale;
        let offset_x = (sw - width) * 0.5;
        let offset_y = (sh - height) * 0.5;

        Self {
            scale,
            offset_x,
            offset_y,
            width,
            height,
        }
    }

    pub fn to_virtual(&self, screen_pos: Vec2) -> Vec2 {
        vec2(
            (screen_pos.x - self.offset_x) / self.scale,
            (screen_pos.y - self.offset_y) / self.scale,
        )
    }

    pub fn set_world_camera(&self, target: Vec2) {
        let gl_y = (screen_height() - (self.offset_y + self.height)).max(0.0);
        let camera = Camera2D {
            target,
            zoom: vec2(2.0 / Self::VIRTUAL_WIDTH, 2.0 / Self::VIRTUAL_HEIGHT),
            viewport: Some((
                self.offset_x as i32,
                gl_y as i32,
                self.width as i32,
                self.height as i32,
            )),
            ..Default::default()
        };
        macroquad::camera::set_camera(&camera);
    }

    pub fn set_ui_camera(&self) {
        let gl_y = (screen_height() - (self.offset_y + self.height)).max(0.0);
        let camera = Camera2D {
            target: vec2(Self::VIRTUAL_WIDTH * 0.5, Self::VIRTUAL_HEIGHT * 0.5),
            zoom: vec2(2.0 / Self::VIRTUAL_WIDTH, 2.0 / Self::VIRTUAL_HEIGHT),
            viewport: Some((
                self.offset_x as i32,
                gl_y as i32,
                self.width as i32,
                self.height as i32,
            )),
            ..Default::default()
        };
        macroquad::camera::set_camera(&camera);
    }

    pub fn reset_camera() {
        macroquad::camera::set_default_camera();
    }
}

pub struct UI {
    pub prompt_timer: f32,
}

impl UI {
    pub fn new() -> Self {
        Self { prompt_timer: 0.0 }
    }

    pub fn update(&mut self, dt: f32) {
        self.prompt_timer += dt * 3.5;
    }

    pub fn draw_ready(&self) {
        // Title banner
        let title = "FLAPPY GUN";
        let font_size = 56.0;
        let text_dim = measure_text(title, None, font_size as u16, 1.0);
        let center_x = Viewport::VIRTUAL_WIDTH * 0.5;

        // Title drop shadow
        draw_text(
            title,
            center_x - text_dim.width * 0.5 + 4.0,
            180.0 + 4.0,
            font_size,
            Color::new(0.0, 0.0, 0.0, 0.6),
        );
        // Title main
        draw_text(
            title,
            center_x - text_dim.width * 0.5,
            180.0,
            font_size,
            GOLD,
        );

        // Subtitle prompt
        let prompt = "TAP TO SHOOT";
        let alpha = 0.5 + (self.prompt_timer.sin() * 0.5).abs() * 0.5;
        let prompt_dim = measure_text(prompt, None, 28, 1.0);

        draw_text(
            prompt,
            center_x - prompt_dim.width * 0.5 + 2.0,
            500.0 + 2.0,
            28.0,
            Color::new(0.0, 0.0, 0.0, alpha * 0.7),
        );
        draw_text(
            prompt,
            center_x - prompt_dim.width * 0.5,
            500.0,
            28.0,
            Color::new(1.0, 1.0, 1.0, alpha),
        );

        // Physics instruction hint
        let hint = "Recoil propels you!";
        let hint_dim = measure_text(hint, None, 20, 1.0);
        draw_text(
            hint,
            center_x - hint_dim.width * 0.5,
            540.0,
            20.0,
            Color::new(0.8, 0.9, 1.0, 0.75),
        );
    }

    pub fn draw_hud(&self, score: u32) {
        let text = format!("{}", score);
        let font_size = 64.0;
        let text_dim = measure_text(&text, None, font_size as u16, 1.0);
        let center_x = Viewport::VIRTUAL_WIDTH * 0.5;

        // Shadow
        draw_text(
            &text,
            center_x - text_dim.width * 0.5 + 3.0,
            90.0 + 3.0,
            font_size,
            Color::new(0.0, 0.0, 0.0, 0.5),
        );
        // Foreground
        draw_text(
            &text,
            center_x - text_dim.width * 0.5,
            90.0,
            font_size,
            WHITE,
        );
    }

    pub fn draw_game_over(&self, score: u32, high_score: u32) -> Rect {
        let center_x = Viewport::VIRTUAL_WIDTH * 0.5;

        // Dark overlay panel
        let panel_w = 340.0;
        let panel_h = 240.0;
        let panel_x = center_x - panel_w * 0.5;
        let panel_y = 260.0;

        // Panel shadow & background
        draw_rectangle(panel_x + 6.0, panel_y + 6.0, panel_w, panel_h, Color::new(0.0, 0.0, 0.0, 0.4));
        draw_rectangle(panel_x, panel_y, panel_w, panel_h, Color::new(0.12, 0.14, 0.18, 0.94));
        draw_rectangle_lines(panel_x, panel_y, panel_w, panel_h, 3.0, Color::new(0.9, 0.75, 0.25, 0.8));

        // Game Over Banner
        let go_text = "GAME OVER";
        let go_dim = measure_text(go_text, None, 44, 1.0);
        draw_text(go_text, center_x - go_dim.width * 0.5 + 2.0, panel_y + 54.0 + 2.0, 44.0, BLACK);
        draw_text(go_text, center_x - go_dim.width * 0.5, panel_y + 54.0, 44.0, Color::new(1.0, 0.3, 0.3, 1.0));

        // Score display
        let score_text = format!("SCORE: {}", score);
        let score_dim = measure_text(&score_text, None, 28, 1.0);
        draw_text(&score_text, center_x - score_dim.width * 0.5, panel_y + 115.0, 28.0, WHITE);

        // Best score display
        let best_text = format!("BEST: {}", high_score);
        let best_dim = measure_text(&best_text, None, 28, 1.0);
        draw_text(&best_text, center_x - best_dim.width * 0.5, panel_y + 155.0, 28.0, GOLD);

        // Restart button
        let btn_w = 180.0;
        let btn_h = 48.0;
        let btn_x = center_x - btn_w * 0.5;
        let btn_y = panel_y + panel_h + 35.0;

        draw_rectangle(btn_x + 3.0, btn_y + 3.0, btn_w, btn_h, Color::new(0.0, 0.0, 0.0, 0.5));
        draw_rectangle(btn_x, btn_y, btn_w, btn_h, Color::new(0.2, 0.65, 0.35, 1.0));
        draw_rectangle_lines(btn_x, btn_y, btn_w, btn_h, 2.0, WHITE);

        let retry_text = "RESTART";
        let retry_dim = measure_text(retry_text, None, 26, 1.0);
        draw_text(
            retry_text,
            center_x - retry_dim.width * 0.5,
            btn_y + 33.0,
            26.0,
            WHITE,
        );

        Rect::new(btn_x, btn_y, btn_w, btn_h)
    }
}
