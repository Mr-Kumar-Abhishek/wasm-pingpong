# Software Development Life Cycle (SDLC) — WASM Ping Pong

## 1. Process Model
Iterative & Incremental Agile SDLC backed by Rust TDD (`>= 18` automated tests), Clippy (`-D warnings`), `wasm32-unknown-unknown --release` builds, and automated deployment to `gh-pages`.

## 2. System Architecture

```mermaid
flowchart LR
  GP["Gamepad[0] & Gamepad[1] / Keyboard / Touch"] -->|"60 FPS Poll"| JS["Canvas 2D Renderer (web/app.js)"]
  JS -->|"pp_step(p1, p2)"| WASM["pingpong-wasm (no_std cdylib)"]
  WASM --> CORE["pingpong-core (60Hz ITTF Physics)"]
```
