# COCOMO II.2000 Post-Architecture Cost & Effort Report — WASM Ping Pong

## 1. Executive Summary
- **Project:** WASM Ping Pong (`Mr-Kumar-Abhishek/wasm-pingpong`) — 2-Player Simultaneous Table Tennis in `#![no_std]` Rust + WebAssembly
- **Model:** COCOMO II.2000 Post-Architecture (`A = 2.94`, `B = 0.91`, `C = 3.67`, `D = 0.28`)
- **Measured Codebase Size:** **924 SLOC** (**0.924 KSLOC**; `1,095` raw lines)
- **Nominal Effort ($PM_{\text{nominal}}$):** **2.70 Person-Months**
- **Adjusted Effort ($PM_{\text{adjusted}}$):** **1.20 Person-Months**
- **Development Schedule ($TDEV$):** **3.89 Months**
- **Average Staffing:** **0.31 FTE**
- **Estimated Cost (at $10,000 / PM):** **$12,034**

---

## 2. Measured Source Lines of Code (SLOC)

| File | Raw Lines | Logical SLOC | Role |
|---|---:|---:|---|
| `crates/pingpong-core/src/lib.rs` | 451 | 370 | 60Hz ITTF table tennis engine & 16 TDD tests |
| `crates/pingpong-wasm/src/lib.rs` | 120 | 84 | no_std WASM C-ABI bindings & 2 TDD tests |
| `web/index.html` | 90 | 85 | Mobile-friendly HTML5 shell & controller HUD |
| `web/style.css` | 119 | 100 | Responsive table, scoreboard & touch paddle styles |
| `web/app.js` | 177 | 153 | 60 FPS Canvas renderer, Gamepad API Slots 0/1, keyboard/touch |
| `web/docs.html` | 54 | 54 | In-app engineering documentation viewer |
| `.github/workflows/ci.yml` | 30 | 28 | Rust test, TDD count gate, Clippy, WASM CI |
| `.github/workflows/pages.yml` | 54 | 50 | GitHub Pages WASM & docs deployment |
| **Total** | **1,095** | **924** | **0.924 KSLOC** |
