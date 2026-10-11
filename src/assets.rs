use macroquad::audio::{load_sound_from_bytes, Sound};
use macroquad::prelude::*;

pub struct Assets {
    pub gun: Texture2D,
    pub bullet: Texture2D,
    pub casing: Texture2D,
    pub pipe: Texture2D,
    pub ground: Texture2D,
    pub bg_sky: Texture2D,
    pub bg_city: Texture2D,
    pub muzzle_flash: Texture2D,
    pub smoke: Texture2D,
    pub target: Texture2D,
    pub coin: Texture2D,

    pub snd_shoot: Option<Sound>,
    pub snd_die: Option<Sound>,
    pub snd_hit: Option<Sound>,
    pub snd_score: Option<Sound>,
    pub snd_click: Option<Sound>,
    pub snd_bgm: Option<Sound>,
}

impl Assets {
    pub async fn load() -> Self {
        // Embedded textures for zero-latency load and bulletproof cross-platform reliability
        let gun = Texture2D::from_file_with_format(
            include_bytes!("../assets/sprites/gun.png"),
            None,
        );
        let bullet = Texture2D::from_file_with_format(
            include_bytes!("../assets/sprites/bullet.png"),
            None,
        );
        let casing = Texture2D::from_file_with_format(
            include_bytes!("../assets/sprites/casing.png"),
            None,
        );
        let pipe = Texture2D::from_file_with_format(
            include_bytes!("../assets/sprites/pipe.png"),
            None,
        );
        let ground = Texture2D::from_file_with_format(
            include_bytes!("../assets/sprites/ground.png"),
            None,
        );
        let bg_sky = Texture2D::from_file_with_format(
            include_bytes!("../assets/sprites/bg_sky.png"),
            None,
        );
        let bg_city = Texture2D::from_file_with_format(
            include_bytes!("../assets/sprites/bg_city.png"),
            None,
        );
        let muzzle_flash = Texture2D::from_file_with_format(
            include_bytes!("../assets/sprites/muzzle_flash.png"),
            None,
        );
        let smoke = Texture2D::from_file_with_format(
            include_bytes!("../assets/sprites/smoke.png"),
            None,
        );
        let target = Texture2D::from_file_with_format(
            include_bytes!("../assets/sprites/target.png"),
            None,
        );
        let coin = Texture2D::from_file_with_format(
            include_bytes!("../assets/sprites/coin.png"),
            None,
        );

        // Linear filtering for smooth scaling
        gun.set_filter(FilterMode::Linear);
        bullet.set_filter(FilterMode::Linear);
        casing.set_filter(FilterMode::Linear);
        pipe.set_filter(FilterMode::Linear);
        ground.set_filter(FilterMode::Linear);
        bg_sky.set_filter(FilterMode::Linear);
        bg_city.set_filter(FilterMode::Linear);
        muzzle_flash.set_filter(FilterMode::Linear);
        smoke.set_filter(FilterMode::Linear);
        target.set_filter(FilterMode::Linear);
        coin.set_filter(FilterMode::Linear);

        // Sound effects
        let snd_shoot = load_sound_from_bytes(include_bytes!(
            "../assets/audio/shoot.ogg"
        ))
        .await
        .ok();
        let snd_die = load_sound_from_bytes(include_bytes!(
            "../assets/audio/die.ogg"
        ))
        .await
        .ok();
        let snd_hit = load_sound_from_bytes(include_bytes!(
            "../assets/audio/hit.ogg"
        ))
        .await
        .ok();
        let snd_score = load_sound_from_bytes(include_bytes!(
            "../assets/audio/score.ogg"
        ))
        .await
        .ok();
        let snd_click = load_sound_from_bytes(include_bytes!(
            "../assets/audio/click.ogg"
        ))
        .await
        .ok();
        let snd_bgm = load_sound_from_bytes(include_bytes!(
            "../assets/audio/bg.ogg"
        ))
        .await
        .ok();

        Self {
            gun,
            bullet,
            casing,
            pipe,
            ground,
            bg_sky,
            bg_city,
            muzzle_flash,
            smoke,
            target,
            coin,
            snd_shoot,
            snd_die,
            snd_hit,
            snd_score,
            snd_click,
            snd_bgm,
        }
    }
}
