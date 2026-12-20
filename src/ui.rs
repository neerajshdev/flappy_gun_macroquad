use macroquad::prelude::*;
use crate::ads::AdStatus;
use crate::leaderboard::{LeaderboardManager, LeaderboardStatus};

pub struct Viewport {
    pub scale: f32,
    pub width: f32,
    pub height: f32,
    pub virtual_width: f32,
    pub virtual_height: f32,
}

impl Viewport {
    pub const BASE_WIDTH: f32 = 480.0;
    pub const BASE_HEIGHT: f32 = 800.0;
    // Backwards-compatible aliases
    pub const VIRTUAL_WIDTH: f32 = 480.0;
    pub const VIRTUAL_HEIGHT: f32 = 800.0;

    pub fn compute() -> Self {
        let sw = screen_width().max(1.0);
        let sh = screen_height().max(1.0);

        let screen_aspect = sw / sh;
        let base_aspect = Self::BASE_WIDTH / Self::BASE_HEIGHT;

        let (scale, virtual_width, virtual_height) = if screen_aspect <= base_aspect {
            // Screen is taller than design ratio (mobile phones: 16:9, 18:9, 19.5:9, 20:9)
            // Fix virtual_width to 480.0 and dynamically expand virtual_height
            let scale = sw / Self::BASE_WIDTH;
            let virtual_width = Self::BASE_WIDTH;
            let virtual_height = sh / scale;
            (scale, virtual_width, virtual_height)
        } else {
            // Screen is wider than design ratio (tablets, desktop landscape)
            // Fix virtual_height to 800.0 and dynamically expand virtual_width
            let scale = sh / Self::BASE_HEIGHT;
            let virtual_width = sw / scale;
            let virtual_height = Self::BASE_HEIGHT;
            (scale, virtual_width, virtual_height)
        };

        Self {
            scale,
            width: sw,
            height: sh,
            virtual_width,
            virtual_height,
        }
    }

    pub fn to_virtual(&self, screen_pos: Vec2) -> Vec2 {
        vec2(
            screen_pos.x / self.scale,
            screen_pos.y / self.scale,
        )
    }

    pub fn set_world_camera(&self, target: Vec2) {
        let camera = Camera2D {
            target,
            zoom: vec2(2.0 / self.virtual_width, 2.0 / self.virtual_height),
            viewport: Some((0, 0, self.width as i32, self.height as i32)),
            ..Default::default()
        };
        macroquad::camera::set_camera(&camera);
    }

    pub fn set_ui_camera(&self) {
        let camera = Camera2D {
            target: vec2(self.virtual_width * 0.5, self.virtual_height * 0.5),
            zoom: vec2(2.0 / self.virtual_width, 2.0 / self.virtual_height),
            viewport: Some((0, 0, self.width as i32, self.height as i32)),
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

pub struct GameOverButtons {
    pub revive: Option<Rect>,
    pub restart: Rect,
    pub leaderboard: Rect,
}

impl UI {
    pub fn new() -> Self {
        Self { prompt_timer: 0.0 }
    }

    pub fn update(&mut self, dt: f32) {
        self.prompt_timer += dt * 3.5;
    }

    // ── Static Button & Modal Rect Helpers ────────────────────────────────────

    pub fn ready_leaderboard_button_rect(virtual_width: f32, virtual_height: f32) -> Rect {
        let center_x = virtual_width * 0.5;
        let w = 200.0;
        let h = 44.0;
        let y = (virtual_height * 0.5 + 190.0).min(virtual_height - 90.0);
        Rect::new(center_x - w * 0.5, y, w, h)
    }

    pub fn ready_privacy_button_rect(virtual_width: f32, virtual_height: f32) -> Rect {
        let center_x = virtual_width * 0.5;
        let w = 200.0;
        let h = 34.0;
        let y = virtual_height - 46.0;
        Rect::new(center_x - w * 0.5, y, w, h)
    }

    pub fn game_over_button_rects(virtual_width: f32, virtual_height: f32, revives_remaining: u32) -> GameOverButtons {
        let center_x = virtual_width * 0.5;
        let center_y = virtual_height * 0.5;
        let panel_h = 230.0;
        let panel_y = center_y - 180.0;

        let btn_w = 210.0;
        let btn_h = 44.0;
        let btn_spacing = 10.0;

        if revives_remaining > 0 {
            let revive_y = panel_y + panel_h + 16.0;
            let restart_y = revive_y + btn_h + btn_spacing;
            let lb_y = restart_y + btn_h + btn_spacing;

            GameOverButtons {
                revive: Some(Rect::new(center_x - btn_w * 0.5, revive_y, btn_w, btn_h)),
                restart: Rect::new(center_x - btn_w * 0.5, restart_y, btn_w, btn_h),
                leaderboard: Rect::new(center_x - btn_w * 0.5, lb_y, btn_w, btn_h),
            }
        } else {
            let restart_y = panel_y + panel_h + 24.0;
            let lb_y = restart_y + btn_h + 14.0;

            GameOverButtons {
                revive: None,
                restart: Rect::new(center_x - btn_w * 0.5, restart_y, btn_w, btn_h),
                leaderboard: Rect::new(center_x - btn_w * 0.5, lb_y, btn_w, btn_h),
            }
        }
    }

    pub fn leaderboard_modal_rects(virtual_width: f32, virtual_height: f32) -> (Rect, Rect, Rect) {
        let card_w = (410.0_f32).min(virtual_width - 24.0);
        let card_h = 570.0;
        let card_x = (virtual_width - card_w) * 0.5;
        let card_y = (virtual_height - card_h) * 0.5;
        let card_rect = Rect::new(card_x, card_y, card_w, card_h);

        let btn_y = card_y + 490.0;
        let btn_w = 150.0;
        let btn_h = 48.0;

        let refresh_rect = Rect::new(card_x + 30.0, btn_y, btn_w, btn_h);
        let close_rect = Rect::new(card_x + card_w - 30.0 - btn_w, btn_y, btn_w, btn_h);

        (card_rect, refresh_rect, close_rect)
    }

    // ── Drawing Methods ───────────────────────────────────────────────────────

    pub fn draw_ready(&self, virtual_width: f32, virtual_height: f32) {
        // Title banner
        let title = "FLAPPY GUN";
        let font_size = 56.0;
        let text_dim = measure_text(title, None, font_size as u16, 1.0);
        let center_x = virtual_width * 0.5;
        let center_y = virtual_height * 0.5;
        let title_y = center_y - 220.0;

        // Title drop shadow
        draw_text(
            title,
            center_x - text_dim.width * 0.5 + 4.0,
            title_y + 4.0,
            font_size,
            Color::new(0.0, 0.0, 0.0, 0.6),
        );
        // Title main
        draw_text(
            title,
            center_x - text_dim.width * 0.5,
            title_y,
            font_size,
            GOLD,
        );

        // Subtitle prompt
        let prompt = "TAP TO SHOOT";
        let alpha = 0.5 + (self.prompt_timer.sin() * 0.5).abs() * 0.5;
        let prompt_dim = measure_text(prompt, None, 28, 1.0);
        let prompt_y = center_y + 90.0;

        draw_text(
            prompt,
            center_x - prompt_dim.width * 0.5 + 2.0,
            prompt_y + 2.0,
            28.0,
            Color::new(0.0, 0.0, 0.0, alpha * 0.7),
        );
        draw_text(
            prompt,
            center_x - prompt_dim.width * 0.5,
            prompt_y,
            28.0,
            Color::new(1.0, 1.0, 1.0, alpha),
        );

        // Physics instruction hint
        let hint = "Recoil propels you!";
        let hint_dim = measure_text(hint, None, 20, 1.0);
        let hint_y = center_y + 130.0;
        draw_text(
            hint,
            center_x - hint_dim.width * 0.5,
            hint_y,
            20.0,
            Color::new(0.8, 0.9, 1.0, 0.75),
        );

        // Leaderboard Entry Button on Ready Screen
        let lb_btn = Self::ready_leaderboard_button_rect(virtual_width, virtual_height);
        draw_rectangle(lb_btn.x + 3.0, lb_btn.y + 3.0, lb_btn.w, lb_btn.h, Color::new(0.0, 0.0, 0.0, 0.5));
        draw_rectangle(lb_btn.x, lb_btn.y, lb_btn.w, lb_btn.h, Color::new(0.12, 0.16, 0.24, 0.95));
        draw_rectangle_lines(lb_btn.x, lb_btn_y_or(lb_btn.y), lb_btn.w, lb_btn.h, 2.0, GOLD);

        let lb_text = "LEADERBOARD";
        let lb_dim = measure_text(lb_text, None, 20, 1.0);
        draw_text(
            lb_text,
            center_x - lb_dim.width * 0.5,
            lb_btn.y + 29.0,
            20.0,
            GOLD,
        );

        // Privacy Policy link (GDPR/CCPA in-app disclosure, spec §6.1)
        let privacy_btn = Self::ready_privacy_button_rect(virtual_width, virtual_height);
        let privacy_text = "PRIVACY POLICY";
        let privacy_dim = measure_text(privacy_text, None, 14, 1.0);
        let privacy_color = Color::new(0.62, 0.74, 0.95, 0.85);
        draw_text(
            privacy_text,
            center_x - privacy_dim.width * 0.5,
            privacy_btn.y + 22.0,
            14.0,
            privacy_color,
        );
        // Underline to signal the text is a tappable link
        draw_line(
            center_x - privacy_dim.width * 0.5,
            privacy_btn.y + 27.0,
            center_x + privacy_dim.width * 0.5,
            privacy_btn.y + 27.0,
            1.5,
            Color::new(0.62, 0.74, 0.95, 0.55),
        );
    }

    pub fn draw_hud(&self, score: u32, virtual_width: f32) {
        let text = format!("{}", score);
        let font_size = 64.0;
        let text_dim = measure_text(&text, None, font_size as u16, 1.0);
        let center_x = virtual_width * 0.5;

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

    pub fn draw_game_over(
        &self,
        score: u32,
        high_score: u32,
        revives_remaining: u32,
        ad_status: AdStatus,
        virtual_width: f32,
        virtual_height: f32,
    ) {
        let center_x = virtual_width * 0.5;
        let center_y = virtual_height * 0.5;

        // Dark overlay panel
        let panel_w = 340.0;
        let panel_h = 230.0;
        let panel_x = center_x - panel_w * 0.5;
        let panel_y = center_y - 180.0;

        // Panel shadow & background
        draw_rectangle(panel_x + 6.0, panel_y + 6.0, panel_w, panel_h, Color::new(0.0, 0.0, 0.0, 0.4));
        draw_rectangle(panel_x, panel_y, panel_w, panel_h, Color::new(0.12, 0.14, 0.18, 0.94));
        draw_rectangle_lines(panel_x, panel_y, panel_w, panel_h, 3.0, Color::new(0.9, 0.75, 0.25, 0.8));

        // Game Over Banner
        let go_text = "GAME OVER";
        let go_dim = measure_text(go_text, None, 44, 1.0);
        draw_text(go_text, center_x - go_dim.width * 0.5 + 2.0, panel_y + 50.0 + 2.0, 44.0, BLACK);
        draw_text(go_text, center_x - go_dim.width * 0.5, panel_y + 50.0, 44.0, Color::new(1.0, 0.3, 0.3, 1.0));

        // Score display
        let score_text = format!("SCORE: {}", score);
        let score_dim = measure_text(&score_text, None, 28, 1.0);
        draw_text(&score_text, center_x - score_dim.width * 0.5, panel_y + 104.0, 28.0, WHITE);

        // Best score display
        let best_text = format!("BEST: {}", high_score);
        let best_dim = measure_text(&best_text, None, 28, 1.0);
        draw_text(&best_text, center_x - best_dim.width * 0.5, panel_y + 144.0, 28.0, GOLD);

        // Revives remaining info
        if revives_remaining > 0 {
            let rev_info = format!("{} of 2 revives remaining", revives_remaining);
            let rev_dim = measure_text(&rev_info, None, 18, 1.0);
            draw_text(
                &rev_info,
                center_x - rev_dim.width * 0.5,
                panel_y + 190.0,
                18.0,
                Color::new(0.5, 0.9, 0.65, 0.9),
            );
        } else {
            let rev_info = "No revives left";
            let rev_dim = measure_text(rev_info, None, 18, 1.0);
            draw_text(
                rev_info,
                center_x - rev_dim.width * 0.5,
                panel_y + 190.0,
                18.0,
                Color::new(0.85, 0.5, 0.5, 0.75),
            );
        }

        // Action Buttons
        let buttons = Self::game_over_button_rects(virtual_width, virtual_height, revives_remaining);

        // 1. Revive button (if remaining > 0) — reflects the current ad state
        if let Some(revive_btn) = buttons.revive {
            let (rev_label, rev_bg, rev_text_color, rev_font): (String, Color, Color, u16) = match ad_status {
                AdStatus::Idle => (
                    format!("▶ REVIVE ({} LEFT)", revives_remaining),
                    Color::new(0.18, 0.65, 0.32, 1.0),
                    WHITE,
                    20,
                ),
                AdStatus::Loading => (
                    "LOADING AD…".to_string(),
                    Color::new(0.42, 0.47, 0.55, 1.0),
                    WHITE,
                    20,
                ),
                AdStatus::Showing => (
                    "AD PLAYING…".to_string(),
                    Color::new(0.30, 0.34, 0.40, 1.0),
                    WHITE,
                    20,
                ),
                AdStatus::Unavailable => (
                    "AD UNAVAILABLE — RETRY".to_string(),
                    Color::new(1.0, 0.76, 0.03, 1.0),
                    Color::new(0.1, 0.1, 0.1, 1.0),
                    16,
                ),
            };

            draw_rectangle(revive_btn.x + 3.0, revive_btn.y + 3.0, revive_btn.w, revive_btn.h, Color::new(0.0, 0.0, 0.0, 0.5));
            draw_rectangle(revive_btn.x, revive_btn.y, revive_btn.w, revive_btn.h, rev_bg);
            draw_rectangle_lines(revive_btn.x, revive_btn.y, revive_btn.w, revive_btn.h, 2.0, GOLD);

            let rev_dim = measure_text(&rev_label, None, rev_font, 1.0);
            draw_text(
                &rev_label,
                center_x - rev_dim.width * 0.5,
                revive_btn.y + 29.0,
                rev_font as f32,
                rev_text_color,
            );
        }

        // 2. Restart button
        draw_rectangle(buttons.restart.x + 3.0, buttons.restart.y + 3.0, buttons.restart.w, buttons.restart.h, Color::new(0.0, 0.0, 0.0, 0.5));
        let restart_bg = if revives_remaining > 0 {
            Color::new(0.2, 0.25, 0.35, 1.0)
        } else {
            Color::new(0.2, 0.65, 0.35, 1.0)
        };
        draw_rectangle(buttons.restart.x, buttons.restart.y, buttons.restart.w, buttons.restart.h, restart_bg);
        draw_rectangle_lines(buttons.restart.x, buttons.restart.y, buttons.restart.w, buttons.restart.h, 2.0, WHITE);

        let retry_text = "RESTART";
        let retry_dim = measure_text(retry_text, None, 22, 1.0);
        draw_text(
            retry_text,
            center_x - retry_dim.width * 0.5,
            buttons.restart.y + 29.0,
            22.0,
            WHITE,
        );

        // 3. Leaderboard button
        draw_rectangle(buttons.leaderboard.x + 3.0, buttons.leaderboard.y + 3.0, buttons.leaderboard.w, buttons.leaderboard.h, Color::new(0.0, 0.0, 0.0, 0.5));
        draw_rectangle(buttons.leaderboard.x, buttons.leaderboard.y, buttons.leaderboard.w, buttons.leaderboard.h, Color::new(0.12, 0.16, 0.24, 0.95));
        draw_rectangle_lines(buttons.leaderboard.x, buttons.leaderboard.y, buttons.leaderboard.w, buttons.leaderboard.h, 2.0, GOLD);

        let lb_text = "LEADERBOARD";
        let lb_dim = measure_text(lb_text, None, 20, 1.0);
        draw_text(
            lb_text,
            center_x - lb_dim.width * 0.5,
            buttons.leaderboard.y + 28.0,
            20.0,
            GOLD,
        );
    }

    pub fn draw_leaderboard_modal(
        &self,
        lb: &LeaderboardManager,
        local_high_score: u32,
        virtual_width: f32,
        virtual_height: f32,
    ) {
        // Fullscreen dark dimmer
        draw_rectangle(
            0.0,
            0.0,
            virtual_width,
            virtual_height,
            Color::new(0.03, 0.04, 0.06, 0.88),
        );

        let (card, refresh_btn, close_btn) = Self::leaderboard_modal_rects(virtual_width, virtual_height);

        // Modal Card background & border
        draw_rectangle(card.x + 6.0, card.y + 6.0, card.w, card.h, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_rectangle(card.x, card.y, card.w, card.h, Color::new(0.06, 0.08, 0.12, 0.98));
        draw_rectangle_lines(card.x, card.y, card.w, card.h, 3.0, Color::new(0.95, 0.78, 0.25, 0.9));

        // Header Title
        let title = "LEADERBOARD";
        let title_dim = measure_text(title, None, 34, 1.0);
        draw_text(
            title,
            card.x + (card.w - title_dim.width) * 0.5 + 2.0,
            card.y + 46.0 + 2.0,
            34.0,
            BLACK,
        );
        draw_text(
            title,
            card.x + (card.w - title_dim.width) * 0.5,
            card.y + 46.0,
            34.0,
            GOLD,
        );

        // Header Divider
        draw_line(
            card.x + 20.0,
            card.y + 64.0,
            card.x + card.w - 20.0,
            card.y + 64.0,
            2.0,
            Color::new(0.95, 0.78, 0.25, 0.4),
        );

        // Column Headers
        let header_y = card.y + 92.0;
        draw_text("RANK", card.x + 24.0, header_y, 16.0, Color::new(0.65, 0.75, 0.9, 0.7));
        draw_text("PLAYER", card.x + 95.0, header_y, 16.0, Color::new(0.65, 0.75, 0.9, 0.7));
        let score_hdr = "SCORE";
        let score_hdr_dim = measure_text(score_hdr, None, 16, 1.0);
        draw_text(
            score_hdr,
            card.x + card.w - 24.0 - score_hdr_dim.width,
            header_y,
            16.0,
            Color::new(0.65, 0.75, 0.9, 0.7),
        );

        draw_line(
            card.x + 20.0,
            header_y + 10.0,
            card.x + card.w - 20.0,
            header_y + 10.0,
            1.0,
            Color::new(0.3, 0.35, 0.45, 0.5),
        );

        // Rows (Top 5)
        let row_start_y = header_y + 20.0;
        let row_h = 44.0;

        for i in 0..5 {
            let cur_y = row_start_y + i as f32 * row_h;
            let entry_opt = lb.top5.get(i);
            let is_me = entry_opt.map(|e| e.is_me).unwrap_or(false);

            // Row background highlight
            if is_me {
                draw_rectangle(
                    card.x + 12.0,
                    cur_y + 2.0,
                    card.w - 24.0,
                    row_h - 4.0,
                    Color::new(0.35, 0.26, 0.06, 0.65),
                );
                draw_rectangle_lines(
                    card.x + 12.0,
                    cur_y + 2.0,
                    card.w - 24.0,
                    row_h - 4.0,
                    1.5,
                    Color::new(0.95, 0.8, 0.2, 0.85),
                );
            } else if i % 2 == 1 {
                draw_rectangle(
                    card.x + 12.0,
                    cur_y + 2.0,
                    card.w - 24.0,
                    row_h - 4.0,
                    Color::new(0.1, 0.12, 0.18, 0.4),
                );
            }

            // Rank Badge: gold/silver/bronze for top 3, numbers for 4 & 5
            let rank_cx = card.x + 42.0;
            let rank_cy = cur_y + row_h * 0.5;
            let (badge_color, rank_str, text_color) = match i {
                0 => (Some(Color::new(0.98, 0.82, 0.20, 1.0)), "1", BLACK),
                1 => (Some(Color::new(0.82, 0.86, 0.92, 1.0)), "2", BLACK),
                2 => (Some(Color::new(0.85, 0.55, 0.28, 1.0)), "3", BLACK),
                3 => (None, "4.", Color::new(0.7, 0.75, 0.85, 1.0)),
                _ => (None, "5.", Color::new(0.7, 0.75, 0.85, 1.0)),
            };

            if let Some(color) = badge_color {
                draw_circle(rank_cx, rank_cy, 12.0, color);
                let r_dim = measure_text(rank_str, None, 16, 1.0);
                draw_text(rank_str, rank_cx - r_dim.width * 0.5, rank_cy + 5.0, 16.0, text_color);
            } else {
                let r_dim = measure_text(rank_str, None, 18, 1.0);
                draw_text(rank_str, rank_cx - r_dim.width * 0.5, rank_cy + 6.0, 18.0, text_color);
            }

            // Player Name & Score
            if let Some(entry) = entry_opt {
                let name_color = if is_me {
                    Color::new(1.0, 0.88, 0.2, 1.0)
                } else {
                    Color::new(0.92, 0.94, 0.98, 1.0)
                };

                let display_name = if is_me {
                    if entry.name.len() > 10 {
                        format!("{}.. (YOU)", &entry.name[..8])
                    } else {
                        format!("{} (YOU)", entry.name)
                    }
                } else if entry.name.len() > 14 {
                    format!("{}...", &entry.name[..11])
                } else {
                    entry.name.clone()
                };

                draw_text(&display_name, card.x + 95.0, rank_cy + 6.0, 19.0, name_color);

                let score_str = format!("{}", entry.score);
                let score_dim = measure_text(&score_str, None, 22, 1.0);
                draw_text(
                    &score_str,
                    card.x + card.w - 24.0 - score_dim.width,
                    rank_cy + 7.0,
                    22.0,
                    GOLD,
                );
            } else {
                draw_text("—", card.x + 95.0, rank_cy + 6.0, 19.0, Color::new(0.4, 0.45, 0.55, 0.6));
                let dash_dim = measure_text("—", None, 22, 1.0);
                draw_text(
                    "—",
                    card.x + card.w - 24.0 - dash_dim.width,
                    rank_cy + 7.0,
                    22.0,
                    Color::new(0.4, 0.45, 0.55, 0.6),
                );
            }
        }

        // Status indicator
        let status_y = row_start_y + 5.0 * row_h + 20.0;
        match &lb.status {
            LeaderboardStatus::Loading => {
                let msg = "Fetching scores...";
                let msg_dim = measure_text(msg, None, 16, 1.0);
                draw_text(
                    msg,
                    card.x + (card.w - msg_dim.width) * 0.5,
                    status_y,
                    16.0,
                    Color::new(0.7, 0.85, 1.0, 0.9),
                );
            }
            LeaderboardStatus::Error(err) => {
                let msg = if !lb.top5.is_empty() {
                    "Showing cached scores (offline)".to_string()
                } else {
                    format!("Server unreachable ({})", err)
                };
                let msg_dim = measure_text(&msg, None, 15, 1.0);
                draw_text(
                    &msg,
                    card.x + (card.w - msg_dim.width) * 0.5,
                    status_y,
                    15.0,
                    Color::new(1.0, 0.6, 0.4, 0.9),
                );
            }
            LeaderboardStatus::Success | LeaderboardStatus::Idle => {}
        }

        // Your Best & Rank banner
        let best_y = card.y + 400.0;
        draw_line(
            card.x + 20.0,
            best_y - 20.0,
            card.x + card.w - 20.0,
            best_y - 20.0,
            1.5,
            Color::new(0.35, 0.4, 0.5, 0.5),
        );

        let effective_best = local_high_score.max(lb.auth.cached_best_score);
        let my_info = if lb.auth.cached_rank > 0 {
            format!("YOUR BEST: {}   |   RANK: #{}", effective_best, lb.auth.cached_rank)
        } else {
            format!("YOUR BEST: {}", effective_best)
        };
        let my_dim = measure_text(&my_info, None, 20, 1.0);
        draw_text(
            &my_info,
            card.x + (card.w - my_dim.width) * 0.5,
            best_y + 5.0,
            20.0,
            Color::new(0.65, 0.85, 1.0, 1.0),
        );

        draw_line(
            card.x + 20.0,
            best_y + 25.0,
            card.x + card.w - 20.0,
            best_y + 25.0,
            1.5,
            Color::new(0.35, 0.4, 0.5, 0.5),
        );

        // Buttons: Refresh & Back
        // 1. Refresh Button
        draw_rectangle(refresh_btn.x + 3.0, refresh_btn.y + 3.0, refresh_btn.w, refresh_btn.h, Color::new(0.0, 0.0, 0.0, 0.4));
        draw_rectangle(refresh_btn.x, refresh_btn.y, refresh_btn.w, refresh_btn.h, Color::new(0.18, 0.24, 0.36, 1.0));
        draw_rectangle_lines(refresh_btn.x, refresh_btn.y, refresh_btn.w, refresh_btn.h, 2.0, Color::new(0.5, 0.65, 0.85, 0.8));

        let ref_txt = "REFRESH";
        let ref_dim = measure_text(ref_txt, None, 20, 1.0);
        draw_text(
            ref_txt,
            refresh_btn.x + (refresh_btn.w - ref_dim.width) * 0.5,
            refresh_btn.y + 30.0,
            20.0,
            WHITE,
        );

        // 2. Close / Back Button
        draw_rectangle(close_btn.x + 3.0, close_btn.y + 3.0, close_btn.w, close_btn.h, Color::new(0.0, 0.0, 0.0, 0.4));
        draw_rectangle(close_btn.x, close_btn.y, close_btn.w, close_btn.h, Color::new(0.85, 0.35, 0.15, 1.0));
        draw_rectangle_lines(close_btn.x, close_btn.y, close_btn.w, close_btn.h, 2.0, Color::new(1.0, 0.7, 0.4, 0.9));

        let cls_txt = "BACK";
        let cls_dim = measure_text(cls_txt, None, 20, 1.0);
        draw_text(
            cls_txt,
            close_btn.x + (close_btn.w - cls_dim.width) * 0.5,
            close_btn.y + 30.0,
            20.0,
            WHITE,
        );
    }
}

#[inline]
fn lb_btn_y_or(y: f32) -> f32 {
    y
}
