use macroquad::prelude::*;
use crate::assets::Assets;
use crate::juice::JuiceManager;
use crate::particles::ParticleSystem;

#[derive(PartialEq, Clone, Copy)]
pub enum GunState {
    Ready,
    Flying,
    Dead,
}

pub struct Gun {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub rotation: f32,
    pub angular_velocity: f32,
    pub state: GunState,

    // Visual juice
    pub muzzle_flash_timer: f32,
    pub squash_timer: f32,
    pub ready_hover_time: f32,
    pub base_y: f32,
    pub invulnerability_timer: f32,
}

impl Gun {
    pub const RECOIL_FORCE: f32 = 420.0;
    pub const GRAVITY: f32 = 460.0;
    pub const MAX_FALL_SPEED: f32 = 420.0;
    pub const MAX_FORWARD_SPEED: f32 = 420.0;
    pub const MAX_BACKWARD_SPEED: f32 = 150.0;
    pub const HORIZONTAL_DRAG: f32 = 300.0;
    pub const TORQUE_KICK: f32 = 10.0;
    pub const ANGULAR_DRAG: f32 = 0.8;
    pub const MAX_SPIN_SPEED: f32 = 9.0;
    pub const FLOOR_Y: f32 = 710.0;
    pub const CEILING_Y: f32 = 20.0;

    pub fn new() -> Self {
        Self {
            pos: vec2(160.0, 380.0),
            velocity: Vec2::ZERO,
            rotation: 0.0,
            angular_velocity: 0.0,
            state: GunState::Ready,
            muzzle_flash_timer: 0.0,
            squash_timer: 0.0,
            ready_hover_time: 0.0,
            base_y: 380.0,
            invulnerability_timer: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.pos = vec2(160.0, 380.0);
        self.velocity = Vec2::ZERO;
        self.rotation = 0.0;
        self.angular_velocity = 0.0;
        self.state = GunState::Ready;
        self.muzzle_flash_timer = 0.0;
        self.squash_timer = 0.0;
        self.ready_hover_time = 0.0;
        self.base_y = 380.0;
        self.invulnerability_timer = 0.0;
    }

    pub fn start_flying(&mut self) {
        if self.state == GunState::Ready {
            self.state = GunState::Flying;
            self.velocity = Vec2::ZERO;
            self.angular_velocity = 0.0;
        }
    }

    pub fn shoot(&mut self, juice: &mut JuiceManager, particles: &mut ParticleSystem, assets: &Assets) {
        if self.state != GunState::Flying {
            return;
        }

        let fire_angle = self.rotation;
        let muzzle_forward = vec2(fire_angle.cos(), fire_angle.sin());

        // Newton's 3rd Law: Recoil impulse is exactly opposite to barrel direction
        let recoil_impulse = -muzzle_forward * Self::RECOIL_FORCE;

        // Horizontal recoil
        self.velocity.x = (self.velocity.x + recoil_impulse.x)
            .clamp(-Self::MAX_BACKWARD_SPEED, Self::MAX_FORWARD_SPEED);

        // Vertical recoil: firing downward gives upward lift, resetting heavy downward fall
        if recoil_impulse.y < 0.0 {
            self.velocity.y = self.velocity.y.min(0.0) + recoil_impulse.y;
        } else {
            self.velocity.y += recoil_impulse.y;
        }
        self.velocity.y = self.velocity.y.clamp(-Self::MAX_FALL_SPEED, Self::MAX_FALL_SPEED);

        // Counter-clockwise kick: smooth ~0.46s flips
        self.angular_velocity = ((self.angular_velocity * 0.25).min(0.0) - Self::TORQUE_KICK)
            .clamp(-Self::MAX_SPIN_SPEED, -Self::TORQUE_KICK * 0.8);

        // Visual juice
        self.muzzle_flash_timer = 0.06;
        self.squash_timer = 0.18;

        // Muzzle and ejector positions
        let muzzle_offset = vec2(38.0, 2.0); // Offset in gun local coordinates
        let rotated_muzzle = vec2(
            muzzle_offset.x * fire_angle.cos() - muzzle_offset.y * fire_angle.sin(),
            muzzle_offset.x * fire_angle.sin() + muzzle_offset.y * fire_angle.cos(),
        );
        let muzzle_pos = self.pos + rotated_muzzle;

        let ejector_offset = vec2(-12.0, -8.0);
        let rotated_ejector = vec2(
            ejector_offset.x * fire_angle.cos() - ejector_offset.y * fire_angle.sin(),
            ejector_offset.x * fire_angle.sin() + ejector_offset.y * fire_angle.cos(),
        );
        let ejector_pos = self.pos + rotated_ejector;

        // Spawns
        particles.spawn_bullet(muzzle_pos, fire_angle);
        particles.spawn_casing(ejector_pos, fire_angle);
        particles.spawn_smoke(muzzle_pos, fire_angle);

        // Audio & Juice
        if let Some(snd) = &assets.snd_shoot {
            macroquad::audio::play_sound_once(snd);
        }
        juice.add_trauma(0.18);
        juice.flash(Color::new(1.0, 1.0, 0.9, 0.18), 0.04);
    }

    pub fn revive_at(&mut self, death_pos: Vec2) {
        let safe_y = death_pos.y.clamp(120.0, 580.0);
        self.pos = vec2(death_pos.x, safe_y);
        self.velocity = vec2(0.0, -80.0);
        self.rotation = 0.0;
        self.angular_velocity = 0.0;
        self.state = GunState::Flying;
        self.invulnerability_timer = 1.8;
        self.muzzle_flash_timer = 0.0;
        self.squash_timer = 0.0;
    }

    pub fn die(&mut self, juice: &mut JuiceManager, assets: &Assets) {
        if self.state == GunState::Dead || self.invulnerability_timer > 0.0 {
            return;
        }
        self.state = GunState::Dead;

        // Death impulse
        self.velocity = vec2(rand::gen_range(-120.0, 120.0), -280.0);
        self.angular_velocity = rand::gen_range(-12.0, 12.0);

        if let Some(snd) = &assets.snd_die {
            macroquad::audio::play_sound_once(snd);
        }
        juice.add_trauma(0.85);
        juice.flash(Color::new(1.0, 0.15, 0.15, 0.45), 0.12);
        juice.hit_stop(0.06);
    }

    pub fn update(&mut self, dt: f32, juice: &mut JuiceManager, assets: &Assets) {
        if self.invulnerability_timer > 0.0 {
            self.invulnerability_timer = (self.invulnerability_timer - dt).max(0.0);
        }
        if self.muzzle_flash_timer > 0.0 {
            self.muzzle_flash_timer -= dt;
        }
        if self.squash_timer > 0.0 {
            self.squash_timer -= dt;
        }

        match self.state {
            GunState::Ready => {
                self.ready_hover_time += dt * 4.0;
                self.pos.x = 160.0;
                self.pos.y = self.base_y + self.ready_hover_time.sin() * 10.0;
                self.rotation = (self.ready_hover_time * 0.7).sin() * 0.12;
            }
            GunState::Flying => {
                // Gravity
                self.velocity.y += Self::GRAVITY * dt;
                self.velocity.y = self.velocity.y.min(Self::MAX_FALL_SPEED);

                // Horizontal drag toward 0.0
                if self.velocity.x > 0.0 {
                    self.velocity.x = (self.velocity.x - Self::HORIZONTAL_DRAG * dt).max(0.0);
                } else if self.velocity.x < 0.0 {
                    self.velocity.x = (self.velocity.x + Self::HORIZONTAL_DRAG * dt).min(0.0);
                }

                // Angular drag
                if self.angular_velocity > 0.0 {
                    self.angular_velocity = (self.angular_velocity - Self::ANGULAR_DRAG * dt).max(0.0);
                } else if self.angular_velocity < 0.0 {
                    self.angular_velocity = (self.angular_velocity + Self::ANGULAR_DRAG * dt).min(0.0);
                }

                // Apply motion
                self.pos += self.velocity * dt;
                self.rotation += self.angular_velocity * dt;

                // Ceiling constraint
                if self.pos.y <= Self::CEILING_Y {
                    self.pos.y = Self::CEILING_Y;
                    self.velocity.y = self.velocity.y.max(0.0);
                }

                // Floor constraint
                if self.pos.y >= Self::FLOOR_Y {
                    self.die(juice, assets);
                }

                // Proximity bullet time near floor
                let dist_to_floor = Self::FLOOR_Y - self.pos.y;
                if dist_to_floor < 200.0 && self.velocity.y > 0.0 {
                    let scale = 0.45 + (dist_to_floor / 200.0) * 0.55;
                    juice.set_bullet_time(scale);
                } else {
                    juice.set_bullet_time(1.0);
                }
            }
            GunState::Dead => {
                // Death tumble
                self.velocity.y += Self::GRAVITY * 1.5 * dt;
                self.pos += self.velocity * dt;
                self.rotation += self.angular_velocity * dt;
                juice.set_bullet_time(1.0);
            }
        }
    }

    pub fn draw(&self, assets: &Assets) {
        let base_w = 84.0;
        let base_h = 58.0;

        // Squash & stretch scale
        let (scale_x, scale_y) = if self.squash_timer > 0.0 {
            let p = self.squash_timer / 0.18;
            (1.0 + p * 0.22, 1.0 - p * 0.18)
        } else {
            (1.0, 1.0)
        };

        let w = base_w * scale_x;
        let h = base_h * scale_y;

        // Invulnerability flicker tint
        let gun_tint = if self.invulnerability_timer > 0.0 {
            let is_flicker_solid = (self.invulnerability_timer * 28.0).sin() > -0.2;
            let alpha = if is_flicker_solid { 1.0 } else { 0.35 };
            Color::new(1.0, 1.0, 1.0, alpha)
        } else {
            WHITE
        };

        // Draw gun sprite centered at position
        draw_texture_ex(
            &assets.gun,
            self.pos.x - w * 0.5,
            self.pos.y - h * 0.5,
            gun_tint,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                rotation: self.rotation,
                pivot: Some(self.pos),
                ..Default::default()
            },
        );

        // Draw golden invulnerability shield aura
        if self.invulnerability_timer > 0.0 {
            let shield_pulse = 0.5 + (self.invulnerability_timer * 12.0).sin().abs() * 0.45;
            draw_circle_lines(
                self.pos.x,
                self.pos.y,
                28.0,
                2.5,
                Color::new(1.0, 0.85, 0.2, shield_pulse),
            );
        }

        // Draw muzzle flash
        if self.muzzle_flash_timer > 0.0 {
            let muzzle_offset = vec2(38.0, 2.0);
            let rotated_muzzle = vec2(
                muzzle_offset.x * self.rotation.cos() - muzzle_offset.y * self.rotation.sin(),
                muzzle_offset.x * self.rotation.sin() + muzzle_offset.y * self.rotation.cos(),
            );
            let muzzle_pos = self.pos + rotated_muzzle;
            let flash_size = 46.0;
            draw_texture_ex(
                &assets.muzzle_flash,
                muzzle_pos.x - flash_size * 0.5,
                muzzle_pos.y - flash_size * 0.5,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(flash_size, flash_size)),
                    rotation: self.rotation + rand::gen_range(-0.3, 0.3),
                    ..Default::default()
                },
            );
        }
    }

    pub fn get_bounding_radius(&self) -> f32 {
        22.0
    }
}
