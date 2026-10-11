# Rust & Macroquad Coding & Documentation Standards

These standards ensure all code written by AI agents in this repository remains consistent, predictable, performant, and self-documenting.

---

## 1. File Header Specification
Every Rust source file should begin with a structured header comment explicitly detailing its role, responsibilities, and architectural dependencies:

```rust
//! ==============================================================================
//! Module: <module_name>.rs
//! Role: <Clear 1-2 sentence description of mechanical/gameplay responsibility>
//! Architecture: <Entity / System / UI / Network Worker>
//! Dependencies: <Internal crate modules, Macroquad, crates>
//! ==============================================================================
```

---

## 2. Standard Module Organization
Follow Rust idiomatic structuring convention:
1. Module header comment (`//!`)
2. Imports (`use ...`):
   - External crates (`macroquad::prelude::*`, `serde::*`)
   - Internal crate modules (`crate::assets::Assets`, `crate::juice::JuiceManager`)
3. Constants & Tunable Physics Parameters (`pub const ...`)
4. Data Structs & Enums with appropriate derives:
   - Prefer `#[derive(Clone, Debug, PartialEq)]` where suitable
   - Serialize/Deserialize for network/save payloads
5. Main Struct Definition (`pub struct ...`)
6. Main Implementation Block (`impl ...`):
   - Constructor (`pub fn new(...) -> Self`)
   - Public API methods (`pub fn update(...)`, `pub fn draw(...)`)
   - Private / helper methods
7. Auxiliary Traits & Helper Functions

---

## 3. Strict Static Typing & Memory Safety
1. **Zero Unsafe in Game Logic**: All gameplay, physics, math, and rendering must be 100% safe Rust. Unsafe is strictly reserved for necessary JNI/FFI boundaries (e.g., `#[unsafe(no_mangle)] pub extern "C" fn quad_main`).
2. **No Unhandled Panics in the Game Loop**:
   - Never call `.unwrap()` or `.expect()` on values that could be `None` or `Err` during normal runtime.
   - Use pattern matching (`if let Some(snd) = ...`), nullish fallbacks (`.unwrap_or(0)`), or propagate errors gracefully.
   - The game must never crash if an audio file fails to load or if a network connection drops.
3. **Explicit Typing on Signatures**: Every public function and method must declare explicit parameter and return types.

---

## 4. Non-Blocking Asynchronous Architecture
- The main thread runs the Macroquad frame loop at 60–120 FPS (`lib.rs`).
- **NEVER perform blocking I/O on the main thread**:
  - No synchronous HTTP requests.
  - No blocking filesystem operations or thread sleeps.
- **Worker Channels Pattern**:
  - Spawn worker threads with `std::thread::spawn`.
  - Use `std::sync::mpsc::channel` for bidirectional command and response queues (`WorkerCmd` and `WorkerResp`).
  - The main game loop polls non-blocking channel messages via `rx_resp.try_recv()` during `update()`.

---

## 5. Viewport & Virtual Resolution Discipline
- All game entities and UI coordinate calculations must be referenced to the canonical **$480 \times 800$ virtual canvas**.
- Input touch/mouse positions from Macroquad (`mouse_position()`) are in physical window pixels and must always be translated through `viewport.to_virtual()` before hit-testing buttons or UI panels.
- Do not make hardcoded assumptions about window resolution or device aspect ratio.

---

## 6. "Why", Not "What" Logic Comments
Do not write redundant line-by-line comments. Instead, explain non-obvious math, vector transforms, and engine quirks:

```rust
// Invert barrel direction vector so shooting downward propels the gun upward
let impulse_dir = -shot_direction.normalize_or_zero();

// Lerp camera toward player with lead offset to give dynamic anticipation
let target_x = self.gun.pos.x + Self::CAMERA_LEAD_X;
let t_x = (Self::CAMERA_LERP_SPEED_X * dt).min(1.0);
self.camera_pos.x += (target_x - self.camera_pos.x) * t_x;
```

---

## 7. Simplicity First
- Prefer clean, straightforward, readable code over clever meta-programming.
- Expose physics impulses, speeds, timings, and juice factors as named constants (`pub const`) rather than scattering magic numbers across calculation bodies.
