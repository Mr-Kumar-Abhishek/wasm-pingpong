//! Zero-dependency `#![no_std]` 60 Hz 2-player simultaneous table tennis engine (ITTF rules).

#![cfg_attr(not(test), no_std)]

pub const TABLE_W: f32 = 900.0;
pub const TABLE_H: f32 = 520.0;
pub const PADDLE_H: f32 = 92.0;
pub const PADDLE_W: f32 = 14.0;
pub const P1_X: f32 = 44.0;
pub const P2_X: f32 = 856.0;
pub const BALL_RADIUS: f32 = 9.0;
pub const MAX_BALL_SPEED: f32 = 16.0;
pub const SERVE_TICKS: u16 = 60;

const PADDLE_SPEED: f32 = 6.8;
const BASE_SERVE_VX: f32 = 6.4;

/// Simultaneous controller input for one paddle in a single 60 Hz tick.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PaddleInput {
    pub ay: f32,
    pub smash: bool,
    pub spin: bool,
}

impl PaddleInput {
    /// Decodes vertical axis (`-1.0..=1.0`) and button bitmask (`bit 0 = smash, bit 1 = spin`).
    #[must_use]
    pub const fn from_bits(ay: f32, btns: u32) -> Self {
        Self {
            ay,
            smash: (btns & 1) != 0,
            spin: (btns & 2) != 0,
        }
    }
}

/// Current phase of the ping pong match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MatchPhase {
    Serving = 0,
    Playing = 1,
    MatchOver = 2,
}

/// Complete 2-player simultaneous table tennis match state.
#[derive(Debug, Clone, PartialEq)]
pub struct PingPongMatch {
    pub p1_y: f32,
    pub p1_vy: f32,
    pub p2_y: f32,
    pub p2_vy: f32,
    pub ball_x: f32,
    pub ball_y: f32,
    pub ball_vx: f32,
    pub ball_vy: f32,
    pub ball_spin: f32,
    pub score_p1: u16,
    pub score_p2: u16,
    pub server: u8,
    pub rally: u16,
    pub best_rally: u16,
    pub serve_ticks: u16,
    pub phase: MatchPhase,
    pub winner: i8,
}

impl Default for PingPongMatch {
    fn default() -> Self {
        Self::new()
    }
}

impl PingPongMatch {
    /// Creates a new ITTF 11-point win-by-2 table tennis match.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            p1_y: TABLE_H * 0.5,
            p1_vy: 0.0,
            p2_y: TABLE_H * 0.5,
            p2_vy: 0.0,
            ball_x: TABLE_W * 0.5,
            ball_y: TABLE_H * 0.5,
            ball_vx: BASE_SERVE_VX,
            ball_vy: 1.8,
            ball_spin: 0.0,
            score_p1: 0,
            score_p2: 0,
            server: 1,
            rally: 0,
            best_rally: 0,
            serve_ticks: SERVE_TICKS,
            phase: MatchPhase::Serving,
            winner: -1,
        }
    }

    /// Advances the simulation by one 60 Hz frame with simultaneous inputs for both paddles.
    pub fn step(&mut self, p1_in: PaddleInput, p2_in: PaddleInput) {
        if self.phase == MatchPhase::MatchOver {
            return;
        }

        Self::move_paddle(&mut self.p1_y, &mut self.p1_vy, p1_in.ay);
        Self::move_paddle(&mut self.p2_y, &mut self.p2_vy, p2_in.ay);

        if self.phase == MatchPhase::Serving {
            if self.serve_ticks > 0 {
                self.serve_ticks -= 1;
            }
            self.ball_x = TABLE_W * 0.5;
            self.ball_y = if self.server == 1 {
                self.p1_y
            } else {
                self.p2_y
            };
            if self.serve_ticks == 0 {
                self.phase = MatchPhase::Playing;
                self.ball_vx = if self.server == 1 {
                    BASE_SERVE_VX
                } else {
                    -BASE_SERVE_VX
                };
                self.ball_vy = if (self.score_p1 + self.score_p2).is_multiple_of(2) {
                    2.0
                } else {
                    -2.0
                };
                self.ball_spin = 0.0;
            }
            return;
        }

        // Magnus spin curve
        self.ball_vy += self.ball_spin * 0.045;
        self.ball_x += self.ball_vx;
        self.ball_y += self.ball_vy;

        // Top / bottom table boundary bounces
        if self.ball_y - BALL_RADIUS < 0.0 {
            self.ball_y = BALL_RADIUS;
            self.ball_vy = self.ball_vy.abs();
            self.ball_spin *= 0.7;
        } else if self.ball_y + BALL_RADIUS > TABLE_H {
            self.ball_y = TABLE_H - BALL_RADIUS;
            self.ball_vy = -self.ball_vy.abs();
            self.ball_spin *= 0.7;
        }

        // P1 paddle collision (left)
        let p1_right = P1_X + PADDLE_W * 0.5;
        let half_h = PADDLE_H * 0.5 + BALL_RADIUS;
        if self.ball_vx < 0.0
            && self.ball_x - BALL_RADIUS <= p1_right
            && self.ball_x >= P1_X - PADDLE_W
            && (self.ball_y - self.p1_y).abs() <= half_h
        {
            self.ball_x = p1_right + BALL_RADIUS;
            let offset = ((self.ball_y - self.p1_y) / (PADDLE_H * 0.5)).clamp(-1.0, 1.0);
            let boost = if p1_in.smash { 1.32 } else { 1.06 };
            self.ball_vx = (self.ball_vx.abs() * boost).clamp(BASE_SERVE_VX, MAX_BALL_SPEED);
            self.ball_vy = offset * 7.2 + self.p1_vy * 0.35;
            self.ball_spin = if p1_in.spin {
                self.p1_vy.clamp(-1.0, 1.0) * 1.8 + offset * 0.8
            } else {
                self.p1_vy * 0.15
            };
            self.rally += 1;
            if self.rally > self.best_rally {
                self.best_rally = self.rally;
            }
        }

        // P2 paddle collision (right)
        let p2_left = P2_X - PADDLE_W * 0.5;
        if self.ball_vx > 0.0
            && self.ball_x + BALL_RADIUS >= p2_left
            && self.ball_x <= P2_X + PADDLE_W
            && (self.ball_y - self.p2_y).abs() <= half_h
        {
            self.ball_x = p2_left - BALL_RADIUS;
            let offset = ((self.ball_y - self.p2_y) / (PADDLE_H * 0.5)).clamp(-1.0, 1.0);
            let boost = if p2_in.smash { 1.32 } else { 1.06 };
            self.ball_vx = -(self.ball_vx.abs() * boost).clamp(BASE_SERVE_VX, MAX_BALL_SPEED);
            self.ball_vy = offset * 7.2 + self.p2_vy * 0.35;
            self.ball_spin = if p2_in.spin {
                self.p2_vy.clamp(-1.0, 1.0) * 1.8 + offset * 0.8
            } else {
                self.p2_vy * 0.15
            };
            self.rally += 1;
            if self.rally > self.best_rally {
                self.best_rally = self.rally;
            }
        }

        // Point scoring
        if self.ball_x < 0.0 {
            self.score_p2 += 1;
            self.on_point_scored();
        } else if self.ball_x > TABLE_W {
            self.score_p1 += 1;
            self.on_point_scored();
        }
    }

    fn move_paddle(y: &mut f32, vy: &mut f32, ay: f32) {
        let clamped = if ay.abs() < 0.12 {
            0.0
        } else {
            ay.clamp(-1.0, 1.0)
        };
        *vy = *vy * 0.45 + clamped * PADDLE_SPEED * 0.55;
        let half = PADDLE_H * 0.5;
        *y = (*y + *vy).clamp(half, TABLE_H - half);
    }

    fn on_point_scored(&mut self) {
        self.rally = 0;
        let s1 = self.score_p1;
        let s2 = self.score_p2;
        if (s1 >= 11 || s2 >= 11) && s1.abs_diff(s2) >= 2 {
            self.phase = MatchPhase::MatchOver;
            self.winner = if s1 > s2 { 1 } else { 2 };
            return;
        }
        // ITTF serve rotation: every 2 points, or every 1 point at 10-10+ deuce
        let total = s1 + s2;
        if s1 >= 10 && s2 >= 10 {
            self.server = if self.server == 1 { 2 } else { 1 };
        } else if total.is_multiple_of(2) {
            self.server = if self.server == 1 { 2 } else { 1 };
        }
        self.phase = MatchPhase::Serving;
        self.serve_ticks = SERVE_TICKS;
        self.ball_spin = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state_starts_in_serving_phase() {
        let m = PingPongMatch::new();
        assert_eq!(m.phase, MatchPhase::Serving);
        assert_eq!(m.server, 1);
        assert_eq!(m.winner, -1);
    }

    #[test]
    fn simultaneous_dual_paddle_movement_and_bounds() {
        let mut m = PingPongMatch::new();
        let p1 = PaddleInput::from_bits(-1.0, 0);
        let p2 = PaddleInput::from_bits(1.0, 0);
        for _ in 0..20 {
            m.step(p1, p2);
        }
        assert!(m.p1_y < TABLE_H * 0.5);
        assert!(m.p2_y > TABLE_H * 0.5);
        for _ in 0..100 {
            m.step(p1, p2);
        }
        assert!(m.p1_y >= PADDLE_H * 0.5);
        assert!(m.p2_y <= TABLE_H - PADDLE_H * 0.5);
    }

    #[test]
    fn deadzone_ignores_tiny_stick_drift() {
        let mut m = PingPongMatch::new();
        m.step(PaddleInput::from_bits(0.08, 0), PaddleInput::from_bits(-0.08, 0));
        assert_eq!(m.p1_y, TABLE_H * 0.5);
        assert_eq!(m.p2_y, TABLE_H * 0.5);
    }

    #[test]
    fn serve_countdown_transitions_to_playing() {
        let mut m = PingPongMatch::new();
        for _ in 0..SERVE_TICKS {
            m.step(PaddleInput::default(), PaddleInput::default());
        }
        assert_eq!(m.phase, MatchPhase::Playing);
        assert!(m.ball_vx > 0.0);
    }

    #[test]
    fn top_and_bottom_wall_bounces_keep_ball_in_table() {
        let mut m = PingPongMatch::new();
        m.phase = MatchPhase::Playing;
        m.ball_y = 4.0;
        m.ball_vy = -5.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert!(m.ball_vy > 0.0);

        m.ball_y = TABLE_H - 4.0;
        m.ball_vy = 5.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert!(m.ball_vy < 0.0);
    }

    #[test]
    fn p1_paddle_return_increments_rally_and_smash_boosts_speed() {
        let mut m = PingPongMatch::new();
        m.phase = MatchPhase::Playing;
        m.ball_x = P1_X + PADDLE_W * 0.5 + BALL_RADIUS - 1.0;
        m.ball_y = m.p1_y;
        m.ball_vx = -8.0;
        m.step(PaddleInput::from_bits(0.0, 1), PaddleInput::default());
        assert!(m.ball_vx > 9.0);
        assert_eq!(m.rally, 1);
        assert_eq!(m.best_rally, 1);
    }

    #[test]
    fn p2_paddle_return_reverses_ball_and_applies_spin() {
        let mut m = PingPongMatch::new();
        m.phase = MatchPhase::Playing;
        m.ball_x = P2_X - PADDLE_W * 0.5 - BALL_RADIUS + 1.0;
        m.ball_y = m.p2_y + 10.0;
        m.ball_vx = 8.0;
        m.step(PaddleInput::default(), PaddleInput::from_bits(1.0, 2));
        assert!(m.ball_vx < 0.0);
        assert!(m.ball_spin.abs() > 0.1);
    }

    #[test]
    fn magnus_spin_curves_ball_trajectory() {
        let mut m = PingPongMatch::new();
        m.phase = MatchPhase::Playing;
        m.ball_vy = 0.0;
        m.ball_spin = 2.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert!(m.ball_vy > 0.0);
    }

    #[test]
    fn scoring_left_and_right_goals() {
        let mut m = PingPongMatch::new();
        m.phase = MatchPhase::Playing;
        m.ball_x = -2.0;
        m.ball_vx = -6.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert_eq!(m.score_p2, 1);
        assert_eq!(m.phase, MatchPhase::Serving);

        m.phase = MatchPhase::Playing;
        m.ball_x = TABLE_W + 2.0;
        m.ball_vx = 6.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert_eq!(m.score_p1, 1);
    }

    #[test]
    fn ittf_serve_rotates_every_two_points_and_every_one_at_deuce() {
        let mut m = PingPongMatch::new();
        assert_eq!(m.server, 1);
        m.phase = MatchPhase::Playing;
        m.ball_x = TABLE_W + 2.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert_eq!(m.server, 1); // 1-0: still P1

        m.phase = MatchPhase::Playing;
        m.ball_x = TABLE_W + 2.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert_eq!(m.server, 2); // 2-0: switches to P2

        // At 10-10 deuce, rotates every single point
        m.score_p1 = 10;
        m.score_p2 = 10;
        m.server = 1;
        m.phase = MatchPhase::Playing;
        m.ball_x = TABLE_W + 2.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert_eq!(m.server, 2);
    }

    #[test]
    fn deuce_requires_two_point_lead_to_win() {
        let mut m = PingPongMatch::new();
        m.score_p1 = 10;
        m.score_p2 = 10;
        m.phase = MatchPhase::Playing;
        m.ball_x = TABLE_W + 2.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert_eq!(m.score_p1, 11);
        assert_eq!(m.phase, MatchPhase::Serving);
        assert_eq!(m.winner, -1);

        m.phase = MatchPhase::Playing;
        m.ball_x = TABLE_W + 2.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert_eq!(m.score_p1, 12);
        assert_eq!(m.phase, MatchPhase::MatchOver);
        assert_eq!(m.winner, 1);
    }

    #[test]
    fn match_over_freezes_simulation() {
        let mut m = PingPongMatch::new();
        m.phase = MatchPhase::MatchOver;
        m.winner = 2;
        let bx = m.ball_x;
        m.ball_vx = 10.0;
        m.step(PaddleInput::from_bits(1.0, 1), PaddleInput::default());
        assert_eq!(m.ball_x, bx);
    }

    #[test]
    fn ball_speed_caps_at_max_ball_speed() {
        let mut m = PingPongMatch::new();
        m.phase = MatchPhase::Playing;
        m.ball_x = P1_X + PADDLE_W * 0.5 + BALL_RADIUS - 1.0;
        m.ball_y = m.p1_y;
        m.ball_vx = -15.5;
        m.step(PaddleInput::from_bits(0.0, 1), PaddleInput::default());
        assert!(m.ball_vx <= MAX_BALL_SPEED);
    }

    #[test]
    fn p2_can_win_eleven_zero_shutout() {
        let mut m = PingPongMatch::new();
        m.score_p2 = 10;
        m.phase = MatchPhase::Playing;
        m.ball_x = -2.0;
        m.ball_vx = -6.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert_eq!(m.score_p2, 11);
        assert_eq!(m.phase, MatchPhase::MatchOver);
        assert_eq!(m.winner, 2);
    }

    #[test]
    fn rally_resets_after_point_but_best_rally_persists() {
        let mut m = PingPongMatch::new();
        m.phase = MatchPhase::Playing;
        m.rally = 7;
        m.best_rally = 7;
        m.ball_x = TABLE_W + 2.0;
        m.step(PaddleInput::default(), PaddleInput::default());
        assert_eq!(m.rally, 0);
        assert_eq!(m.best_rally, 7);
    }

    #[test]
    fn paddle_input_decodes_smash_and_spin_bits() {
        let inp = PaddleInput::from_bits(-0.5, 3);
        assert_eq!(inp.ay, -0.5);
        assert!(inp.smash);
        assert!(inp.spin);
    }
}
