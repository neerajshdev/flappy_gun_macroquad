# Flappy Gun (Rust + Macroquad)

An ultra-lightweight, high-performance arcade physics runner ported from Godot to **Rust** using **Macroquad**, structured like a **Flutter** project with a root Rust application and an `android/` platform runner.

<p>
  <a href="https://play.google.com/store/apps/details?id=com.chikuapps.game.flappygun">
    <img src=".github/assets/google-play-badge.svg" alt="Get it on Google Play" width="216" height="64" />
  </a>
</p>


---

## Performance Highlights

| Metric | Godot 4.7 (Before) | Rust + Macroquad (Now) | Improvement |
| :--- | :--- | :--- | :--- |
| **Uncompressed DEX Size** | $63.4\text{ MB}$ | **$11.6\text{ KB}$** | **5,400× smaller** |
| **Release AAB Size** | $105\text{ MB}$ | **$5.3\text{ MB}$** (4 ABIs) | **20× smaller** |
| **Per-Device Download Size** | $\approx 42\text{ MB}$ | **$\approx 1.8\text{ MB}$** | **23× smaller** |
| **Startup Time** | $1.5\text{s} - 2.8\text{s}$ | **$< 0.1\text{s}$** | Instantaneous |
| **Monetization Bloat** | 30 ad networks | **0 (Zero)** | 100% gameplay focused |

---

## Project Structure (Flutter-Style)

```
flappy_gun_macroquad/
├── Cargo.toml                    # Core Rust project manifest (at root)
├── Cargo.lock
├── src/                          # Core Rust game source code (at root)
│   ├── main.rs                   # Desktop executable entrypoint
│   ├── lib.rs                    # Cross-platform library & Android quad_main
│   ├── game.rs                   # Main game coordinator & camera tracking
│   ├── gun.rs                    # Newtonian recoil & tumbling physics
│   ├── obstacles.rs              # World-space obstacles & target crates
│   ├── particles.rs              # Bullets, shell casings, smoke, sparks
│   ├── juice.rs                  # Camera trauma shake, flash, bullet time
│   ├── assets.rs                 # Embedded asset loader
│   └── ui.rs                     # Viewport letterboxing & UI camera
├── assets/                       # Shared game assets (sprites, audio)
│   ├── audio/                    # Sound effects (.ogg)
│   └── sprites/                  # 2D pixel art / sprites (.png)
├── android/                      # Android platform host & Gradle wrapper
│   ├── build.gradle.kts          # Top-level Gradle configuration
│   ├── settings.gradle.kts       # Gradle module definitions
│   ├── gradle.properties         # JVM & build flags
│   ├── gradlew / gradlew.bat     # Gradle wrapper binaries
│   ├── gradle/                   # Gradle wrapper configuration & version catalog
│   └── app/                      # Android application module
│       ├── build.gradle.kts      # Android app & cargo-plugin build config
│       └── src/main/
│           ├── keepRules/custom-rules.keep  # R8 keep rules (.keep source set)
│           ├── AndroidManifest.xml
│           ├── java/             # NativeActivity / SurfaceView host
│           └── res/              # App launcher icons & themes
├── .gitignore
└── README.md
```

---

## Building and Running

### 1. Desktop Development (Direct from Root)

You can run the game directly on your desktop with zero IDE configuration:

```bash
cargo run
```

`rust-analyzer` works out-of-the-box in VS Code and other editors because `Cargo.toml` is at the root directory.

### 2. Android Debug APK

To compile the Rust engine for Android and generate a debug APK:

```bash
cd android
./gradlew assembleDebug
```
Output: `android/app/build/outputs/apk/debug/app-debug.apk`

### 3. Android Release App Bundle (Google Play AAB)

To generate an optimized production bundle with full R8 shrinking and Cargo LTO:

```bash
cd android
./gradlew bundleRelease
```
Output: `android/app/build/outputs/bundle/release/app-release.aab`
