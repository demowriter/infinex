(function () {
  const REGISTRY = new Map();
  const BIN_W = 4;
  const MAX_PILE_H = 15;
  const MAX_SETTLED = 85;
  const WIND_RADIUS = 120;

  let activeId = "none";
  let rafId = 0;
  let canvas = null;
  let ctx = null;
  let edgeCanvas = null;
  let edgeCtx = null;
  let width = 0;
  let height = 0;
  let footerH = 38;
  let particles = [];
  let pile = new Float32Array(0);
  let settled = [];
  let grassTufts = [];
  let waveEnergy = 0;
  let waveCenter = 0.5;
  let lastTime = 0;
  let lastDrawTime = 0;
  let windowFocused = document.hasFocus ? document.hasFocus() : true;
  let resizeObserver = null;

  const mouse = {
    x: -999,
    y: -999,
    vx: 0,
    vy: 0,
    lastX: -999,
    lastY: -999,
    lastAt: 0,
  };

  function seededRand(seed) {
    let s = seed >>> 0;
    return () => {
      s = (s * 1664525 + 1013904223) >>> 0;
      return s / 4294967296;
    };
  }

  function rand(min, max) {
    return min + Math.random() * (max - min);
  }

  function pick(arr) {
    return arr[Math.floor(Math.random() * arr.length)];
  }

  function getGroundY() {
    return Math.max(40, height - footerH);
  }

  function getPileAt(x) {
    if (!pile.length) return 0;
    const idx = Math.max(0, Math.min(pile.length - 1, Math.floor(x / BIN_W)));
    return pile[idx];
  }

  function depositPile(x, amount, radiusBins = 2) {
    if (!pile.length) return;
    const center = Math.max(0, Math.min(pile.length - 1, Math.floor(x / BIN_W)));
    for (let i = -radiusBins; i <= radiusBins; i++) {
      const idx = center + i;
      if (idx < 0 || idx >= pile.length) continue;
      const w = 1 - Math.abs(i) / (radiusBins + 1);
      pile[idx] = Math.min(MAX_PILE_H, pile[idx] + amount * w);
    }
  }

  function stepPileDiffusion(dt) {
    if (pile.length < 3) return;
    const melt = dt * 0.14;
    const next = new Float32Array(pile.length);
    for (let i = 0; i < pile.length; i++) {
      const l = pile[Math.max(0, i - 1)];
      const r = pile[Math.min(pile.length - 1, i + 1)];
      const smoothed = pile[i] * 0.72 + (l + r) * 0.14;
      next[i] = Math.max(0, smoothed - melt);
    }
    pile = next;
  }

  function applyWindToParticle(p, dt) {
    p.windVx = (p.windVx || 0) * Math.exp(-dt * 2.6);
    p.windVy = (p.windVy || 0) * Math.exp(-dt * 2.6);

    const speed = Math.hypot(mouse.vx, mouse.vy);
    if (speed < 45 || mouse.x < 0) return;

    const dx = p.x - mouse.x;
    const dy = p.y - mouse.y;
    const dist = Math.hypot(dx, dy);
    if (dist >= WIND_RADIUS) return;

    const falloff = Math.pow(1 - dist / WIND_RADIUS, 2);
    const swirl = (dx >= 0 ? 1 : -1) * Math.min(180, speed * 0.18);
    p.windVx += (mouse.vx * 0.55 + swirl * 0.2) * falloff * dt * 10;
    p.windVy += (mouse.vy * 0.4 - Math.abs(mouse.vx) * 0.16) * falloff * dt * 10;
    p.windVx = Math.max(-280, Math.min(280, p.windVx));
    p.windVy = Math.max(-220, Math.min(220, p.windVy));
    if (typeof p.rot === "number") {
      p.rot += mouse.vx * falloff * 0.004 * dt * 60;
    }
  }

  function blowGroundNearCursor(def, groundY) {
    const speed = Math.hypot(mouse.vx, mouse.vy);
    if (speed < 190 || mouse.y < groundY - 38 || mouse.y > height) return;

    const dirX = mouse.vx >= 0 ? 1 : -1;
    if (pile.length && def.id === "winter") {
      const center = Math.max(0, Math.min(pile.length - 1, Math.floor(mouse.x / BIN_W)));
      for (let i = -5; i <= 5; i++) {
        const idx = center + i;
        if (idx < 0 || idx >= pile.length || pile[idx] < 0.6) continue;
        const f = 1 - Math.abs(i) / 6;
        const removed = pile[idx] * 0.35 * f;
        pile[idx] = Math.max(0, pile[idx] - removed);
        if (Math.random() < 0.35 && particles.length < (def.count || 34) + 18) {
          const puff = def.spawn(width, height, false);
          puff.x = idx * BIN_W + rand(-3, 3);
          puff.y = groundY - pile[idx] - rand(1, 5);
          puff.windVx = mouse.vx * 0.45 + dirX * rand(30, 80);
          puff.windVy = -rand(45, 120);
          particles.push(puff);
        }
      }
    }

    if (settled.length) {
      for (let i = settled.length - 1; i >= 0; i--) {
        const s = settled[i];
        if (Math.abs(s.x - mouse.x) < 42 && Math.random() < 0.45) {
          settled.splice(i, 1);
          if (particles.length < (def.count || 22) + 14) {
            const p = def.spawn(width, height, false);
            p.x = s.x;
            p.y = s.y - 3;
            p.color = s.color;
            p.windVx = mouse.vx * 0.5 + dirX * rand(35, 95);
            p.windVy = -rand(55, 135);
            particles.push(p);
          }
        }
      }
    }

    if (def.id === "summer") {
      waveEnergy = Math.min(1.8, waveEnergy + Math.min(1, speed / 900) * 0.35);
      waveCenter = Math.max(0.05, Math.min(0.95, mouse.x / Math.max(1, width)));
    }
  }

  function addSettledItem(item, maxCount) {
    settled.push(item);
    if (settled.length > maxCount) {
      settled.shift();
    }
  }

  // ---- Built-in Four Seasons Effects (extensible via DockEffects.register) ----

  function createWinterEffect() {
    const isLight = () => document.body.classList.contains("theme-light");
    return {
      id: "winter",
      label: "冬 · 落雪",
      shortLabel: "冬",
      icon: '<svg viewBox="0 0 20 20" fill="none" stroke="#7dd3fc" stroke-width="1.6" stroke-linecap="round"><path d="M10 2.2v15.6M3.25 6.1l13.5 7.8M16.75 6.1l-13.5 7.8"/><path d="M8.1 4.1 10 5.6l1.9-1.5M8.1 15.9 10 14.4l1.9 1.5M4.4 8.5l2.1-.3-.8-2M15.6 11.5l-2.1.3.8 2M14.3 6.2l-.8 2 2.1.3M5.7 13.8l.8-2-2.1-.3"/></svg>',
      count: 34,
      spawn(w, h, randomY) {
        const depth = rand(0.35, 1);
        return {
          x: rand(0, w),
          y: randomY ? rand(0, Math.max(40, h - footerH - 8)) : rand(-18, -4),
          r: 1.1 + depth * 2.1,
          vy: 18 + depth * 32,
          vx: rand(-6, 8),
          windVx: 0,
          windVy: 0,
          swayAmp: rand(6, 18),
          swayFreq: rand(0.7, 1.6),
          phase: rand(0, Math.PI * 2),
          alpha: 0.35 + depth * 0.55,
        };
      },
      update(p, dt, t, w, h) {
        applyWindToParticle(p, dt);
        p.y += (p.vy + p.windVy) * dt;
        p.x += (p.vx + p.windVx + Math.sin(t * p.swayFreq + p.phase) * p.swayAmp) * dt;
        const groundY = getGroundY();
        const surfaceY = groundY - getPileAt(p.x) * 0.7;
        if (p.y >= surfaceY) {
          depositPile(p.x, 0.32 + p.r * 0.14, 2);
          Object.assign(p, this.spawn(w, h, false));
          return;
        }
        if (p.y < -28) {
          p.y = -10;
        }
        if (p.x < -12) p.x = w + 10;
        if (p.x > w + 12) p.x = -10;
      },
      draw(c, p) {
        const light = isLight();
        c.save();
        c.globalAlpha = light ? p.alpha * 0.85 : p.alpha;
        c.fillStyle = light ? "#7dd3fc" : "#f8fafc";
        if (p.r > 2.4) {
          c.shadowColor = light ? "rgba(56, 189, 248, 0.45)" : "rgba(255, 255, 255, 0.65)";
          c.shadowBlur = 5;
        }
        c.beginPath();
        c.arc(p.x, p.y, p.r, 0, Math.PI * 2);
        c.fill();
        c.restore();
      },
      drawGround(c, w) {
        const groundY = getGroundY();
        if (!pile.length) return;
        const light = isLight();
        c.save();
        c.beginPath();
        c.moveTo(0, groundY + 1);
        for (let i = 0; i < pile.length; i++) {
          const px = Math.min(w, i * BIN_W + BIN_W * 0.5);
          const py = groundY - pile[i];
          if (i === 0) {
            c.lineTo(0, py);
          } else {
            const prevX = (i - 0.5) * BIN_W;
            const prevY = groundY - pile[i - 1];
            const midX = (prevX + px) * 0.5;
            const midY = (prevY + py) * 0.5;
            c.quadraticCurveTo(prevX, prevY, midX, midY);
          }
        }
        c.lineTo(w, groundY - pile[pile.length - 1]);
        c.lineTo(w, groundY + 1);
        c.closePath();

        const grad = c.createLinearGradient(0, groundY - MAX_PILE_H, 0, groundY + 2);
        if (light) {
          grad.addColorStop(0, "rgba(255, 255, 255, 0.96)");
          grad.addColorStop(1, "rgba(224, 242, 254, 0.82)");
        } else {
          grad.addColorStop(0, "rgba(248, 250, 252, 0.92)");
          grad.addColorStop(1, "rgba(203, 213, 225, 0.65)");
        }
        c.fillStyle = grad;
        c.shadowColor = light ? "rgba(56, 189, 248, 0.3)" : "rgba(186, 230, 253, 0.32)";
        c.shadowBlur = 4;
        c.fill();
        c.restore();
      },
      drawEdge(c, w, h, light) {
        const rnd = seededRand(20261204);
        const rgb = light ? "14, 165, 233" : "226, 244, 255";
        const hiRgb = light ? "56, 189, 248" : "255, 255, 255";

        const corners = [
          [w, 0, 145],
          [0, 0, 110],
          [w, h, 125],
          [0, h, 95],
        ];
        for (const [cx, cy, rad] of corners) {
          const g = c.createRadialGradient(cx, cy, 4, cx, cy, rad);
          g.addColorStop(0, `rgba(${hiRgb}, ${light ? 0.24 : 0.18})`);
          g.addColorStop(0.5, `rgba(${rgb}, ${light ? 0.11 : 0.08})`);
          g.addColorStop(1, "rgba(255,255,255,0)");
          c.fillStyle = g;
          c.fillRect(Math.max(0, cx - rad), Math.max(0, cy - rad), rad * 2, rad * 2);
        }

        function drawFrostBranch(x, y, angle, len, depth) {
          if (depth <= 0 || len < 4) return;
          const x2 = x + Math.cos(angle) * len;
          const y2 = y + Math.sin(angle) * len;
          c.beginPath();
          c.moveTo(x, y);
          c.lineTo(x2, y2);
          c.strokeStyle = `rgba(${hiRgb}, ${(0.08 + depth * 0.055) * (light ? 1.15 : 1)})`;
          c.lineWidth = 0.45 + depth * 0.25;
          c.stroke();

          const subCount = depth > 1 ? 2 : 1;
          for (let i = 0; i < subCount; i++) {
            const t = 0.35 + rnd() * 0.55;
            const bx = x + (x2 - x) * t;
            const by = y + (y2 - y) * t;
            const side = i % 2 === 0 ? 1 : -1;
            drawFrostBranch(bx, by, angle + side * (0.45 + rnd() * 0.45), len * (0.45 + rnd() * 0.25), depth - 1);
          }
        }

        c.save();
        c.lineCap = "round";
        for (let i = 0; i < 16; i++) {
          const sx = w - rnd() * 88;
          const sy = rnd() < 0.55 ? 0 : rnd() * 68;
          const baseAngle = sy === 0 ? Math.PI * (0.55 + rnd() * 0.35) : Math.PI * (0.72 + rnd() * 0.35);
          drawFrostBranch(sx, sy, baseAngle, 16 + rnd() * 28, 3);
        }
        for (let i = 0; i < 8; i++) {
          drawFrostBranch(rnd() * 64, 0, Math.PI * (0.2 + rnd() * 0.35), 12 + rnd() * 20, 2);
          drawFrostBranch(w - rnd() * 72, h, -Math.PI * (0.55 + rnd() * 0.35), 14 + rnd() * 22, 2);
        }
        for (let i = 0; i < 320; i++) {
          const cornerPick = rnd();
          let px, py;
          if (cornerPick < 0.48) {
            px = w - Math.pow(rnd(), 2) * 115;
            py = Math.pow(rnd(), 2) * 95;
          } else if (cornerPick < 0.72) {
            px = Math.pow(rnd(), 2) * 90;
            py = Math.pow(rnd(), 2) * 65;
          } else if (cornerPick < 0.9) {
            px = w - Math.pow(rnd(), 2) * 105;
            py = h - Math.pow(rnd(), 2) * 85;
          } else {
            px = rnd() * w;
            py = Math.pow(rnd(), 3) * 22;
          }
          c.fillStyle = `rgba(${hiRgb}, ${0.08 + rnd() * 0.26})`;
          c.fillRect(px, py, rnd() < 0.7 ? 1 : 1.5, rnd() < 0.7 ? 1 : 1.5);
        }
        c.restore();
      },
    };
  }

  function createSpringEffect() {
    const colors = ["#fbcfe8", "#f9a8d4", "#f472b6", "#ffe4e6"];
    return {
      id: "spring",
      label: "春 · 落樱",
      shortLabel: "春",
      icon: '<svg viewBox="0 0 20 20" fill="none"><g fill="#f9a8d4" stroke="#f472b6" stroke-width="0.7"><path d="M10 9.6C8.2 6.8 8.3 3.4 10 2.4c1.7 1 1.8 4.4 0 7.2Z"/><path d="M10.4 9.8c2-2.6 5.2-3.5 6.6-2.2-.3 1.9-3.4 3-6.6 2.2Z"/><path d="M10.2 10.3c3 .7 5 3.4 4.3 5.2-1.9.3-4.1-2.1-4.3-5.2Z"/><path d="M9.8 10.3c-.2 3.1-2.4 5.5-4.3 5.2-.7-1.8 1.3-4.5 4.3-5.2Z"/><path d="M9.6 9.8C6.4 10.6 3.3 9.5 3 7.6c1.4-1.3 4.6-.4 6.6 2.2Z"/></g><circle cx="10" cy="10" r="1.5" fill="#fdf2f8"/></svg>',
      count: 22,
      spawn(w, h, randomY) {
        const depth = rand(0.4, 1);
        return {
          x: rand(-20, w),
          y: randomY ? rand(0, Math.max(40, h - footerH - 8)) : rand(-20, -4),
          size: 3.4 + depth * 3.8,
          vy: 20 + depth * 22,
          vx: 10 + depth * 18,
          windVx: 0,
          windVy: 0,
          rot: rand(0, Math.PI * 2),
          vrot: rand(-1.6, 1.6),
          flipPhase: rand(0, Math.PI * 2),
          flipSpeed: rand(1.4, 2.8),
          swayPhase: rand(0, Math.PI * 2),
          color: pick(colors),
          alpha: 0.45 + depth * 0.4,
        };
      },
      update(p, dt, t, w, h) {
        applyWindToParticle(p, dt);
        p.y += (p.vy + p.windVy) * dt;
        p.x += (p.vx + p.windVx + Math.sin(t * 1.1 + p.swayPhase) * 12) * dt;
        p.rot += p.vrot * dt;
        const groundY = getGroundY();
        if (p.y >= groundY - 2 && p.x >= 0 && p.x <= w) {
          addSettledItem(
            {
              x: p.x,
              y: groundY - rand(0.5, 4.5),
              size: p.size * 0.85,
              rot: p.rot,
              color: p.color,
              alpha: 0.78,
            },
            70
          );
          Object.assign(p, this.spawn(w, h, false));
          return;
        }
        if (p.y > groundY + 14 || p.x > w + 24) {
          Object.assign(p, this.spawn(w, h, false));
        }
      },
      draw(c, p, t) {
        const scaleY = 0.45 + 0.55 * Math.abs(Math.cos(t * p.flipSpeed + p.flipPhase));
        c.save();
        c.translate(p.x, p.y);
        c.rotate(p.rot);
        c.scale(1, scaleY);
        c.globalAlpha = p.alpha;
        c.fillStyle = p.color;
        const s = p.size;
        c.beginPath();
        c.moveTo(0, -s);
        c.bezierCurveTo(s * 0.9, -s * 0.75, s * 0.9, s * 0.55, 0, s);
        c.bezierCurveTo(-s * 0.9, s * 0.55, -s * 0.9, -s * 0.75, 0, -s);
        c.fill();
        c.restore();
      },
      drawGround(c, w, h, t) {
        const groundY = getGroundY();
        c.save();
        for (const g of grassTufts) {
          let windBend = 0;
          const speed = Math.hypot(mouse.vx, mouse.vy);
          if (speed > 40 && mouse.y > groundY - 55) {
            const dist = Math.abs(g.x - mouse.x);
            if (dist < 85) {
              windBend = (mouse.vx / 400) * (1 - dist / 85) * 6;
            }
          }
          const sway = Math.sin(t * 1.6 + g.phase) * 1.4 + windBend;
          c.strokeStyle = g.color;
          c.lineWidth = g.w;
          c.lineCap = "round";
          c.beginPath();
          c.moveTo(g.x, groundY + 1);
          c.quadraticCurveTo(g.x + g.lean * 0.4 + sway * 0.5, groundY - g.h * 0.55, g.x + g.lean + sway, groundY - g.h);
          c.stroke();
        }

        for (let i = 0; i < settled.length; i++) {
          const s = settled[i];
          const ageAlpha = Math.max(0.2, (i + 1) / settled.length);
          c.save();
          c.translate(s.x, s.y);
          c.rotate(s.rot);
          c.scale(1, 0.55);
          c.globalAlpha = s.alpha * ageAlpha;
          c.fillStyle = s.color;
          const r = s.size;
          c.beginPath();
          c.moveTo(0, -r);
          c.bezierCurveTo(r * 0.9, -r * 0.75, r * 0.9, r * 0.55, 0, r);
          c.bezierCurveTo(-r * 0.9, r * 0.55, -r * 0.9, -r * 0.75, 0, -r);
          c.fill();
          c.restore();
        }
        c.restore();
      },
      drawEdge(c, w, h, light) {
        const rnd = seededRand(20260405);
        c.save();
        c.strokeStyle = light ? "rgba(190, 24, 93, 0.26)" : "rgba(249, 168, 212, 0.28)";
        c.lineWidth = 1.4;
        c.lineCap = "round";
        c.beginPath();
        c.moveTo(w + 4, 24);
        c.quadraticCurveTo(w - 34, 28, w - 76, 12);
        c.moveTo(w - 28, 25);
        c.quadraticCurveTo(w - 44, 46, w - 62, 54);
        c.stroke();

        const blooms = [
          [w - 24, 22, 4.8],
          [w - 48, 20, 4.0],
          [w - 72, 13, 3.4],
          [w - 58, 50, 3.8],
        ];
        for (const [bx, by, r] of blooms) {
          for (let k = 0; k < 5; k++) {
            const a = (k * Math.PI * 2) / 5 + rnd() * 0.2;
            c.fillStyle = light ? "rgba(244, 114, 182, 0.48)" : "rgba(251, 207, 232, 0.55)";
            c.beginPath();
            c.ellipse(bx + Math.cos(a) * r * 0.6, by + Math.sin(a) * r * 0.6, r * 0.52, r * 0.34, a, 0, Math.PI * 2);
            c.fill();
          }
          c.fillStyle = "rgba(253, 224, 71, 0.75)";
          c.beginPath();
          c.arc(bx, by, r * 0.22, 0, Math.PI * 2);
          c.fill();
        }
        c.restore();
      },
    };
  }

  function createSummerEffect() {
    const colors = ["#bef264", "#fde047", "#6ee7b7", "#a7f3d0"];
    return {
      id: "summer",
      label: "夏 · 流萤",
      shortLabel: "夏",
      icon: '<svg viewBox="0 0 20 20" fill="none"><circle cx="11.2" cy="8.8" r="5" fill="#bef264" opacity="0.22"/><circle cx="11.2" cy="8.8" r="2.2" fill="#bef264"/><path d="M11.2 4.3v1.6M11.2 11.7v1.6M6.7 8.8h1.6M14.1 8.8h1.6" stroke="#fde047" stroke-width="1.2" stroke-linecap="round"/><circle cx="5.5" cy="14" r="1.4" fill="#6ee7b7" opacity="0.9"/><circle cx="15.2" cy="14.6" r="1" fill="#fde047" opacity="0.8"/></svg>',
      count: 20,
      spawn(w, h, randomY) {
        return {
          x: rand(12, Math.max(24, w - 12)),
          y: randomY ? rand(16, Math.max(40, h - footerH - 8)) : Math.max(40, h - footerH) + rand(4, 18),
          r: rand(1.6, 3.2),
          vy: -rand(10, 24),
          vx: rand(-8, 8),
          windVx: 0,
          windVy: 0,
          swayAmp: rand(10, 24),
          swayFreq: rand(0.6, 1.3),
          pulseFreq: rand(1.4, 3.0),
          phase: rand(0, Math.PI * 2),
          color: pick(colors),
        };
      },
      update(p, dt, t, w, h) {
        applyWindToParticle(p, dt);
        p.y += (p.vy + p.windVy) * dt;
        p.x += (p.vx + p.windVx + Math.sin(t * p.swayFreq + p.phase) * p.swayAmp) * dt;
        if (p.y < -16) {
          p.y = getGroundY() + 8;
          p.x = rand(12, Math.max(24, w - 12));
        }
        if (p.x < 6) p.x = w - 6;
        if (p.x > w - 6) p.x = 6;
      },
      draw(c, p, t) {
        const pulse = 0.28 + 0.72 * (0.5 + 0.5 * Math.sin(t * p.pulseFreq + p.phase));
        c.save();
        c.globalAlpha = pulse * 0.85;
        c.shadowColor = p.color;
        c.shadowBlur = 10 + p.r * 2.5;
        c.fillStyle = p.color;
        c.beginPath();
        c.arc(p.x, p.y, p.r, 0, Math.PI * 2);
        c.fill();
        c.restore();
      },
      drawGround(c, w, h, t) {
        const groundY = getGroundY();
        const light = document.body.classList.contains("theme-light");
        c.save();
        c.beginPath();
        c.moveTo(0, groundY + 1);
        const step = 6;
        for (let x = 0; x <= w; x += step) {
          const nx = x / Math.max(1, w);
          const dist = Math.abs(nx - waveCenter);
          const ripple = waveEnergy * Math.exp(-dist * 7) * Math.sin(x * 0.14 - t * 9) * 3.8;
          const baseWave = Math.sin(x * 0.045 + t * 1.9) * 1.8 + Math.cos(x * 0.08 - t * 1.3) * 1.0;
          const y = groundY - 3 - baseWave - ripple;
          c.lineTo(x, y);
        }
        c.lineTo(w, groundY + 1);
        c.closePath();
        c.fillStyle = light ? "rgba(56, 189, 248, 0.24)" : "rgba(56, 189, 248, 0.22)";
        c.fill();

        c.beginPath();
        for (let x = 0; x <= w; x += step) {
          const nx = x / Math.max(1, w);
          const dist = Math.abs(nx - waveCenter);
          const ripple = waveEnergy * Math.exp(-dist * 7) * Math.sin(x * 0.14 - t * 9) * 3.8;
          const baseWave = Math.sin(x * 0.045 + t * 1.9) * 1.8 + Math.cos(x * 0.08 - t * 1.3) * 1.0;
          const y = groundY - 3 - baseWave - ripple;
          if (x === 0) c.moveTo(x, y);
          else c.lineTo(x, y);
        }
        c.strokeStyle = light ? "rgba(14, 165, 233, 0.65)" : "rgba(125, 211, 252, 0.65)";
        c.lineWidth = 1.1;
        c.stroke();
        c.restore();
      },
      drawEdge(c, w, h, light) {
        c.save();
        const rings = [
          [w - 26, 26, 18],
          [w - 26, 26, 30],
          [28, h - 46, 16],
          [28, h - 46, 26],
        ];
        for (const [rx, ry, rr] of rings) {
          c.strokeStyle = light ? "rgba(14, 165, 233, 0.22)" : "rgba(125, 211, 252, 0.2)";
          c.lineWidth = 1;
          c.beginPath();
          c.arc(rx, ry, rr, 0, Math.PI * 2);
          c.stroke();
        }
        const dews = [
          [w - 18, 18, 2.6],
          [w - 38, 12, 1.8],
          [w - 14, 42, 1.5],
          [20, h - 52, 2.2],
        ];
        for (const [dx, dy, dr] of dews) {
          c.fillStyle = light ? "rgba(56, 189, 248, 0.45)" : "rgba(186, 230, 253, 0.5)";
          c.beginPath();
          c.arc(dx, dy, dr, 0, Math.PI * 2);
          c.fill();
        }
        c.restore();
      },
    };
  }

  function createAutumnEffect() {
    const colors = ["#fb923c", "#f59e0b", "#ef4444", "#eab308", "#ea580c"];
    return {
      id: "autumn",
      label: "秋 · 落叶",
      shortLabel: "秋",
      icon: '<svg viewBox="0 0 20 20" fill="none"><path d="M10 2.4 11.5 6l3.2-1.4-1.2 3.4 3.4 1.2-2.8 2.2 1.1 2-3.4-.3-.9 2.3v2.4H9.1v-2.4l-.9-2.3-3.4.3 1.1-2L3.1 9.2l3.4-1.2-1.2-3.4L8.5 6 10 2.4Z" fill="#fb923c" stroke="#f59e0b" stroke-width="0.7" stroke-linejoin="round"/><path d="M10 6.5v8.2" stroke="#fff7ed" stroke-width="0.9" stroke-linecap="round" opacity="0.65"/></svg>',
      count: 18,
      spawn(w, h, randomY) {
        const depth = rand(0.4, 1);
        return {
          x: rand(0, w),
          y: randomY ? rand(0, Math.max(40, h - footerH - 8)) : rand(-20, -4),
          size: 4.5 + depth * 4.5,
          vy: 22 + depth * 26,
          vx: rand(-10, 14),
          windVx: 0,
          windVy: 0,
          rot: rand(0, Math.PI * 2),
          vrot: rand(-1.9, 1.9),
          swayAmp: rand(12, 26),
          swayFreq: rand(0.8, 1.5),
          phase: rand(0, Math.PI * 2),
          color: pick(colors),
          alpha: 0.52 + depth * 0.38,
        };
      },
      update(p, dt, t, w, h) {
        applyWindToParticle(p, dt);
        p.y += (p.vy + p.windVy) * dt;
        p.x += (p.vx + p.windVx + Math.sin(t * p.swayFreq + p.phase) * p.swayAmp) * dt;
        p.rot += p.vrot * dt;
        const groundY = getGroundY();
        const surfaceY = groundY - getPileAt(p.x) * 0.65;
        if (p.y >= surfaceY && p.x >= 0 && p.x <= w) {
          depositPile(p.x, 0.7, 3);
          addSettledItem(
            {
              x: p.x,
              y: Math.max(groundY - 9, surfaceY - rand(0, 2.2)),
              size: p.size * 0.88,
              rot: rand(-0.6, 0.6) + (Math.random() < 0.5 ? 1.4 : -1.4),
              color: p.color,
              alpha: 0.88,
            },
            MAX_SETTLED
          );
          Object.assign(p, this.spawn(w, h, false));
          return;
        }
        if (p.y < -28) p.y = -12;
        if (p.x < -16) p.x = w + 12;
        if (p.x > w + 16) p.x = -12;
      },
      draw(c, p) {
        c.save();
        c.translate(p.x, p.y);
        c.rotate(p.rot);
        c.globalAlpha = p.alpha;
        c.fillStyle = p.color;
        const s = p.size;
        c.beginPath();
        c.moveTo(0, -s);
        c.quadraticCurveTo(s * 0.85, -s * 0.15, 0, s);
        c.quadraticCurveTo(-s * 0.85, -s * 0.15, 0, -s);
        c.fill();
        c.strokeStyle = "rgba(255, 255, 255, 0.25)";
        c.lineWidth = 0.7;
        c.beginPath();
        c.moveTo(0, -s * 0.7);
        c.lineTo(0, s * 0.75);
        c.stroke();
        c.restore();
      },
      drawGround(c) {
        if (!settled.length) return;
        c.save();
        for (let i = 0; i < settled.length; i++) {
          const s = settled[i];
          const ageAlpha = Math.max(0.25, (i + 1) / settled.length);
          c.save();
          c.translate(s.x, s.y);
          c.rotate(s.rot);
          c.globalAlpha = s.alpha * ageAlpha;
          c.fillStyle = s.color;
          const r = s.size;
          c.beginPath();
          c.moveTo(0, -r);
          c.quadraticCurveTo(r * 0.85, -r * 0.15, 0, r);
          c.quadraticCurveTo(-r * 0.85, -r * 0.15, 0, -r);
          c.fill();
          c.restore();
        }
        c.restore();
      },
      drawEdge(c, w, h, light) {
        c.save();
        c.strokeStyle = light ? "rgba(180, 83, 9, 0.28)" : "rgba(251, 146, 60, 0.28)";
        c.lineWidth = 1.4;
        c.lineCap = "round";
        c.beginPath();
        c.moveTo(w + 4, 22);
        c.quadraticCurveTo(w - 32, 24, w - 68, 10);
        c.moveTo(w - 26, 22);
        c.quadraticCurveTo(w - 40, 42, w - 54, 48);
        c.stroke();

        const leaves = [
          [w - 22, 26, 5.2, 0.4, "rgba(251, 146, 60, 0.55)"],
          [w - 46, 18, 4.6, -0.5, "rgba(245, 158, 11, 0.55)"],
          [w - 54, 48, 4.8, 0.7, "rgba(239, 68, 68, 0.48)"],
          [w - 68, 11, 4.0, -0.2, "rgba(234, 179, 8, 0.55)"],
        ];
        for (const [lx, ly, ls, rot, col] of leaves) {
          c.save();
          c.translate(lx, ly);
          c.rotate(rot);
          c.fillStyle = col;
          c.beginPath();
          c.moveTo(0, -ls);
          c.quadraticCurveTo(ls * 0.85, -ls * 0.15, 0, ls);
          c.quadraticCurveTo(-ls * 0.85, -ls * 0.15, 0, -ls);
          c.fill();
          c.restore();
        }
        c.restore();
      },
    };
  }

  function perimeterPoint(u, w, h, r) {
    const x0 = 1;
    const y0 = 1;
    const rw = Math.max(8, w - 2);
    const rh = Math.max(8, h - 2);
    const rad = Math.max(2, Math.min(r, rw * 0.45, rh * 0.45));
    const sw = Math.max(0, rw - rad * 2);
    const sh = Math.max(0, rh - rad * 2);
    const arc = Math.PI * 0.5 * rad;
    const total = sw * 2 + sh * 2 + arc * 4;
    let d = (((u % 1) + 1) % 1) * total;

    if (d < sw) {
      return { x: x0 + rad + d, y: y0, nx: 0, ny: 1 };
    }
    d -= sw;
    if (d < arc) {
      const a = -Math.PI * 0.5 + d / rad;
      return {
        x: x0 + rw - rad + Math.cos(a) * rad,
        y: y0 + rad + Math.sin(a) * rad,
        nx: -Math.cos(a),
        ny: -Math.sin(a),
      };
    }
    d -= arc;
    if (d < sh) {
      return { x: x0 + rw, y: y0 + rad + d, nx: -1, ny: 0 };
    }
    d -= sh;
    if (d < arc) {
      const a = d / rad;
      return {
        x: x0 + rw - rad + Math.cos(a) * rad,
        y: y0 + rh - rad + Math.sin(a) * rad,
        nx: -Math.cos(a),
        ny: -Math.sin(a),
      };
    }
    d -= arc;
    if (d < sw) {
      return { x: x0 + rw - rad - d, y: y0 + rh, nx: 0, ny: -1 };
    }
    d -= sw;
    if (d < arc) {
      const a = Math.PI * 0.5 + d / rad;
      return {
        x: x0 + rad + Math.cos(a) * rad,
        y: y0 + rh - rad + Math.sin(a) * rad,
        nx: -Math.cos(a),
        ny: -Math.sin(a),
      };
    }
    d -= arc;
    if (d < sh) {
      return { x: x0, y: y0 + rh - rad - d, nx: 1, ny: 0 };
    }
    d -= sh;
    const a = Math.PI + d / rad;
    return {
      x: x0 + rad + Math.cos(a) * rad,
      y: y0 + rad + Math.sin(a) * rad,
      nx: -Math.cos(a),
      ny: -Math.sin(a),
    };
  }

  function drawStarFlare(c, x, y, size, alpha, tintRgb) {
    if (alpha <= 0.01 || size <= 0.5) return;
    c.save();
    c.translate(x, y);
    const halo = c.createRadialGradient(0, 0, 0, 0, 0, size * 1.15);
    halo.addColorStop(0, `rgba(255, 255, 255, ${(0.9 * alpha).toFixed(3)})`);
    halo.addColorStop(0.24, `rgba(${tintRgb}, ${(0.52 * alpha).toFixed(3)})`);
    halo.addColorStop(1, `rgba(${tintRgb}, 0)`);
    c.fillStyle = halo;
    c.beginPath();
    c.arc(0, 0, size * 1.15, 0, Math.PI * 2);
    c.fill();

    const beamX = c.createLinearGradient(-size * 1.6, 0, size * 1.6, 0);
    beamX.addColorStop(0, "rgba(255, 255, 255, 0)");
    beamX.addColorStop(0.45, `rgba(${tintRgb}, ${(0.55 * alpha).toFixed(3)})`);
    beamX.addColorStop(0.5, `rgba(255, 255, 255, ${(0.95 * alpha).toFixed(3)})`);
    beamX.addColorStop(0.55, `rgba(${tintRgb}, ${(0.55 * alpha).toFixed(3)})`);
    beamX.addColorStop(1, "rgba(255, 255, 255, 0)");
    c.fillStyle = beamX;
    c.beginPath();
    c.ellipse(0, 0, size * 1.6, Math.max(0.7, size * 0.085), 0, 0, Math.PI * 2);
    c.fill();

    const beamY = c.createLinearGradient(0, -size * 1.1, 0, size * 1.1);
    beamY.addColorStop(0, "rgba(255, 255, 255, 0)");
    beamY.addColorStop(0.5, `rgba(255, 255, 255, ${(0.88 * alpha).toFixed(3)})`);
    beamY.addColorStop(1, "rgba(255, 255, 255, 0)");
    c.fillStyle = beamY;
    c.beginPath();
    c.ellipse(0, 0, Math.max(0.7, size * 0.08), size * 1.1, 0, 0, Math.PI * 2);
    c.fill();
    c.restore();
  }

  function createShadowGlowEffect() {
    const motesColors = ["253, 164, 175", "192, 132, 252", "96, 165, 250", "248, 250, 252"];
    const spawnOnPerimeter = (w, h) => {
      const u = Math.random();
      const pt = perimeterPoint(u, w, h, 14);
      const speed = rand(4, 12);
      return {
        x: pt.x + pt.nx * rand(2, 14),
        y: pt.y + pt.ny * rand(2, 14),
        vx: pt.nx * speed + rand(-4, 4),
        vy: pt.ny * speed + rand(-4, 4),
        windVx: 0,
        windVy: 0,
        size: rand(0.9, 2.0),
        phase: rand(0, Math.PI * 2),
        twinkleFreq: rand(1.6, 3.4),
        alpha: rand(0.35, 0.85),
        life: 0,
        maxLife: rand(2.2, 4.4),
        rgb: pick(motesColors),
      };
    };

    return {
      id: "shadow",
      label: "暗影流光",
      shortLabel: "流光",
      icon: '<svg viewBox="0 0 20 20" fill="none"><defs><linearGradient id="dp-sg-ring" x1="2" y1="3" x2="18" y2="17" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#fda4af"/><stop offset="50%" stop-color="#c084fc"/><stop offset="100%" stop-color="#60a5fa"/></linearGradient></defs><circle cx="10" cy="10" r="6.4" stroke="url(#dp-sg-ring)" stroke-width="1.7"/><path d="M14.2 3.2v3.6M12.4 5h3.6" stroke="#fff" stroke-width="1.35" stroke-linecap="round"/></svg>',
      count: 14,
      spawn(w, h) {
        return spawnOnPerimeter(w, h);
      },
      update(p, dt, _t, w, h) {
        p.life += dt;
        applyWindToParticle(p, dt);
        p.x += (p.vx + p.windVx) * dt;
        p.y += (p.vy + p.windVy) * dt;
        if (p.life >= p.maxLife || p.x < -12 || p.x > w + 12 || p.y < -12 || p.y > h + 12) {
          Object.assign(p, spawnOnPerimeter(w, h));
        }
      },
      draw(c, p, t) {
        const lifeNorm = Math.max(0, Math.min(1, p.life / Math.max(0.1, p.maxLife)));
        const env = Math.sin(lifeNorm * Math.PI);
        const pulse = 0.6 + 0.4 * Math.sin(t * p.twinkleFreq + p.phase);
        const a = p.alpha * env * pulse;
        if (a <= 0.02) return;
        c.save();
        c.fillStyle = `rgba(${p.rgb}, ${a.toFixed(3)})`;
        c.beginPath();
        c.arc(p.x, p.y, p.size, 0, Math.PI * 2);
        c.fill();
        if (p.size > 1.55 && a > 0.45) {
          drawStarFlare(c, p.x, p.y, p.size * 3.4, a * 0.72, p.rgb);
        }
        c.restore();
      },
      drawEdge(c, w, h, light) {
        c.save();
        const op = light ? 0.24 : 0.34;
        const arcGrad = c.createLinearGradient(w * 0.32, 0, w, h * 0.26);
        arcGrad.addColorStop(0, "rgba(253, 164, 175, 0)");
        arcGrad.addColorStop(0.35, `rgba(253, 164, 175, ${op})`);
        arcGrad.addColorStop(0.68, `rgba(192, 132, 252, ${op})`);
        arcGrad.addColorStop(1, "rgba(96, 165, 250, 0)");
        c.strokeStyle = arcGrad;
        c.lineWidth = 1.25;
        c.beginPath();
        c.moveTo(w * 0.36, 1.5);
        c.quadraticCurveTo(w * 0.78, 12, w - 10, h * 0.22);
        c.stroke();

        const corners = [
          [w - 28, 18, 72, "253, 164, 175"],
          [16, h * 0.44, 80, "192, 132, 252"],
          [w - 22, h - 42, 76, "96, 165, 250"],
        ];
        for (const [cx, cy, rad, rgb] of corners) {
          const g = c.createRadialGradient(cx, cy, 0, cx, cy, rad);
          g.addColorStop(0, `rgba(${rgb}, ${(light ? 0.1 : 0.14).toFixed(3)})`);
          g.addColorStop(1, `rgba(${rgb}, 0)`);
          c.fillStyle = g;
          c.beginPath();
          c.arc(cx, cy, rad, 0, Math.PI * 2);
          c.fill();
        }
        c.restore();
      },
      drawGround(c, w, h, t) {
        if (w < 40 || h < 40) return;
        c.save();
        const isLight = document.body.classList.contains("theme-light");
        const isLiquid = document.body.classList.contains("glass-liquid");
        const rad = isLiquid ? 20 : 14;
        const streamColors = [
          [96, 165, 250],
          [192, 132, 252],
          [253, 164, 175],
          [255, 255, 255],
        ];
        const segs = 22;
        const tailSpan = 0.17;
        const heads = [(t * 0.085) % 1, (t * 0.085 + 0.52) % 1];

        for (let hi = 0; hi < heads.length; hi++) {
          const headU = heads[hi];
          let prev = perimeterPoint(headU - tailSpan, w, h, rad);
          for (let s = 1; s <= segs; s++) {
            const frac = s / segs;
            const cur = perimeterPoint(headU - tailSpan * (1 - frac), w, h, rad);
            const cPos = frac * (streamColors.length - 1);
            const ci = Math.min(streamColors.length - 2, Math.floor(cPos));
            const cf = cPos - ci;
            const rCol = Math.round(streamColors[ci][0] + (streamColors[ci + 1][0] - streamColors[ci][0]) * cf);
            const gCol = Math.round(streamColors[ci][1] + (streamColors[ci + 1][1] - streamColors[ci][1]) * cf);
            const bCol = Math.round(streamColors[ci][2] + (streamColors[ci + 1][2] - streamColors[ci][2]) * cf);
            const alpha = Math.pow(frac, 1.55) * (isLight ? 0.68 : 0.85);

            c.strokeStyle = `rgba(${rCol}, ${gCol}, ${bCol}, ${alpha.toFixed(3)})`;
            c.lineWidth = 0.9 + frac * 1.25;
            c.lineCap = "round";
            c.beginPath();
            c.moveTo(prev.x, prev.y);
            c.lineTo(cur.x, cur.y);
            c.stroke();
            prev = cur;
          }
          drawStarFlare(
            c,
            prev.x,
            prev.y,
            9.5,
            isLight ? 0.65 : 0.88,
            hi === 0 ? "253, 164, 175" : "192, 132, 252"
          );
        }

        const fy = Math.max(40, h - footerH);
        const fxCenter = w * (0.2 + 0.6 * (0.5 + 0.5 * Math.sin(t * 0.55)));
        const fGrad = c.createLinearGradient(fxCenter - 58, fy, fxCenter + 58, fy);
        fGrad.addColorStop(0, "rgba(96, 165, 250, 0)");
        fGrad.addColorStop(0.35, "rgba(192, 132, 252, 0.55)");
        fGrad.addColorStop(0.5, "rgba(255, 255, 255, 0.92)");
        fGrad.addColorStop(0.65, "rgba(253, 164, 175, 0.55)");
        fGrad.addColorStop(1, "rgba(253, 164, 175, 0)");
        c.strokeStyle = fGrad;
        c.lineWidth = 1.2;
        c.beginPath();
        c.moveTo(Math.max(8, fxCenter - 58), fy);
        c.lineTo(Math.min(w - 8, fxCenter + 58), fy);
        c.stroke();
        drawStarFlare(c, fxCenter, fy, 7.5, isLight ? 0.5 : 0.78, "192, 132, 252");

        const beacons = [
          [w * 0.84, 3, "253, 164, 175", 0],
          [3, h * 0.42, "192, 132, 252", 2.1],
          [w - 3, h * 0.68, "96, 165, 250", 4.2],
        ];
        for (const [bx, by, rgb, ph] of beacons) {
          const near = Math.max(0, 1 - Math.hypot(mouse.x - bx, mouse.y - by) / 140);
          const breath = 0.25 + 0.25 * Math.sin(t * 1.4 + ph) + near * 0.45;
          drawStarFlare(c, bx, by, 7 + near * 4, Math.min(0.92, breath), rgb);
        }
        c.restore();
      },
    };
  }

  function register(def) {
    if (!def || !def.id) return;
    REGISTRY.set(def.id, def);
  }

  register({
    id: "none",
    label: "无特效",
    shortLabel: "无",
    icon: '<svg viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><circle cx="10" cy="10" r="6.2"/><path d="m5.6 14.4 8.8-8.8"/></svg>',
  });
  register(createSpringEffect());
  register(createSummerEffect());
  register(createAutumnEffect());
  register(createWinterEffect());
  register(createShadowGlowEffect());

  function initGroundState() {
    const bins = Math.max(1, Math.ceil(width / BIN_W));
    pile = new Float32Array(bins);
    settled = [];
    waveEnergy = 0;

    if (activeId === "winter") {
      for (let i = 0; i < bins; i++) {
        const x = i * BIN_W;
        pile[i] = Math.max(0, 1.5 + Math.sin(x * 0.045) * 1.1 + Math.cos(x * 0.11) * 0.6);
      }
    } else if (activeId === "spring") {
      const grassColors = ["rgba(74, 222, 128, 0.72)", "rgba(34, 197, 94, 0.65)", "rgba(134, 239, 172, 0.72)"];
      const tuftCount = Math.max(18, Math.floor(width / 10));
      grassTufts = Array.from({ length: tuftCount }, (_, i) => ({
        x: ((i + Math.random() * 0.8) / tuftCount) * width,
        h: rand(4.5, 10.5),
        lean: rand(-3.5, 3.5),
        w: rand(0.9, 1.4),
        phase: rand(0, Math.PI * 2),
        color: pick(grassColors),
      }));
    } else {
      grassTufts = [];
    }
  }

  function ensureCanvas() {
    if (canvas && canvas.isConnected && edgeCanvas && edgeCanvas.isConnected) return canvas;
    const shell = document.getElementById("panel-shell");
    if (!shell) return null;
    edgeCanvas = document.getElementById("theme-fx-edge");
    if (!edgeCanvas) {
      edgeCanvas = document.createElement("canvas");
      edgeCanvas.id = "theme-fx-edge";
      edgeCanvas.className = "theme-fx-edge";
      edgeCanvas.setAttribute("aria-hidden", "true");
      shell.appendChild(edgeCanvas);
    }
    edgeCtx = edgeCanvas.getContext("2d");
    canvas = document.getElementById("theme-fx-canvas");
    if (!canvas) {
      canvas = document.createElement("canvas");
      canvas.id = "theme-fx-canvas";
      canvas.className = "theme-fx-canvas";
      canvas.setAttribute("aria-hidden", "true");
      shell.appendChild(canvas);
    }
    ctx = canvas.getContext("2d");
    syncCanvasSize(false);
    if (!resizeObserver && typeof ResizeObserver === "function") {
      resizeObserver = new ResizeObserver(() => syncCanvasSize(true));
      resizeObserver.observe(shell);
    }
    return canvas;
  }

  function renderEdgeOverlay() {
    if (!edgeCtx || !width || !height) return;
    edgeCtx.clearRect(0, 0, width, height);
    const def = REGISTRY.get(activeId);
    if (!def || typeof def.drawEdge !== "function") return;
    const isLight = document.body.classList.contains("theme-light");
    def.drawEdge(edgeCtx, width, height, isLight);
  }

  function syncCanvasSize(allowStartLoop = true) {
    const shell = document.getElementById("panel-shell");
    if (!shell || !canvas || !ctx) return;
    const nextW = Math.round(shell.offsetWidth || 0);
    const nextH = Math.round(shell.offsetHeight || 0);
    if (nextW < 10 || nextH < 10) {
      width = 0;
      height = 0;
      return;
    }
    const prevW = width;
    const prevH = height;
    const footer = shell.querySelector(".panel-footer");
    footerH = footer ? Math.max(24, Math.round(footer.offsetHeight || 38)) : 38;
    const dpr = Math.min(1.5, window.devicePixelRatio || 1);
    const targetW = Math.round(nextW * dpr);
    const targetH = Math.round(nextH * dpr);
    if (
      nextW === width &&
      nextH === height &&
      canvas.width === targetW &&
      canvas.height === targetH
    ) {
      return;
    }
    width = nextW;
    height = nextH;
    canvas.width = targetW;
    canvas.height = targetH;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    if (edgeCanvas && edgeCtx) {
      edgeCanvas.width = targetW;
      edgeCanvas.height = targetH;
      edgeCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
      renderEdgeOverlay();
    }
    if (
      allowStartLoop !== false &&
      !document.body.classList.contains("is-morphing") &&
      activeId !== "none" &&
      (prevW < 10 || prevH < 10 || Math.abs(prevW - width) > 40 || Math.abs(prevH - height) > 40)
    ) {
      initGroundState();
      rebuildParticles();
      syncLoop();
    }
  }

  function shouldAnimate() {
    const def = REGISTRY.get(activeId);
    if (!def || !def.draw) return false;
    if (width < 10 || height < 10) return false;
    if (document.hidden) return false;
    if (document.body.classList.contains("fx-paused")) return false;
    if (document.body.classList.contains("is-morphing")) return false;
    if (!document.body.classList.contains("is-expanded")) return false;
    if (window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      return false;
    }
    return true;
  }

  function stopLoop(clear) {
    if (rafId) {
      cancelAnimationFrame(rafId);
      rafId = 0;
    }
    lastTime = 0;
    lastDrawTime = 0;
    if (clear && ctx) {
      ctx.clearRect(0, 0, width, height);
    }
  }

  function rebuildParticles() {
    const def = REGISTRY.get(activeId);
    if (!def || !def.spawn) {
      particles = [];
      return;
    }
    ensureCanvas();
    if (width < 10 || height < 10) {
      particles = [];
      return;
    }
    const count = def.count || 24;
    particles = Array.from({ length: count }, (_, i) => {
      const p = def.spawn(width, height, false);
      p.x = ((i + 0.15 + Math.random() * 0.7) / count) * width;
      p._delay = (i / count) * 2.2 + Math.random() * 0.35;
      p._fade = 0;
      return p;
    });
  }

  function tick(now) {
    if (!shouldAnimate()) {
      stopLoop(false);
      return;
    }
    const def = REGISTRY.get(activeId);
    if (!def || !ctx) {
      stopLoop(true);
      return;
    }

    // 自适应帧率：鼠标交互时 60fps；聚焦常态 24fps；失焦背景态 12fps，大幅降低透明窗口 GPU 合成开销
    const interacting =
      (mouse.lastAt > 0 && now - mouse.lastAt < 1800) ||
      waveEnergy > 0.04 ||
      Math.abs(mouse.vx) > 20 ||
      Math.abs(mouse.vy) > 20;
    const minInterval = interacting ? 0 : windowFocused ? 42 : 84;
    if (lastDrawTime > 0 && now - lastDrawTime < minInterval) {
      rafId = requestAnimationFrame(tick);
      return;
    }
    lastDrawTime = now;

    if (!lastTime) lastTime = now;
    const dt = Math.min(0.085, (now - lastTime) / 1000);
    lastTime = now;
    const t = now / 1000;

    mouse.vx *= Math.exp(-dt * 8);
    mouse.vy *= Math.exp(-dt * 8);
    waveEnergy *= Math.exp(-dt * 2.4);

    if (def.id === "winter" || def.id === "autumn") {
      stepPileDiffusion(dt);
    }
    blowGroundNearCursor(def, getGroundY());

    ctx.clearRect(0, 0, width, height);
    if (typeof def.drawGround === "function") {
      def.drawGround(ctx, width, height, t);
    }
    for (let i = 0; i < particles.length; i++) {
      const p = particles[i];
      if (p._delay > 0) {
        p._delay -= dt;
        continue;
      }
      p._fade = Math.min(1, (p._fade ?? 1) + dt / 0.45);
      def.update(p, dt, t, width, height);
      if (p._fade < 1) {
        ctx.save();
        ctx.globalAlpha *= p._fade;
        def.draw(ctx, p, t);
        ctx.restore();
      } else {
        def.draw(ctx, p, t);
      }
    }
    rafId = requestAnimationFrame(tick);
  }

  function prepareForExpand() {
    if (activeId === "none") return;
    ensureCanvas();
    syncCanvasSize(false);
    particles = [];
    initGroundState();
    stopLoop(true);
  }

  function syncLoop() {
    if (shouldAnimate()) {
      ensureCanvas();
      if (!particles.length) rebuildParticles();
      if (!rafId) {
        lastTime = 0;
        rafId = requestAnimationFrame(tick);
      }
    } else {
      if (!document.body.classList.contains("is-expanded") && !document.body.classList.contains("is-morphing")) {
        particles = [];
        stopLoop(true);
      } else {
        stopLoop(activeId === "none");
      }
    }
  }

  function applyEffectClass(id) {
    const body = document.body;
    for (const cls of Array.from(body.classList)) {
      if (cls.startsWith("effect-")) {
        body.classList.remove(cls);
      }
    }
    body.classList.add(`effect-${id}`);
    body.dataset.themeEffect = id;
  }

  function setEffect(id) {
    const next = REGISTRY.has(id) ? id : "none";
    const changed = next !== activeId;
    activeId = next;
    applyEffectClass(next);
    if (next === "none") {
      particles = [];
      settled = [];
      pile = new Float32Array(0);
      stopLoop(true);
      renderEdgeOverlay();
      return next;
    }
    ensureCanvas();
    renderEdgeOverlay();
    if (changed || !particles.length) {
      initGroundState();
      rebuildParticles();
    }
    syncLoop();
    return next;
  }

  document.addEventListener("pointermove", (e) => {
    if (activeId === "none" || !shouldAnimate()) return;
    const shell = document.getElementById("panel-shell");
    if (!shell) return;
    const rect = shell.getBoundingClientRect();
    const x = e.clientX - rect.left;
    const y = e.clientY - rect.top;
    const now = performance.now();
    if (mouse.lastAt > 0 && now - mouse.lastAt < 120) {
      const dt = Math.max(0.004, (now - mouse.lastAt) / 1000);
      const vx = Math.max(-1200, Math.min(1200, (x - mouse.lastX) / dt));
      const vy = Math.max(-1200, Math.min(1200, (y - mouse.lastY) / dt));
      mouse.vx = mouse.vx * 0.45 + vx * 0.55;
      mouse.vy = mouse.vy * 0.45 + vy * 0.55;
    }
    mouse.x = x;
    mouse.y = y;
    mouse.lastX = x;
    mouse.lastY = y;
    mouse.lastAt = now;
  });

  document.addEventListener("visibilitychange", syncLoop);
  window.addEventListener("focus", () => {
    windowFocused = true;
    lastDrawTime = 0;
  });
  window.addEventListener("blur", () => {
    windowFocused = false;
  });

  window.DockEffects = {
    register,
    list: () =>
      Array.from(REGISTRY.values()).map(({ id, label, shortLabel, icon }) => ({
        id,
        label,
        shortLabel,
        icon: icon || "",
      })),
    get: () => activeId,
    setEffect,
    prepareForExpand,
    sync: syncLoop,
  };
})();
