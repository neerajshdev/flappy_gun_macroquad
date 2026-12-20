use macroquad::prelude::*;
use crate::ads::{AdEvent, AdManager};
use crate::assets::Assets;
use crate::gun::{Gun, GunState};
use crate::juice::JuiceManager;
use crate::leaderboard::LeaderboardManager;
use crate::obstacles::ObstacleManager;
use crate::particles::ParticleSystem;
use crate::platform;
use crate::ui::{Viewport, UI};

pub struct Game {
    pub gun: Gun,
    pub obstacles: ObstacleManager,
    pub particles: ParticleSystem,
    pub juice: JuiceManager,
    pub ui: UI,
    pub leaderboard: LeaderboardManager,
    pub ads: AdManager,
    pub show_leaderboard: bool,
    pub score: u32,
    pub high_score: u32,
    pub camera_pos: Vec2,
    pub game_over_timer: f32,
    pub bgm_playing: bool,
    pub revives_used: u32,
    pub death_pos: Vec2,
}

impl Game {
    pub const CAMERA_LEAD_X: f32 = 80.0;
    pub const CAMERA_LERP_SPEED_X: f32 = 9.0;
    pub const CAMERA_LERP_SPEED_Y: f32 = 3.5;
    pub const CAMERA_MIN_Y: f32 = 360.0;
    pub const CAMERA_MAX_Y: f32 = 440.0;
    pub const MAX_REVIVES: u32 = 2;

    pub fn new() -> Self {
        let leaderboard = LeaderboardManager::new();
        let high_score = leaderboard.auth.cached_best_score;

        Self {
            gun: Gun::new(),
            obstacles: ObstacleManager::new(),
            particles: ParticleSystem::new(),
            juice: JuiceManager::new(),
            ui: UI::new(),
            leaderboard,
            ads: AdManager::new(),
            show_leaderboard: false,
            score: 0,
            high_score,
            camera_pos: vec2(160.0 + Self::CAMERA_LEAD_X, 400.0),
            game_over_timer: 0.0,
            bgm_playing: false,
            revives_used: 0,
            death_pos: vec2(160.0, 380.0),
        }
    }

    pub fn start_bgm(&mut self, assets: &Assets) {
        if !self.bgm_playing {
            if let Some(bgm) = &assets.snd_bgm {
                macroquad::audio::play_sound(
                    bgm,
                    macroquad::audio::PlaySoundParams {
                        looped: true,
                        volume: 0.5,
                    },
                );
                self.bgm_playing = true;
            }
        } else if let Some(bgm) = &assets.snd_bgm {
            macroquad::audio::set_sound_volume(bgm, 0.5);
        }
    }

    pub fn duck_bgm(&self, assets: &Assets) {
        if let Some(bgm) = &assets.snd_bgm {
            macroquad::audio::set_sound_volume(bgm, 0.18);
        }
    }

    pub fn restart(&mut self, assets: &Assets) {
        // If run is being forfeited/restarted with a score, ensure it's submitted
        if self.score > 0 {
            self.leaderboard.submit_score(self.score);
        }
        self.gun.reset();
        self.obstacles.reset();
        self.particles.clear();
        self.score = 0;
        self.revives_used = 0;
        self.death_pos = vec2(160.0, 380.0);
        self.camera_pos = vec2(160.0 + Self::CAMERA_LEAD_X, 400.0);
        self.game_over_timer = 0.0;
        self.show_leaderboard = false;
        self.ads.reset();
        self.start_bgm(assets);
    }

    pub fn revive(&mut self, assets: &Assets) {
        if self.revives_used >= Self::MAX_REVIVES {
            return;
        }
        self.revives_used += 1;
        self.gun.revive_at(self.death_pos);
        self.obstacles.clear_near(self.death_pos.x);
        self.camera_pos = vec2(
            self.gun.pos.x + Self::CAMERA_LEAD_X,
            (self.gun.pos.y * 0.35 + 240.0).clamp(Self::CAMERA_MIN_Y, Self::CAMERA_MAX_Y),
        );
        self.game_over_timer = 0.0;
        self.show_leaderboard = false;
        self.juice.flash(Color::new(1.0, 0.85, 0.2, 0.45), 0.25);
        if let Some(snd) = &assets.snd_score {
            macroquad::audio::play_sound_once(snd);
        }
        self.start_bgm(assets);
    }

    pub fn handle_input(&mut self, virtual_mouse_pos: Vec2, tap_triggered: bool, assets: &Assets, viewport: &Viewport) {
        if !tap_triggered {
            return;
        }

        // Ensure BGM is playing on user interaction
        self.start_bgm(assets);

        // Leaderboard modal interaction intercept
        if self.show_leaderboard {
            let (card_rect, refresh_rect, close_rect) = UI::leaderboard_modal_rects(viewport.virtual_width, viewport.virtual_height);
            if refresh_rect.contains(virtual_mouse_pos) {
                if let Some(snd) = &assets.snd_click {
                    macroquad::audio::play_sound_once(snd);
                }
                self.leaderboard.fetch_top5();
            } else if close_rect.contains(virtual_mouse_pos) || !card_rect.contains(virtual_mouse_pos) {
                if let Some(snd) = &assets.snd_click {
                    macroquad::audio::play_sound_once(snd);
                }
                self.show_leaderboard = false;
            }
            return;
        }

        match self.gun.state {
            GunState::Ready => {
                let lb_btn = UI::ready_leaderboard_button_rect(viewport.virtual_width, viewport.virtual_height);
                if lb_btn.contains(virtual_mouse_pos) {
                    if let Some(snd) = &assets.snd_click {
                        macroquad::audio::play_sound_once(snd);
                    }
                    self.show_leaderboard = true;
                    self.leaderboard.fetch_top5();
                    return;
                }

                // Privacy policy link (compliance disclosure) — must not launch a run.
                let privacy_btn = UI::ready_privacy_button_rect(viewport.virtual_width, viewport.virtual_height);
                if privacy_btn.contains(virtual_mouse_pos) {
                    if let Some(snd) = &assets.snd_click {
                        macroquad::audio::play_sound_once(snd);
                    }
                    platform::open_privacy_policy();
                    return;
                }

                self.gun.start_flying();
                self.gun.shoot(&mut self.juice, &mut self.particles, assets);
            }
            GunState::Flying => {
                self.gun.shoot(&mut self.juice, &mut self.particles, assets);
            }
            GunState::Dead => {
                let revives_remaining = Self::MAX_REVIVES.saturating_sub(self.revives_used);
                let buttons = UI::game_over_button_rects(viewport.virtual_width, viewport.virtual_height, revives_remaining);

                if buttons.leaderboard.contains(virtual_mouse_pos) {
                    if let Some(snd) = &assets.snd_click {
                        macroquad::audio::play_sound_once(snd);
                    }
                    self.show_leaderboard = true;
                    self.leaderboard.fetch_top5();
                    return;
                }

                // Check revive button tap — gated behind a rewarded ad
                if let Some(revive_btn) = buttons.revive {
                    if revive_btn.contains(virtual_mouse_pos) {
                        if let Some(snd) = &assets.snd_click {
                            macroquad::audio::play_sound_once(snd);
                        }
                        self.ads.show_rewarded();
                        return;
                    }
                }

                // Check restart button tap or anywhere after cooldown
                if self.game_over_timer >= 0.45 || buttons.restart.contains(virtual_mouse_pos) {
                    if let Some(snd) = &assets.snd_click {
                        macroquad::audio::play_sound_once(snd);
                    }
                    self.restart(assets);
                }
            }
        }
    }

    pub fn update(&mut self, raw_dt: f32, assets: &Assets) {
        // Non-blocking update for leaderboard background responses
        self.leaderboard.update();
        if self.leaderboard.auth.cached_best_score > self.high_score {
            self.high_score = self.leaderboard.auth.cached_best_score;
        }

        // React to rewarded-ad events (revive gating + BGM duck/mute/restore)
        if let Some(event) = self.ads.update() {
            match event {
                AdEvent::RewardedShown => {
                    if let Some(bgm) = &assets.snd_bgm {
                        macroquad::audio::set_sound_volume(bgm, 0.0);
                    }
                }
                AdEvent::RewardEarned => {
                    self.revive(assets);
                }
                AdEvent::RewardedDismissedEarly => {
                    self.duck_bgm(assets);
                }
                AdEvent::RewardedUnavailable => {
                    // No revive granted; REVIVE button shows "AD UNAVAILABLE — RETRY".
                }
                AdEvent::RewardedCached => {}
            }
        }

        let (is_hit_stopped, dt) = self.juice.update(raw_dt);
        if is_hit_stopped {
            return;
        }

        self.ui.update(raw_dt);

        let was_flying = self.gun.state == GunState::Flying;
        // Update gun
        self.gun.update(dt, &mut self.juice, assets);
        if was_flying && self.gun.state == GunState::Dead {
            self.duck_bgm(assets);
            self.death_pos = self.gun.pos;
            // Prefetch a rewarded ad for the revive prompt (when revives remain)
            if self.revives_used < Self::MAX_REVIVES {
                self.ads.cache_rewarded();
            }
            // Only auto-submit if out of revives (run ended)
            if self.revives_used >= Self::MAX_REVIVES {
                self.leaderboard.submit_score(self.score);
            }
        }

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

            // Obstacle collision check (skipped during invulnerability)
            if self.gun.invulnerability_timer <= 0.0
                && self.obstacles.check_collision(self.gun.pos, self.gun.get_bounding_radius())
            {
                self.death_pos = self.gun.pos;
                self.gun.die(&mut self.juice, assets);
                self.duck_bgm(assets);
                // Prefetch a rewarded ad for the revive prompt (when revives remain)
                if self.revives_used < Self::MAX_REVIVES {
                    self.ads.cache_rewarded();
                }
                if self.revives_used >= Self::MAX_REVIVES {
                    self.leaderboard.submit_score(self.score);
                }
            }
        }
    }

    pub fn draw(&self, assets: &Assets, viewport: &Viewport) {
        // Clear background
        clear_background(BLACK);

        // 1. World pass: camera follows gun with acceleration and screen shake
        let shake = self.juice.get_shake_offset();
        let world_cam_target = self.camera_pos - shake;
        viewport.set_world_camera(world_cam_target);

        // A. Sky background - dynamically covers full virtual viewport
        draw_texture_ex(
            &assets.bg_sky,
            world_cam_target.x - viewport.virtual_width * 0.5,
            world_cam_target.y - viewport.virtual_height * 0.5,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(viewport.virtual_width, viewport.virtual_height)),
                ..Default::default()
            },
        );

        // B. City skyline parallax layer
        let city_y = 410.0;
        let city_h = 280.0;
        let city_parallax_factor = 0.35;
        let city_shift = (world_cam_target.x * city_parallax_factor).rem_euclid(480.0);
        let city_base_x = (world_cam_target.x - viewport.virtual_width * 0.5) - city_shift;
        let tiles_needed = ((viewport.virtual_width / 480.0).ceil() as i32) + 2;
        for i in -1..=tiles_needed {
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

        // C. Obstacle pipes and targets
        self.obstacles.draw(assets);

        // D. Ground layer - dynamically extends below lowest visible world Y
        let ground_y = 690.0;
        let lowest_visible_y = world_cam_target.y + viewport.virtual_height * 0.5;
        let ground_h = (lowest_visible_y - ground_y + 120.0).max(300.0);
        let ground_tile_idx = ((world_cam_target.x - viewport.virtual_width * 0.5) / 480.0).floor() as i32;
        for i in -1..=tiles_needed {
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

        // E. Particles in world coordinates
        self.particles.draw(assets);

        // F. Player Gun in world coordinates
        self.gun.draw(assets);

        // 2. UI pass: static overlay in screen space
        viewport.set_ui_camera();

        match self.gun.state {
            GunState::Ready => {
                self.ui.draw_ready(viewport.virtual_width, viewport.virtual_height);
            }
            GunState::Flying => {
                self.ui.draw_hud(self.score, viewport.virtual_width);
            }
            GunState::Dead => {
                let revives_remaining = Self::MAX_REVIVES.saturating_sub(self.revives_used);
                self.ui.draw_game_over(
                    self.score,
                    self.high_score,
                    revives_remaining,
                    self.ads.status,
                    viewport.virtual_width,
                    viewport.virtual_height,
                );
            }
        }

        // 3. Leaderboard modal overlay (if open)
        if self.show_leaderboard {
            self.ui.draw_leaderboard_modal(
                &self.leaderboard,
                self.high_score,
                viewport.virtual_width,
                viewport.virtual_height,
            );
        }

        // 4. Screen Flash juice
        self.juice.draw_flash(viewport.virtual_width, viewport.virtual_height);

        Viewport::reset_camera();
    }
}
