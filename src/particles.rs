use macroquad::prelude::*;
use crate::assets::Assets;

pub struct Bullet {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub angle: f32,
    pub lifetime: f32,
    pub alive: bool,
}

pub struct ShellCasing {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub angle: f32,
    pub angular_velocity: f32,
    pub lifetime: f32,
}

pub struct SmokePuff {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub scale: f32,
    pub alpha: f32,
    pub lifetime: f32,
    pub max_lifetime: f32,
}

pub struct Spark {
    pub pos: Vec2,
    pub velocity: Vec2,
    pub color: Color,
    pub size: f32,
    pub lifetime: f32,
    pub max_lifetime: f32,
}

pub struct FloatingText {
    pub text: String,
    pub pos: Vec2,
    pub color: Color,
    pub size: f32,
    pub timer: f32,
    pub duration: f32,
}

pub struct ParticleSystem {
    pub bullets: Vec<Bullet>,
    pub casings: Vec<ShellCasing>,
    pub smoke: Vec<SmokePuff>,
    pub sparks: Vec<Spark>,
    pub floating_texts: Vec<FloatingText>,
}

impl ParticleSystem {
    pub fn new() -> Self {
        Self {
            bullets: Vec::new(),
            casings: Vec::new(),
            smoke: Vec::new(),
            sparks: Vec::new(),
            floating_texts: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.bullets.clear();
        self.casings.clear();
        self.smoke.clear();
        self.sparks.clear();
        self.floating_texts.clear();
    }

    pub fn spawn_bullet(&mut self, origin: Vec2, angle: f32) {
        let speed = 1400.0;
        let dir = Vec2::new(angle.cos(), angle.sin());
        self.bullets.push(Bullet {
            pos: origin,
            velocity: dir * speed,
            angle,
            lifetime: 1.0,
            alive: true,
        });
    }

    pub fn spawn_casing(&mut self, origin: Vec2, gun_angle: f32) {
        // Eject up and slightly backward from gun barrel
        let eject_dir = Vec2::new(
            -gun_angle.cos() + rand::gen_range(-0.4, 0.4),
            -gun_angle.sin() - rand::gen_range(0.8, 1.4),
        ).normalize();
        let speed = rand::gen_range(180.0, 320.0);
        self.casings.push(ShellCasing {
            pos: origin,
            velocity: eject_dir * speed,
            angle: rand::gen_range(0.0, std::f32::consts::TAU),
            angular_velocity: rand::gen_range(-18.0, 18.0),
            lifetime: 2.2,
        });
    }

    pub fn spawn_smoke(&mut self, origin: Vec2, gun_angle: f32) {
        let forward = Vec2::new(gun_angle.cos(), gun_angle.sin());
        for _ in 0..3 {
            let offset_dir = forward + Vec2::new(rand::gen_range(-0.5, 0.5), rand::gen_range(-0.5, 0.5));
            let speed = rand::gen_range(30.0, 110.0);
            self.smoke.push(SmokePuff {
                pos: origin + offset_dir * rand::gen_range(5.0, 18.0),
                velocity: offset_dir * speed,
                scale: rand::gen_range(0.4, 0.7),
                alpha: 0.85,
                lifetime: 0.0,
                max_lifetime: rand::gen_range(0.35, 0.55),
            });
        }
    }

    pub fn spawn_crate_explosion(&mut self, center: Vec2) {
        for _ in 0..14 {
            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
            let speed = rand::gen_range(80.0, 260.0);
            let vel = Vec2::new(angle.cos(), angle.sin()) * speed;
            let colors = [
                Color::new(0.9, 0.65, 0.2, 1.0),
                Color::new(0.75, 0.45, 0.15, 1.0),
                Color::new(1.0, 0.85, 0.3, 1.0),
                Color::new(0.5, 0.3, 0.1, 1.0),
            ];
            let color = colors[rand::gen_range(0, colors.len())];
            self.sparks.push(Spark {
                pos: center,
                velocity: vel,
                color,
                size: rand::gen_range(3.0, 7.0),
                lifetime: 0.0,
                max_lifetime: rand::gen_range(0.4, 0.75),
            });
        }
    }

    pub fn add_floating_text(&mut self, text: &str, pos: Vec2, color: Color, size: f32) {
        self.floating_texts.push(FloatingText {
            text: text.to_string(),
            pos,
            color,
            size,
            timer: 0.0,
            duration: 0.8,
        });
    }

    pub fn update(&mut self, dt: f32, camera_x: f32) {
        // Update bullets
        for b in &mut self.bullets {
            b.pos += b.velocity * dt;
            b.lifetime -= dt;
            if b.lifetime <= 0.0
                || (b.pos.x - camera_x).abs() > 600.0
                || b.pos.y < -60.0
                || b.pos.y > 850.0
            {
                b.alive = false;
            }
        }
        self.bullets.retain(|b| b.alive);

        // Update casings
        let floor_y = 690.0;
        for c in &mut self.casings {
            c.velocity.y += 650.0 * dt; // Gravity
            c.pos += c.velocity * dt;
            c.angle += c.angular_velocity * dt;
            c.lifetime -= dt;

            // Bounce on floor
            if c.pos.y >= floor_y {
                c.pos.y = floor_y;
                c.velocity.y = -c.velocity.y * 0.45;
                c.velocity.x *= 0.65;
                c.angular_velocity *= 0.5;
            }
        }
        self.casings.retain(|c| c.lifetime > 0.0);

        // Update smoke
        for s in &mut self.smoke {
            s.pos += s.velocity * dt;
            s.velocity *= 0.94; // Deceleration
            s.lifetime += dt;
            let progress = s.lifetime / s.max_lifetime;
            s.alpha = (1.0 - progress).max(0.0) * 0.85;
            s.scale += dt * 0.5;
        }
        self.smoke.retain(|s| s.lifetime < s.max_lifetime);

        // Update sparks
        for sp in &mut self.sparks {
            sp.velocity.y += 500.0 * dt; // Gravity on debris
            sp.pos += sp.velocity * dt;
            sp.lifetime += dt;
        }
        self.sparks.retain(|sp| sp.lifetime < sp.max_lifetime);

        // Update floating texts
        for ft in &mut self.floating_texts {
            ft.pos.y -= 45.0 * dt; // Rise up
            ft.timer += dt;
        }
        self.floating_texts.retain(|ft| ft.timer < ft.duration);
    }

    pub fn draw(&self, assets: &Assets) {
        // Draw smoke
        for s in &self.smoke {
            let w = 48.0 * s.scale;
            let h = 48.0 * s.scale;
            draw_texture_ex(
                &assets.smoke,
                s.pos.x - w * 0.5,
                s.pos.y - h * 0.5,
                Color::new(1.0, 1.0, 1.0, s.alpha),
                DrawTextureParams {
                    dest_size: Some(vec2(w, h)),
                    ..Default::default()
                },
            );
        }

        // Draw casings
        for c in &self.casings {
            let alpha = (c.lifetime / 0.5).clamp(0.0, 1.0);
            draw_texture_ex(
                &assets.casing,
                c.pos.x - 7.0,
                c.pos.y - 4.0,
                Color::new(1.0, 1.0, 1.0, alpha),
                DrawTextureParams {
                    dest_size: Some(vec2(14.0, 8.0)),
                    rotation: c.angle,
                    ..Default::default()
                },
            );
        }

        // Draw bullets
        for b in &self.bullets {
            draw_texture_ex(
                &assets.bullet,
                b.pos.x - 14.0,
                b.pos.y - 6.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(28.0, 12.0)),
                    rotation: b.angle,
                    ..Default::default()
                },
            );
        }

        // Draw sparks / crate fragments
        for sp in &self.sparks {
            let progress = sp.lifetime / sp.max_lifetime;
            let alpha = 1.0 - progress;
            let color = Color::new(sp.color.r, sp.color.g, sp.color.b, alpha);
            draw_rectangle(sp.pos.x, sp.pos.y, sp.size, sp.size, color);
        }

        // Draw floating texts
        for ft in &self.floating_texts {
            let progress = ft.timer / ft.duration;
            let alpha = 1.0 - progress;
            let color = Color::new(ft.color.r, ft.color.g, ft.color.b, alpha);
            let text_dim = measure_text(&ft.text, None, ft.size as u16, 1.0);
            // Shadow
            draw_text(
                &ft.text,
                ft.pos.x - text_dim.width * 0.5 + 2.0,
                ft.pos.y + 2.0,
                ft.size,
                Color::new(0.0, 0.0, 0.0, alpha * 0.7),
            );
            // Foreground text
            draw_text(
                &ft.text,
                ft.pos.x - text_dim.width * 0.5,
                ft.pos.y,
                ft.size,
                color,
            );
        }
    }
}
