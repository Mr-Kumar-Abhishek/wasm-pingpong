(() => {
  const TABLE_W = 900;
  const TABLE_H = 520;
  const PADDLE_W = 14;
  const PADDLE_H = 92;
  const P1_X = 44;
  const P2_X = 856;

  let wasm = null;
  const keys = new Set();
  const touchState = {
    p1: { up: false, down: false, smash: false },
    p2: { up: false, down: false, smash: false },
  };
  let lastScoreSum = 0;

  const canvas = document.getElementById('tableCanvas');
  const ctx = canvas.getContext('2d');
  const scoreP1El = document.getElementById('scoreP1');
  const scoreP2El = document.getElementById('scoreP2');
  const rallyEl = document.getElementById('rallyDisplay');
  const phaseEl = document.getElementById('phaseDisplay');
  const pad1El = document.getElementById('pad1Status');
  const pad2El = document.getElementById('pad2Status');

  function readGamepad(index) {
    const pads = navigator.getGamepads ? navigator.getGamepads() : [];
    const gp = pads[index];
    if (!gp) return null;
    let ay = gp.axes[1] || 0;
    if (gp.buttons[12]?.pressed) ay = -1;
    if (gp.buttons[13]?.pressed) ay = 1;
    const smash = Boolean(gp.buttons[0]?.pressed);
    const spin = Boolean(gp.buttons[1]?.pressed || gp.buttons[5]?.pressed);
    return { ay, btns: (smash ? 1 : 0) | (spin ? 2 : 0), id: gp.id };
  }

  function readP1() {
    const gp = readGamepad(0);
    if (gp) {
      pad1El.textContent = `Connected: ${gp.id.slice(0, 26)}`;
      return gp;
    }
    pad1El.textContent = 'Disconnected (W/S + Space/Shift)';
    const ay = (keys.has('KeyS') || touchState.p1.down ? 1 : 0) - (keys.has('KeyW') || touchState.p1.up ? 1 : 0);
    const smash = keys.has('Space') || touchState.p1.smash;
    const spin = keys.has('ShiftLeft');
    return { ay, btns: (smash ? 1 : 0) | (spin ? 2 : 0) };
  }

  function readP2() {
    const gp = readGamepad(1);
    if (gp) {
      pad2El.textContent = `Connected: ${gp.id.slice(0, 26)}`;
      return gp;
    }
    pad2El.textContent = 'Disconnected (Up/Down + Enter/RShift)';
    const ay = (keys.has('ArrowDown') || touchState.p2.down ? 1 : 0) - (keys.has('ArrowUp') || touchState.p2.up ? 1 : 0);
    const smash = keys.has('Enter') || touchState.p2.smash;
    const spin = keys.has('ShiftRight');
    return { ay, btns: (smash ? 1 : 0) | (spin ? 2 : 0) };
  }

  function rumbleBoth() {
    const pads = navigator.getGamepads ? navigator.getGamepads() : [];
    for (const i of [0, 1]) {
      const act = pads[i]?.vibrationActuator;
      if (act && act.playEffect) {
        act.playEffect('dual-rumble', { duration: 160, strongMagnitude: 0.6, weakMagnitude: 0.3 }).catch(() => {});
      }
    }
  }

  function drawTable() {
    ctx.fillStyle = '#0d47a1';
    ctx.fillRect(0, 0, TABLE_W, TABLE_H);

    // Outer boundary & center line
    ctx.strokeStyle = '#ffffff';
    ctx.lineWidth = 4;
    ctx.strokeRect(4, 4, TABLE_W - 8, TABLE_H - 8);
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(0, TABLE_H / 2);
    ctx.lineTo(TABLE_W, TABLE_H / 2);
    ctx.stroke();

    // Center net
    ctx.strokeStyle = 'rgba(255,255,255,0.85)';
    ctx.setLineDash([8, 6]);
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.moveTo(TABLE_W / 2, 0);
    ctx.lineTo(TABLE_W / 2, TABLE_H);
    ctx.stroke();
    ctx.setLineDash([]);
  }

  function frame() {
    if (wasm) {
      const p1 = readP1();
      const p2 = readP2();
      wasm.pp_step(p1.ay, p1.btns, p2.ay, p2.btns);

      const s1 = wasm.pp_score_p1();
      const s2 = wasm.pp_score_p2();
      if (s1 + s2 > lastScoreSum) {
        lastScoreSum = s1 + s2;
        rumbleBoth();
      }
      scoreP1El.textContent = String(s1);
      scoreP2El.textContent = String(s2);
      rallyEl.textContent = `Rally ${wasm.pp_rally()} · Best ${wasm.pp_best_rally()}`;

      const phase = wasm.pp_phase();
      const winner = wasm.pp_winner();
      const server = wasm.pp_server();
      if (winner > 0) phaseEl.textContent = `P${winner} WINS!`;
      else if (phase === 0) phaseEl.textContent = `SERVING (P${server})`;
      else phaseEl.textContent = 'PLAYING';

      drawTable();

      // Paddles
      ctx.fillStyle = '#ef4444';
      ctx.fillRect(P1_X - PADDLE_W / 2, wasm.pp_p1_y() - PADDLE_H / 2, PADDLE_W, PADDLE_H);
      ctx.fillStyle = '#facc15';
      ctx.fillRect(P2_X - PADDLE_W / 2, wasm.pp_p2_y() - PADDLE_H / 2, PADDLE_W, PADDLE_H);

      // Ball (glows orange when spinning hard)
      const spin = Math.abs(wasm.pp_ball_spin());
      ctx.fillStyle = spin > 0.8 ? '#fb923c' : '#ffffff';
      ctx.beginPath();
      ctx.arc(wasm.pp_ball_x(), wasm.pp_ball_y(), 9, 0, Math.PI * 2);
      ctx.fill();
      ctx.strokeStyle = '#0e1117';
      ctx.lineWidth = 2;
      ctx.stroke();
    }
    requestAnimationFrame(frame);
  }

  window.addEventListener('keydown', (e) => {
    if (['Space', 'ArrowUp', 'ArrowDown'].includes(e.code)) e.preventDefault();
    keys.add(e.code);
  });
  window.addEventListener('keyup', (e) => keys.delete(e.code));

  document.querySelectorAll('[data-touch]').forEach((btn) => {
    const [who, act] = btn.dataset.touch.split(':');
    const set = (v) => { touchState[who][act] = v; };
    btn.addEventListener('pointerdown', (e) => { e.preventDefault(); set(true); });
    btn.addEventListener('pointerup', () => set(false));
    btn.addEventListener('pointercancel', () => set(false));
    btn.addEventListener('pointerleave', () => set(false));
  });

  document.getElementById('btnReset').addEventListener('click', () => {
    if (wasm) {
      wasm.pp_init();
      lastScoreSum = 0;
    }
  });

  async function boot() {
    const res = await fetch('./pkg/pingpong_wasm.wasm');
    const bytes = await res.arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasm = instance.exports;
    wasm.pp_init();
    requestAnimationFrame(frame);
  }

  boot().catch((err) => {
    phaseEl.textContent = `WASM ERROR: ${err.message}`;
  });
})();
