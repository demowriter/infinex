(function () {
  // Minimal ISO/IEC 18004 QR Code (Versions 1-4, Byte Mode, ECC Level L) -> SVG
  const VERSIONS = [
    { ver: 1, size: 21, dataBytes: 19, ecBytes: 7, align: [] },
    { ver: 2, size: 25, dataBytes: 34, ecBytes: 10, align: [6, 18] },
    { ver: 3, size: 29, dataBytes: 55, ecBytes: 15, align: [6, 22] },
    { ver: 4, size: 33, dataBytes: 80, ecBytes: 20, align: [6, 26] },
  ];

  const EXP = new Uint8Array(512);
  const LOG = new Uint8Array(256);
  {
    let x = 1;
    for (let i = 0; i < 255; i++) {
      EXP[i] = x;
      LOG[x] = i;
      x <<= 1;
      if (x & 0x100) x ^= 0x11d;
    }
    for (let i = 255; i < 512; i++) EXP[i] = EXP[i - 255];
  }

  function gfMul(a, b) {
    return a === 0 || b === 0 ? 0 : EXP[LOG[a] + LOG[b]];
  }

  function rsGenerator(deg) {
    let poly = [1];
    for (let i = 0; i < deg; i++) {
      const next = new Array(poly.length + 1).fill(0);
      const factor = EXP[i];
      for (let j = 0; j < poly.length; j++) {
        next[j] ^= poly[j];
        next[j + 1] ^= gfMul(poly[j], factor);
      }
      poly = next;
    }
    return poly;
  }

  function rsEncode(data, ecLen) {
    const gen = rsGenerator(ecLen);
    const res = new Uint8Array(data.length + ecLen);
    res.set(data);
    for (let i = 0; i < data.length; i++) {
      const coef = res[i];
      if (coef !== 0) {
        for (let j = 0; j < gen.length; j++) {
          res[i + j] ^= gfMul(gen[j], coef);
        }
      }
    }
    return res.slice(data.length);
  }

  function encodeBits(bytes, dataBytes) {
    const bits = [];
    const push = (val, len) => {
      for (let i = len - 1; i >= 0; i--) bits.push((val >>> i) & 1);
    };
    push(0b0100, 4); // Byte mode
    push(bytes.length, 8);
    for (const b of bytes) push(b, 8);
    const maxBits = dataBytes * 8;
    const term = Math.min(4, maxBits - bits.length);
    push(0, term);
    while (bits.length % 8 !== 0) bits.push(0);
    const pads = [0xec, 0x11];
    let pi = 0;
    while (bits.length < maxBits) {
      push(pads[pi & 1], 8);
      pi++;
    }
    const out = new Uint8Array(dataBytes);
    for (let i = 0; i < dataBytes; i++) {
      let v = 0;
      for (let b = 0; b < 8; b++) v = (v << 1) | bits[i * 8 + b];
      out[i] = v;
    }
    return out;
  }

  function makeMatrix(cfg) {
    const n = cfg.size;
    const mat = Array.from({ length: n }, () => new Int8Array(n)); // 0=empty, 1=dark, -1=light
    const res = Array.from({ length: n }, () => new Uint8Array(n)); // 1=reserved

    const setMod = (r, c, dark, isRes = true) => {
      if (r < 0 || c < 0 || r >= n || c >= n) return;
      mat[r][c] = dark ? 1 : -1;
      if (isRes) res[r][c] = 1;
    };

    const drawFinder = (r0, c0) => {
      for (let dr = -1; dr <= 7; dr++) {
        for (let dc = -1; dc <= 7; dc++) {
          const r = r0 + dr;
          const c = c0 + dc;
          if (r < 0 || c < 0 || r >= n || c >= n) continue;
          const inOuter = dr >= 0 && dr <= 6 && dc >= 0 && dc <= 6;
          const dark =
            inOuter &&
            (dr === 0 ||
              dr === 6 ||
              dc === 0 ||
              dc === 6 ||
              (dr >= 2 && dr <= 4 && dc >= 2 && dc <= 4));
          setMod(r, c, dark, true);
        }
      }
    };

    drawFinder(0, 0);
    drawFinder(0, n - 7);
    drawFinder(n - 7, 0);

    for (let i = 8; i < n - 8; i++) {
      setMod(6, i, i % 2 === 0, true);
      setMod(i, 6, i % 2 === 0, true);
    }

    if (cfg.align.length >= 2) {
      const pos = cfg.align[1];
      for (let dr = -2; dr <= 2; dr++) {
        for (let dc = -2; dc <= 2; dc++) {
          const dark = Math.max(Math.abs(dr), Math.abs(dc)) !== 1;
          setMod(pos + dr, pos + dc, dark, true);
        }
      }
    }

    setMod(n - 8, 8, true, true); // Dark module

    // Reserve format areas
    for (let i = 0; i < 9; i++) {
      if (i !== 6) {
        res[8][i] = 1;
        res[i][8] = 1;
      }
    }
    for (let i = 0; i < 8; i++) {
      res[8][n - 1 - i] = 1;
      if (i < 7) res[n - 1 - i][8] = 1;
    }

    return { mat, res, n };
  }

  function formatBits(eccLevelBits, maskId) {
    const data = (eccLevelBits << 3) | maskId;
    let rem = data << 10;
    const gen = 0x537;
    for (let i = 14; i >= 10; i--) {
      if ((rem >>> i) & 1) rem ^= gen << (i - 10);
    }
    return ((data << 10) | rem) ^ 0x5412;
  }

  function applyFormat(mat, n, maskId) {
    const bits = formatBits(0b01, maskId); // Level L = 01
    for (let i = 0; i < 15; i++) {
      const dark = ((bits >>> i) & 1) === 1;
      if (i < 6) mat[i][8] = dark ? 1 : -1;
      else if (i < 8) mat[i + 1][8] = dark ? 1 : -1;
      else mat[n - 15 + i][8] = dark ? 1 : -1;

      if (i < 8) mat[8][n - 1 - i] = dark ? 1 : -1;
      else if (i < 9) mat[8][15 - i] = dark ? 1 : -1;
      else mat[8][14 - i] = dark ? 1 : -1;
    }
  }

  function toSvg(text) {
    const bytes = new TextEncoder().encode(text || "");
    const cfg = VERSIONS.find((v) => bytes.length + 2 <= v.dataBytes) || VERSIONS[VERSIONS.length - 1];
    const clipped = bytes.slice(0, cfg.dataBytes - 2);
    const data = encodeBits(clipped, cfg.dataBytes);
    const ec = rsEncode(data, cfg.ecBytes);
    const codewords = new Uint8Array(data.length + ec.length);
    codewords.set(data);
    codewords.set(ec, data.length);

    const { mat, res, n } = makeMatrix(cfg);
    let bitIdx = 0;
    const totalBits = codewords.length * 8;
    let dir = -1;
    for (let c = n - 1; c > 0; c -= 2) {
      if (c === 6) c--;
      for (let i = 0; i < n; i++) {
        const r = dir === -1 ? n - 1 - i : i;
        for (let dc = 0; dc < 2; dc++) {
          const cc = c - dc;
          if (res[r][cc]) continue;
          let dark = false;
          if (bitIdx < totalBits) {
            const cw = codewords[bitIdx >> 3];
            dark = ((cw >>> (7 - (bitIdx & 7))) & 1) === 1;
            bitIdx++;
          }
          if ((r + cc) % 2 === 0) dark = !dark; // Mask 0
          mat[r][cc] = dark ? 1 : -1;
        }
      }
      dir = -dir;
    }
    applyFormat(mat, n, 0);

    const quiet = 2;
    const dim = n + quiet * 2;
    let rects = "";
    for (let r = 0; r < n; r++) {
      for (let c = 0; c < n; c++) {
        if (mat[r][c] === 1) {
          rects += `<rect x="${c + quiet}" y="${r + quiet}" width="1" height="1"/>`;
        }
      }
    }
    return `<svg viewBox="0 0 ${dim} ${dim}" xmlns="http://www.w3.org/2000/svg" shape-rendering="crispEdges"><rect width="${dim}" height="${dim}" fill="#ffffff"/><g fill="#0b0b0c">${rects}</g></svg>`;
  }

  window.DockQR = { toSvg };
})();
