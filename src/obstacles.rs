use macroquad::prelude::*;
use crate::assets::Assets;
use crate::particles::ParticleSystem;

pub struct TargetCrate {
    pub y: f32,
    pub size: f32,
    pub alive: bool,
    pub pulse_timer: f32,
}

pub struct PipePair {
    pub x: f32,
    pub gap_y: f32,
    pub gap_size: f32,
    pub passed: bool,
    pub target: Option<TargetCrate>,
}

pub struct ObstacleManager {
    pub pipes: Vec<PipePair>,
    pub last_gap_y: f32,
    pub pipe_width: f32,
    pub min_spacing: f32,
}

impl ObstacleManager {
    pub const MIN_GAP_Y: f32 = 230.0;
    pub const MAX_GAP_Y: f32 = 510.0;
    pub const MAX_GAP_STEP: f32 = 130.0;
    pub const INITIAL_GAP_SIZE: f32 = 240.0;
    pub const MIN_GAP_SIZE: f32 = 175.0;

    pub fn new() -> Self {
        Self {
            pipes: Vec::new(),
            last_gap_y: 370.0,
            pipe_width: 72.0,
            min_spacing: 320.0,
        }
    }

    pub fn reset(&mut self) {
        self.pipes.clear();
        self.last_gap_y = 370.0;
    }

    pub fn clear_near(&mut self, player_x: f32) {
        for pipe in &mut self.pipes {
            if (pipe.x - player_x).abs() < 140.0 {
                pipe.passed = true;
                pipe.gap_size = pipe.gap_size.max(340.0);
                if let Some(target) = &mut pipe.target {
                    target.alive = false;
                }
            }
        }
    }

    pub fn spawn_pipe(&mut self, spawn_x: f32, score: u32) {
        // Difficulty scaling for gap size (lerp from 240 down to 175)
        let difficulty = (score as f32 / 30.0).clamp(0.0, 1.0);
        let gap_size = Self::INITIAL_GAP_SIZE - difficulty * (Self::INITIAL_GAP_SIZE - Self::MIN_GAP_SIZE);

        // Clamped procedural step for gap center
        let min_y = Self::MIN_GAP_Y.max(self.last_gap_y - Self::MAX_GAP_STEP);
        let max_y = Self::MAX_GAP_Y.min(self.last_gap_y + Self::MAX_GAP_STEP);
        let gap_y = rand::gen_range(min_y, max_y);
        self.last_gap_y = gap_y;

        // 35% chance to spawn a bonus target crate inside gap
        let target = if rand::gen_range(0.0, 1.0) < 0.35 {
            Some(TargetCrate {
                y: gap_y,
                size: 42.0,
                alive: true,
                pulse_timer: rand::gen_range(0.0, std::f32::consts::TAU),
            })
        } else {
            None
        };

        self.pipes.push(PipePair {
            x: spawn_x,
            gap_y,
            gap_size,
            passed: false,
            target,
        });
    }

    pub fn update(
        &mut self,
        dt: f32,
        camera_x: f32,
        gun_x: f32,
        score: u32,
        particles: &mut ParticleSystem,
        assets: &Assets,
    ) -> (bool, u32) {
        let mut score_passed = false;
        let mut bonus_score = 0;

        // Dynamic spawning ahead of camera
        let target_spawn_x = camera_x + 320.0;
        let rightmost_x = self.pipes.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);

        if rightmost_x == f32::NEG_INFINITY {
            self.spawn_pipe(target_spawn_x, score);
        } else if (target_spawn_x - rightmost_x) >= self.min_spacing {
            self.spawn_pipe(target_spawn_x, score);
        }

        // Animate target crate & check bullet collisions
        for pipe in &mut self.pipes {
            if let Some(target) = &mut pipe.target {
                if target.alive {
                    target.pulse_timer += dt * 5.0;

                    let target_rect = Rect::new(
                        pipe.x + 36.0 - target.size * 0.5,
                        target.y - target.size * 0.5,
                        target.size,
                        target.size,
                    );

                    // Check bullet collisions
                    for bullet in &mut particles.bullets {
                        if bullet.alive && target_rect.contains(bullet.pos) {
                            bullet.alive = false;
                            target.alive = false;
                            bonus_score += 2;

                            // Particles & Juice
                            let center = vec2(pipe.x + 36.0, target.y);
                            particles.spawn_crate_explosion(center);
                            particles.add_floating_text("+2 BONUS!", center, GOLD, 28.0);

                            if let Some(snd) = &assets.snd_hit {
                                macroquad::audio::play_sound_once(snd);
                            }
                            break;
                        }
                    }
                }
            }
        }

        // Check gun passing pipes (using world gun position)
        for pipe in &mut self.pipes {
            if !pipe.passed && gun_x >= (pipe.x + self.pipe_width * 0.5) {
                pipe.passed = true;
                score_passed = true;
                if let Some(snd) = &assets.snd_score {
                    macroquad::audio::play_sound_once(snd);
                }
            }
        }

        // Despawn pipes once off-screen behind camera
        self.pipes.retain(|p| p.x + self.pipe_width >= (camera_x - 320.0));

        (score_passed, bonus_score)
    }

    pub fn check_collision(&self, gun_pos: Vec2, gun_radius: f32) -> bool {
        for pipe in &self.pipes {
            let pipe_left = pipe.x;
            let pipe_right = pipe.x + self.pipe_width;

            // Horizontal bounds check
            if (gun_pos.x + gun_radius) >= pipe_left && (gun_pos.x - gun_radius) <= pipe_right {
                let top_pipe_bottom = pipe.gap_y - pipe.gap_size * 0.5;
                let bottom_pipe_top = pipe.gap_y + pipe.gap_size * 0.5;

                // Collide with top pipe
                if (gun_pos.y - gun_radius) <= top_pipe_bottom {
                    return true;
                }
                // Collide with bottom pipe
                if (gun_pos.y + gun_radius) >= bottom_pipe_top {
                    return true;
                }
            }
        }
        false
    }

    pub fn draw(&self, assets: &Assets) {
        for pipe in &self.pipes {
            let top_pipe_bottom = pipe.gap_y - pipe.gap_size * 0.5;
            let bottom_pipe_top = pipe.gap_y + pipe.gap_size * 0.5;

            // Draw top pipe (flipped vertically)
            draw_texture_ex(
                &assets.pipe,
                pipe.x,
                top_pipe_bottom - 900.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(self.pipe_width, 900.0)),
                    flip_y: true,
                    ..Default::default()
                },
            );

            // Draw bottom pipe
            draw_texture_ex(
                &assets.pipe,
                pipe.x,
                bottom_pipe_top,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(self.pipe_width, 900.0)),
                    flip_y: false,
                    ..Default::default()
                },
            );

            // Draw target crate if alive
            if let Some(target) = &pipe.target {
                if target.alive {
                    let scale = 1.0 + target.pulse_timer.sin() * 0.06;
                    let size = target.size * scale;
                    draw_texture_ex(
                        &assets.target,
                        pipe.x + 36.0 - size * 0.5,
                        target.y - size * 0.5,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(size, size)),
                            ..Default::default()
                        },
                    );
                }
            }
        }
    }
}
