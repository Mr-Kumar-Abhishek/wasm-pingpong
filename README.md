# WASM Ping Pong — 2-Player Simultaneous Table Tennis (Rust + WASM)

A real-time 60 Hz **2-player simultaneous ping pong** game built in zero-dependency `#![no_std]` **Rust** compiled to **WebAssembly**, featuring **dual Gamepad API controller support** (`Gamepad 0` vs `Gamepad 1`), ITTF 11-point win-by-2 scoring, Magnus spin & smash mechanics, and automated **GitHub Pages** deployment.

- **Play Live (GitHub Pages):** [https://mr-kumar-abhishek.github.io/wasm-pingpong/](https://mr-kumar-abhishek.github.io/wasm-pingpong/)
- **Documentation:**
  - [Game Design Document (GDD)](docs/GDD.md)
  - [Software Development Life Cycle (SDLC)](docs/SDLC.md)
  - [Agile Sprints & Backlog](docs/AGILE-SPRINTS.md)
  - [COCOMO II.2000 Cost & Effort Report](docs/COCOMO-2000-REPORT.md)

## Controls
- **Gamepads (Simultaneous):** Left Stick Y / D-Pad = Move · `A/Cross` = Smash · `B/RB` = Spin
- **Keyboard Fallback:** P1 `W/S` + `Space` (Smash) / `LShift` (Spin) · P2 `Up/Down` + `Enter` (Smash) / `RShift` (Spin)

## Build & Test

```bash
cargo test --workspace
cargo build -p pingpong-wasm --target wasm32-unknown-unknown --release
```

## License
MIT — see [LICENSE](LICENSE).
