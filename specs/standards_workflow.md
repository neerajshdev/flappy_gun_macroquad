# Standards & Workflow Specification: Rust Guidelines & SDD Protocols

**Part of:** [FlappyGun Specification Driven Development (SDD)](./index.md)

---

## 1. Rust & Macroquad Coding Standards

### 1.1 Mandatory File Header
Every Rust source file must start with a structured header comment explicitly documenting its role and system dependencies:

```rust
//! ==============================================================================
//! Module: <module_name>.rs
//! Role: <Clear 1-2 sentence description of mechanical/gameplay responsibility>
//! Architecture: <Entity / System / UI / Network Worker>
//! Dependencies: <Internal crate modules, Macroquad, crates>
//! ==============================================================================
```

### 1.2 Standard Module Structure
1. **Module Header Comment** (`//! ...`)
2. **Imports** (`use ...`):
   - External crates (`macroquad::prelude::*`, `serde::*`)
   - Internal crate modules (`crate::assets::Assets`, `crate::juice::JuiceManager`)
3. **Constants & Tunables** (`pub const ...`)
4. **Data Structs & Enums** (with appropriate derives: `Clone`, `Debug`, `PartialEq`, `Serialize`, `Deserialize`)
5. **Main Struct Definition** (`pub struct ...`)
6. **Main Implementation Block** (`impl ...`):
   - Constructor (`pub fn new(...) -> Self`)
   - Public API methods (`pub fn update(...)`, `pub fn draw(...)`)
   - Private helper methods
7. **Auxiliary Traits & Utilities**

---

## 2. Safety, Robustness & Simplicity

### 2.1 Memory Safety & Panic Prevention
1. **Zero Unsafe in Gameplay**: All physics, rendering, game math, and entity logic must be 100% safe Rust. Unsafe is strictly reserved for JNI entrypoint declarations.
2. **No Unhandled Panics in the Game Loop**:
   - Never call `.unwrap()` or `.expect()` on values that could be `None` or `Err` during runtime.
   - Use pattern matching (`if let Some(...)`), graceful fallbacks (`.unwrap_or(0)`), or bubble errors.
   - The game must never crash if an audio asset fails to load, an ad network is unreachable, or a network request drops.
3. **Explicit Typing**: All public functions and methods must declare explicit parameter and return types.

### 2.2 Simplicity First & "Why" Comments
- **Simplicity First**: Write straightforward, readable, idiomatic Rust. Avoid complex macros or unnecessary generics.
- **Named Tunables**: Expose physics impulses, speeds, timings, and screen juice multipliers as named constants (`pub const`) rather than burying magic numbers in calculations.
- **Explain "Why", Not "What"**: Document non-obvious math, vector inversions, and engine workarounds:

```rust
// Invert barrel direction vector so shooting downward propels the gun upward
let impulse_dir = -shot_direction.normalize_or_zero();

// Lerp camera toward player with lead offset for dynamic anticipation
let target_x = self.gun.pos.x + Self::CAMERA_LEAD_X;
let t_x = (Self::CAMERA_LERP_SPEED_X * dt).min(1.0);
self.camera_pos.x += (target_x - self.camera_pos.x) * t_x;
```

---

## 3. Viewport & Input Resolution Discipline
- **Canvas Reference**: All entity coordinates, physics boundaries, and UI hit-tests must align with the canonical **$480 \times 800$ virtual canvas**.
- **Input Translation**: Raw touch and mouse positions from Macroquad (`mouse_position()`) are physical window coordinates and must always be translated through `viewport.to_virtual()` before performing UI hit tests.

---

## 4. Spec-Driven Development (SDD) Protocols

### 4.1 The Design-First Principle
Whenever introducing a mechanic, tuning physics, or refactoring architecture:
1. **Never write code before updating specifications.**
2. **Update the Spec**: Modify the relevant file in `./specs/` (`game_design.md`, `monetization_revive.md`, or `systems_architecture.md`).
3. **Specify Fully**: Detail player feel, formulas, state machine changes, and constants.
4. **Implement Strictly**: Implement in code only after the spec is updated.

### 4.2 Pre-Implementation Validation Checklist
Before editing any `.rs`, `.gradle`, or asset file:
- [ ] Is the mechanic/change fully documented in the matching `./specs/` document?
- [ ] Are all physics calculations deterministic and `dt`-independent?
- [ ] Are all tunable values exposed as named `pub const` constants?
- [ ] Are network, disk I/O, and ad operations strictly non-blocking on worker threads?
- [ ] Are ad failure policies preserved (reward granted only on verified completion, no free revives)?
- [ ] Does the change include appropriate audiovisual juice (screen shake, particles, sound)?

### 4.3 Post-Implementation Verification Checklist
Always execute before completing any coding task:
1. **Rust Typecheck & Build**:
   ```bash
   cargo check
   cargo build
   ```
   Ensure zero compiler errors and zero warnings.
2. **Android Multi-ABI Gradle Build**:
   ```bash
   cd android && ./gradlew assembleDebug
   ```
   Ensure the APK packages clean native `.so` libraries for all 4 target ABIs (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`).
3. **Viewport & Touch Parity**:
   - Verify letterboxing and dynamic height scaling on portrait viewports.
   - Confirm touch and mouse input alignment via `viewport.to_virtual()`.
