# Spec-Driven Development (SDD) Workflow & Protocols

This document defines the mandatory protocol for AI agents modifying or designing game features in the FlappyGun Rust + Macroquad codebase.

---

## 1. The Design-First Principle (Mandatory Spec Generation)

Whenever the AI agent receives a new game idea, feature request, mechanic overhaul, or major refactor:
1. **Never jump directly into writing Rust code or modifying the build system.**
2. **Draft / Update the Specification First**:
   - Create or update the relevant section in `.agents/gdd.md` (or generate a dedicated feature design document under `.agents/features/<feature_name>.md`).
   - The document MUST specify:
     - **Feature Intent & Core Loop Interaction**: How does it interact with gun recoil, tumbling, and endless scrolling?
     - **Player Experience & Juice**: How does it reinforce "cartoony badassery" and game juice?
     - **Mechanics & Math**: Formulas, collision behaviors, vector calculations, and state transitions.
     - **Balancing & Difficulty**: Constants, progression thresholds, and tuning parameters.
     - **Asset & Audio Requirements**: Textures, audio effects, particles, and screen shake trauma.
3. **Execution Alignment**:
   - Once designed and approved, implementation must strictly adhere to the documented specification.

---

## 2. Pre-Implementation Validation Checklist
Before modifying any `.rs`, `.gradle`, or asset file:
- [ ] Has the mechanic been documented in `.agents/gdd.md` or a feature spec?
- [ ] Are all physics calculations deterministic and `dt`-independent?
- [ ] Are all tunable values exposed as named `pub const` constants?
- [ ] Are network calls or file operations strictly relegated to non-blocking worker threads?
- [ ] Does the feature include appropriate screen juice (flash, shake, or hitstop)?

---

## 3. Post-Implementation Verification Checklist
Always perform these verification steps before concluding any task:
1. **Rust Typecheck & Build**:
   ```bash
   cargo check
   cargo build
   ```
   Ensure zero compiler errors and zero unaddressed warnings.
2. **Android Multi-Architecture Gradle Build**:
   ```bash
   cd android && ./gradlew assembleDebug
   ```
   Ensure the APK packages clean native `.so` libraries for all 4 target ABIs (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`).
3. **Viewport & Touch Parity**:
   - Verify virtual viewport coordinates ($480 \times 800$) with black letterboxing.
   - Verify mouse and touchscreen input parity via `viewport.to_virtual()`.
