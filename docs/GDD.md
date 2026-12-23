# Game Design Document (GDD) — WASM Ping Pong

## 1. High Concept
**WASM Ping Pong** is a 60 Hz **2-player simultaneous table tennis** game built in zero-dependency `#![no_std]` **Rust** compiled to **WebAssembly**, supporting **dual simultaneous USB/Bluetooth Gamepad controllers** (+ simultaneous keyboard and mobile touch controls) with ITTF 11-point win-by-2 scoring and Magnus spin physics.

## 2. Core Mechanics
- **Table (`900 × 520`):** Tournament blue ITTF surface with center net and top/bottom bounces.
- **Simultaneous Dual-Controller Loop:** Polls `Gamepad[0]` (P1 Crimson) and `Gamepad[1]` (P2 Gold) every 60 Hz frame.
- **Smash & Spin:** `A/Cross` smash boosts return velocity (`1.32×`, capped at `MAX_BALL_SPEED`); `B/RB` spin imparts Magnus curve (`ball_vy += ball_spin * 0.045`).
- **ITTF Scoring:** First to 11 (win by 2), with serve rotating every 2 points (and every 1 point at `10–10` deuce).
