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

<!-- BEGIN_BRAIN_DATA_ADDENDUM -->

---

## Antigravity Brain Data & AI Session Telemetry (`COCOMO II.2000 AI-Tools Calibrated Addendum`)

> Measured from `/home/userland/.gemini/antigravity-cli/brain` across **6** attributed AI session(s) and enriched via `gh` for `Mr-Kumar-Abhishek/wasm-pingpong`.

| Metric | Value |
| :--- | ---: |
| **GitHub Repository (`gh`)** | [`Mr-Kumar-Abhishek/wasm-pingpong`](https://github.com/Mr-Kumar-Abhishek/wasm-pingpong) (Public, `18 KB` on GitHub) |
| **Primary Language (`gh`)** | `Rust` |
| **Attributed AI Sessions** | **6** |
| **Deduplicated Brain Data** | **0.14 MB** (`138.9 KB`) |
| **Raw Brain On-Disk Footprint** | 0.39 MB (`399.9 KB`) |
| **Estimated AI Tokens (`chars / 4`)** | **10,384** tokens |
| **Recorded Tool Calls** | 0 |
| **Brain Density (`KB / Code SLOC`)** | `0.14 KB/SLOC` (`10.3 tokens/SLOC`) |
| **Brain-to-GitHub Repo Size Ratio** | `7.72x` |
| **COCOMO II.2000 AI-Tools Calibrated Cost** | **$6,855** (`5,82,679 INR`, `0.61 PM`) |
| **Brain-Weighted Pro LLM Allocation (0.16% share)** | **$1** (`48 INR`) |

### Brain Data Category Breakdown (Deduplicated)

| Brain Category | Size (KB) | Size (MB) | Share |
| :--- | ---: | ---: | ---: |
| Transcripts (`transcript_full.jsonl`) | 105.8 KB | 0.10 MB | 76.2% |
| Steps, Tasks & Messages | 31.2 KB | 0.03 MB | 22.5% |
| Scratch Scripts (`scratch/`) | 1.0 KB | 0.00 MB | 0.7% |
| Artifacts & Media (`.md`, `.png`, `.jpg`) | 0.9 KB | 0.00 MB | 0.6% |

<!-- END_BRAIN_DATA_ADDENDUM -->
