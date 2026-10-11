use macroquad::prelude::*;
use crate::assets::Assets;
use crate::gun::{Gun, GunState};
use crate::juice::JuiceManager;
use crate::obstacles::ObstacleManager;
use crate::particles::ParticleSystem;
use crate::ui::{Viewport, UI};

pub struct Game {
    pub gun: Gun,
    pub obstacles: ObstacleManager,
    pub particles: ParticleSystem,
    pub juice: JuiceManager,
    pub ui: UI,
    pub score: u32,
    pub high_score: u32,
    pub camera_pos: Vec2,
    pub game_over_timer: f32,
}

impl Game {
    pub const CAMERA_LEAD_X: f32 = 80.0;
    pub const CAMERA_LERP_SPEED_X: f32 = 9.0;
    pub const CAMERA_LERP_SPEED_Y: f32 = 3.5;
    pub const CAMERA_MIN_Y: f32 = 360.0;
    pub const CAMERA_MAX_Y: f32 = 440.0;

    pub fn new() -> Self {
        Self {
            gun: Gun::new(),
            obstacles: ObstacleManager::new(),
            particles: ParticleSystem::new(),
            juice: JuiceManager::new(),
            ui: UI::new(),
            score: 0,
            high_score: 0,
            camera_pos: vec2(160.0 + Self::CAMERA_LEAD_X, 400.0),
            game_over_timer: 0.0,
        }
    }

    pub fn restart(&mut self) {
        self.gun.reset();
        self.obstacles.reset();
        self.particles.clear();
        self.score = 0;
        self.camera_pos = vec2(160.0 + Self::CAMERA_LEAD_X, 400.0);
        self.game_over_timer = 0.0;
    }

    pub fn handle_input(&mut self, virtual_mouse_pos: Vec2, tap_triggered: bool, assets: &Assets) {
        if !tap_triggered {
            return;
        }

        match self.gun.state {
            GunState::Ready => {
                self.gun.start_flying();
                self.gun.shoot(&mut self.juice, &mut self.particles, assets);
            }
            GunState::Flying => {
                self.gun.shoot(&mut self.juice, &mut self.particles, assets);
            }
            GunState::Dead => {
                // Restart when tapping restart button or anywhere after cooldown
                let btn_rect = Rect::new(150.0, 535.0, 180.0, 48.0);
                let hit_btn = btn_rect.contains(virtual_mouse_pos);
                if self.game_over_timer >= 0.45 || hit_btn {
                    if let Some(snd) = &assets.snd_click {
                        macroquad::audio::play_sound_once(snd);
                    }
                    self.restart();
                }
            }
        }
    }

    pub fn update(&mut self, raw_dt: f32, assets: &Assets) {
        let (is_hit_stopped, dt) = self.juice.update(raw_dt);
        if is_hit_stopped {
            return;
        }

        self.ui.update(raw_dt);

        // Update gun
        self.gun.update(dt, &mut self.juice, assets);

        // Update camera position with smooth acceleration tracking
        match self.gun.state {
            GunState::Ready => {
                self.camera_pos = vec2(160.0 + Self::CAMERA_LEAD_X, 400.0);
            }
            GunState::Flying => {
                let target_x = self.gun.pos.x + Self::CAMERA_LEAD_X;
                let t_x = (Self::CAMERA_LERP_SPEED_X * dt).min(1.0);
                self.camera_pos.x += (target_x - self.camera_pos.x) * t_x;

                let target_y = (self.gun.pos.y * 0.35 + 240.0).clamp(Self::CAMERA_MIN_Y, Self::CAMERA_MAX_Y);
                let t_y = (Self::CAMERA_LERP_SPEED_Y * dt).min(1.0);
                self.camera_pos.y += (target_y - self.camera_pos.y) * t_y;
            }
            GunState::Dead => {
                self.game_over_timer += raw_dt;
                // Camera remains static on defeat while gun tumbles out of play
            }
        }

        // Update particles
        self.particles.update(dt, self.camera_pos.x);

        // Update obstacles
        if self.gun.state == GunState::Flying {
            let (passed, bonus) = self.obstacles.update(
                dt,
                self.camera_pos.x,
                self.gun.pos.x,
                self.score,
                &mut self.particles,
                assets,
            );
            if passed {
                self.score += 1;
                self.particles.add_floating_text(
                    "+1",
                    vec2(self.gun.pos.x, self.gun.pos.y - 30.0),
                    WHITE,
                    26.0,
                );
            }
            if bonus > 0 {
                self.score += bonus;
            }

            if self.score > self.high_score {
                self.high_score = self.score;
            }

            // Obstacle collision check
            if self.obstacles.check_collision(self.gun.pos, self.gun.get_bounding_radius()) {
                self.gun.die(&mut self.juice, assets);
            }
        }
    }

    pub fn draw(&self, assets: &Assets, viewport: &Viewport) {
        // Clear screen outside viewport with pure black letterboxing
        clear_background(BLACK);

        // 1. World pass: camera follows gun with acceleration and screen shake
        let shake = self.juice.get_shake_offset();
        let world_cam_target = self.camera_pos - shake;
        viewport.set_world_camera(world_cam_target);

        // A. Sky background (sticks with camera view)
        draw_texture_ex(
            &assets.bg_sky,
            world_cam_target.x - 240.0,
            world_cam_target.y - 400.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(Viewport::VIRTUAL_WIDTH, Viewport::VIRTUAL_HEIGHT)),
                ..Default::default()
            },
        );

        // B. City skyline parallax layer
        let city_y = 410.0;
        let city_h = 280.0;
        let city_parallax_factor = 0.35;
        let city_shift = (world_cam_target.x * city_parallax_factor).rem_euclid(480.0);
        let city_base_x = (world_cam_target.x - 240.0) - city_shift;
        for i in -1..=2 {
            draw_texture_ex(
                &assets.bg_city,
                city_base_x + i as f32 * 480.0,
                city_y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(480.0, city_h)),
                    ..Default::default()
                },
            );
        }

        // C. Obstacle pipes and targets (static in world coordinates)
        self.obstacles.draw(assets);

        // D. Ground layer (static in world coordinates at y = 690.0)
        let ground_y = 690.0;
        let ground_h = 240.0;
        let ground_tile_idx = ((world_cam_target.x - 240.0) / 480.0).floor() as i32;
        for i in -1..=2 {
            let tile_x = (ground_tile_idx + i) as f32 * 480.0;
            draw_texture_ex(
                &assets.ground,
                tile_x,
                ground_y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(480.0, ground_h)),
                    ..Default::default()
                },
            );
        }

        // E. Particles in world coordinates (bullets, casings, smoke, sparks, floating text)
        self.particles.draw(assets);

        // F. Player Gun in world coordinates
        self.gun.draw(assets);

        // 2. UI pass: static overlay in screen space
        viewport.set_ui_camera();

        match self.gun.state {
            GunState::Ready => {
                self.ui.draw_ready();
            }
            GunState::Flying => {
                self.ui.draw_hud(self.score);
            }
            GunState::Dead => {
                self.ui.draw_game_over(self.score, self.high_score);
            }
        }

        // 3. Screen Flash juice (drawn over full virtual viewport)
        self.juice.draw_flash(Viewport::VIRTUAL_WIDTH, Viewport::VIRTUAL_HEIGHT);

        Viewport::reset_camera();
    }
}
