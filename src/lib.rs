pub mod ads;
pub mod assets;
pub mod game;
pub mod gun;
pub mod juice;
pub mod leaderboard;
pub mod obstacles;
pub mod particles;
pub mod platform;
pub mod ui;

use assets::Assets;
use game::Game;
use macroquad::prelude::*;
use ui::Viewport;

pub fn window_icon() -> Option<macroquad::miniquad::conf::Icon> {
    Some(macroquad::miniquad::conf::Icon {
        small: *include_bytes!("../assets/icons/icon_16.rgba"),
        medium: *include_bytes!("../assets/icons/icon_32.rgba"),
        big: *include_bytes!("../assets/icons/icon_64.rgba"),
    })
}

pub fn window_conf() -> Conf {
    Conf {
        window_title: "Flappy Gun".to_string(),
        window_width: 480,
        window_height: 800,
        window_resizable: true,
        high_dpi: true,
        icon: window_icon(),
        ..Default::default()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn quad_main() {
    main();
}

#[macroquad::main(window_conf)]
pub async fn main() {
    let assets = Assets::load().await;
    let mut game = Game::new();
    game.start_bgm(&assets);

    loop {
        let raw_dt = get_frame_time().min(0.05);
        let viewport = Viewport::compute();

        let mouse_pos = mouse_position();
        let virtual_pos = viewport.to_virtual(vec2(mouse_pos.0, mouse_pos.1));

        let tap_triggered = is_mouse_button_pressed(MouseButton::Left)
            || is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Up)
            || touches().iter().any(|t| t.phase == TouchPhase::Started);

        game.handle_input(virtual_pos, tap_triggered, &assets, &viewport);
        game.update(raw_dt, &assets);
        game.draw(&assets, &viewport);

        next_frame().await;
    }
}
