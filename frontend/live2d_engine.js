(() => {
  const PARAM_DEFINITIONS = [
    { id: "ParamAngleX", labelZh: "左右转 (X)", group: "head", min: -30, max: 30, defaultValue: 0 },
    { id: "ParamAngleY", labelZh: "上下抬 (Y)", group: "head", min: -30, max: 30, defaultValue: 0 },
    { id: "ParamAngleZ", labelZh: "倾斜 (Z)", group: "head", min: -30, max: 30, defaultValue: 0 },
    { id: "ParamEyeLOpen", labelZh: "左眼开合", group: "eyes", min: 0, max: 1.25, defaultValue: 1 },
    { id: "ParamEyeROpen", labelZh: "右眼开合", group: "eyes", min: 0, max: 1.25, defaultValue: 1 },
    { id: "ParamEyeLSmile", labelZh: "左眼微笑", group: "eyes", min: 0, max: 1, defaultValue: 0 },
    { id: "ParamEyeRSmile", labelZh: "右眼微笑", group: "eyes", min: 0, max: 1, defaultValue: 0 },
    { id: "ParamEyeBallX", labelZh: "视线水平", group: "eyes", min: -1, max: 1, defaultValue: 0 },
    { id: "ParamEyeBallY", labelZh: "视线垂直", group: "eyes", min: -1, max: 1, defaultValue: 0 },
    { id: "ParamEyeStarry", labelZh: "星星眼", group: "eyes", min: 0, max: 1, defaultValue: 0 },
    { id: "ParamBrowLY", labelZh: "左眉高低", group: "brows", min: -1, max: 1, defaultValue: 0 },
    { id: "ParamBrowRY", labelZh: "右眉高低", group: "brows", min: -1, max: 1, defaultValue: 0 },
    { id: "ParamBrowLAngle", labelZh: "左眉倾角", group: "brows", min: -1, max: 1, defaultValue: 0 },
    { id: "ParamBrowRAngle", labelZh: "右眉倾角", group: "brows", min: -1, max: 1, defaultValue: 0 },
    { id: "ParamBrowLForm", labelZh: "左眉弯曲", group: "brows", min: -1, max: 1, defaultValue: 0 },
    { id: "ParamBrowRForm", labelZh: "右眉弯曲", group: "brows", min: -1, max: 1, defaultValue: 0 },
    { id: "ParamMouthOpenY", labelZh: "张口幅度", group: "mouth", min: 0, max: 1, defaultValue: 0 },
    { id: "ParamMouthForm", labelZh: "嘴角弧度", group: "mouth", min: -1, max: 1, defaultValue: 0.12 },
    { id: "ParamMouthFunnel", labelZh: "圆唇 (O)", group: "mouth", min: 0, max: 1, defaultValue: 0 },
    { id: "ParamMouthPucker", labelZh: "嘟嘴 (U)", group: "mouth", min: 0, max: 1, defaultValue: 0 },
    { id: "ParamMouthX", labelZh: "嘴角偏移", group: "mouth", min: -1, max: 1, defaultValue: 0 },
    { id: "ParamCheekPuff", labelZh: "鼓腮", group: "mouth", min: 0, max: 1, defaultValue: 0 },
    { id: "ParamCheek", labelZh: "脸颊红晕", group: "mouth", min: 0, max: 1, defaultValue: 0.16 },
    { id: "ParamBodyAngleX", labelZh: "身体左右转", group: "body", min: -15, max: 15, defaultValue: 0 },
    { id: "ParamBodyAngleY", labelZh: "身体前后仰", group: "body", min: -10, max: 10, defaultValue: 0 },
    { id: "ParamBodyAngleZ", labelZh: "身体倾斜", group: "body", min: -12, max: 12, defaultValue: 0 },
    { id: "ParamArmL", labelZh: "左臂抬举", group: "body", min: -1.5, max: 1.5, defaultValue: 0 },
    { id: "ParamArmR", labelZh: "右臂抬举", group: "body", min: -1.5, max: 1.5, defaultValue: 0 },
    { id: "ParamArmSwingL", labelZh: "左臂前后摆", group: "body", min: -1.5, max: 1.5, defaultValue: 0 },
    { id: "ParamArmSwingR", labelZh: "右臂前后摆", group: "body", min: -1.5, max: 1.5, defaultValue: 0 },
    { id: "ParamElbowL", labelZh: "左肘弯曲", group: "body", min: -0.5, max: 1.5, defaultValue: 0 },
    { id: "ParamElbowR", labelZh: "右肘弯曲", group: "body", min: -0.5, max: 1.5, defaultValue: 0 },
    { id: "ParamLegL", labelZh: "左腿迈步", group: "body", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamLegR", labelZh: "右腿迈步", group: "body", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamBounceY", labelZh: "上下起伏", group: "body", min: -1.5, max: 1.5, defaultValue: 0 },
    { id: "ParamBreath", labelZh: "呼吸", group: "body", min: 0, max: 1, defaultValue: 0.5 },
    { id: "ParamCatEarGlow", labelZh: "饰品辉光", group: "body", min: 0, max: 1.5, defaultValue: 0.9 },
    { id: "ParamHairFront", labelZh: "前刘海", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamHairSide1", labelZh: "侧发中段", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamHairSide2", labelZh: "侧发发梢", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamHairBack1", labelZh: "后发中段", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamHairBack2", labelZh: "后发发尾", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamAhoge", labelZh: "呆毛", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamCatEarBounce", labelZh: "耳饰弹性", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamEyeJellyX", labelZh: "眼部高光 X", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamEyeJellyY", labelZh: "眼部高光 Y", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamLashWiggle", labelZh: "睫毛微颤", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamSkirtSway", labelZh: "裙摆", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
    { id: "ParamRibbonSway", labelZh: "飘带", group: "physics", min: -1.2, max: 1.2, defaultValue: 0 },
  ];

  function createDefaultParams() {
    const out = {};
    for (const def of PARAM_DEFINITIONS) {
      out[def.id] = def.defaultValue;
    }
    return out;
  }

  const EXPRESSION_PRESETS = [
    {
      id: "default",
      nameZh: "默认",
      accent: "#38bdf8",
      params: {
        ParamEyeLOpen: 1,
        ParamEyeROpen: 1,
        ParamEyeLSmile: 0,
        ParamEyeRSmile: 0,
        ParamEyeStarry: 0,
        ParamBrowLY: 0,
        ParamBrowRY: 0,
        ParamBrowLAngle: 0,
        ParamBrowRAngle: 0,
        ParamBrowLForm: 0,
        ParamBrowRForm: 0,
        ParamMouthOpenY: 0,
        ParamMouthForm: 0.08,
        ParamMouthFunnel: 0,
        ParamMouthPucker: 0,
        ParamMouthX: 0,
        ParamCheekPuff: 0,
        ParamCheek: 0.12,
        ParamCatEarGlow: 0.9,
      },
    },
    {
      id: "happy",
      nameZh: "开心",
      accent: "#60a5fa",
      params: {
        ParamEyeLOpen: 0.94,
        ParamEyeROpen: 0.94,
        ParamEyeLSmile: 0.72,
        ParamEyeRSmile: 0.72,
        ParamEyeStarry: 0.35,
        ParamBrowLY: 0.45,
        ParamBrowRY: 0.45,
        ParamBrowLAngle: 0.22,
        ParamBrowRAngle: 0.22,
        ParamBrowLForm: 0.35,
        ParamBrowRForm: 0.35,
        ParamMouthOpenY: 0.78,
        ParamMouthForm: 1.0,
        ParamMouthFunnel: 0.1,
        ParamMouthPucker: 0,
        ParamMouthX: 0,
        ParamCheekPuff: 0,
        ParamCheek: 0.85,
        ParamCatEarGlow: 1.38,
      },
    },
    {
      id: "focused",
      nameZh: "冷艳",
      accent: "#6366f1",
      params: {
        ParamEyeLOpen: 0.82,
        ParamEyeROpen: 0.82,
        ParamEyeLSmile: 0,
        ParamEyeRSmile: 0,
        ParamEyeStarry: 0,
        ParamBrowLY: -0.32,
        ParamBrowRY: -0.32,
        ParamBrowLAngle: -0.42,
        ParamBrowRAngle: -0.42,
        ParamBrowLForm: -0.32,
        ParamBrowRForm: -0.32,
        ParamMouthOpenY: 0,
        ParamMouthForm: -0.32,
        ParamMouthFunnel: 0,
        ParamMouthPucker: 0.16,
        ParamMouthX: 0,
        ParamCheekPuff: 0,
        ParamCheek: 0.1,
        ParamCatEarGlow: 1.05,
      },
    },
    {
      id: "amused",
      nameZh: "眨眼",
      accent: "#34d399",
      params: {
        ParamEyeLOpen: 0.0,
        ParamEyeROpen: 1.02,
        ParamEyeLSmile: 1.0,
        ParamEyeRSmile: 0.4,
        ParamEyeStarry: 0.25,
        ParamBrowLY: 0.22,
        ParamBrowRY: 0.45,
        ParamBrowLAngle: 0.32,
        ParamBrowRAngle: 0.15,
        ParamBrowLForm: 0.25,
        ParamBrowRForm: 0.35,
        ParamMouthOpenY: 0.48,
        ParamMouthForm: 0.92,
        ParamMouthFunnel: 0,
        ParamMouthPucker: 0,
        ParamMouthX: 0.45,
        ParamCheekPuff: 0,
        ParamCheek: 0.72,
        ParamCatEarGlow: 1.28,
      },
    },
    {
      id: "shy",
      nameZh: "害羞",
      accent: "#f472b6",
      params: {
        ParamEyeLOpen: 0.92,
        ParamEyeROpen: 0.92,
        ParamEyeLSmile: 0.25,
        ParamEyeRSmile: 0.25,
        ParamEyeStarry: 0,
        ParamBrowLY: 0.2,
        ParamBrowRY: 0.2,
        ParamBrowLAngle: 0.55,
        ParamBrowRAngle: 0.55,
        ParamBrowLForm: 0.4,
        ParamBrowRForm: 0.4,
        ParamMouthOpenY: 0.18,
        ParamMouthForm: -0.5,
        ParamMouthFunnel: 0.4,
        ParamMouthPucker: 0.95,
        ParamMouthX: -0.25,
        ParamCheekPuff: 0.92,
        ParamCheek: 1.0,
        ParamCatEarGlow: 0.72,
      },
    },
    {
      id: "surprised",
      nameZh: "惊喜",
      accent: "#22d3ee",
      params: {
        ParamEyeLOpen: 1.22,
        ParamEyeROpen: 1.22,
        ParamEyeLSmile: 0.15,
        ParamEyeRSmile: 0.15,
        ParamEyeStarry: 1.0,
        ParamBrowLY: 0.85,
        ParamBrowRY: 0.85,
        ParamBrowLAngle: 0.35,
        ParamBrowRAngle: 0.35,
        ParamBrowLForm: 0.65,
        ParamBrowRForm: 0.65,
        ParamMouthOpenY: 0.78,
        ParamMouthForm: -0.25,
        ParamMouthFunnel: 0.92,
        ParamMouthPucker: 0.45,
        ParamMouthX: 0,
        ParamCheekPuff: 0,
        ParamCheek: 0.58,
        ParamCatEarGlow: 1.5,
      },
    },
    {
      id: "smug",
      nameZh: "魅笑",
      accent: "#a78bfa",
      params: {
        ParamEyeLOpen: 0.72,
        ParamEyeROpen: 0.66,
        ParamEyeLSmile: 0.45,
        ParamEyeRSmile: 0.45,
        ParamEyeStarry: 0,
        ParamBrowLY: 0.32,
        ParamBrowRY: -0.22,
        ParamBrowLAngle: -0.35,
        ParamBrowRAngle: -0.15,
        ParamBrowLForm: 0.25,
        ParamBrowRForm: -0.25,
        ParamMouthOpenY: 0,
        ParamMouthForm: 0.85,
        ParamMouthFunnel: 0,
        ParamMouthPucker: 0,
        ParamMouthX: 0.72,
        ParamCheekPuff: 0,
        ParamCheek: 0.32,
        ParamCatEarGlow: 1.2,
      },
    },
    {
      id: "sleepy",
      nameZh: "困倦",
      accent: "#94a3b8",
      params: {
        ParamEyeLOpen: 0.0,
        ParamEyeROpen: 0.0,
        ParamEyeLSmile: 0.12,
        ParamEyeRSmile: 0.12,
        ParamEyeStarry: 0,
        ParamBrowLY: -0.28,
        ParamBrowRY: -0.28,
        ParamBrowLAngle: 0.45,
        ParamBrowRAngle: 0.45,
        ParamBrowLForm: -0.15,
        ParamBrowRForm: -0.15,
        ParamMouthOpenY: 0.24,
        ParamMouthForm: -0.22,
        ParamMouthFunnel: 0.55,
        ParamMouthPucker: 0.35,
        ParamMouthX: 0,
        ParamCheekPuff: 0,
        ParamCheek: 0.52,
        ParamCatEarGlow: 0.32,
      },
    },
  ];

  function bernstein3(t) {
    const s = 1 - t;
    const s2 = s * s;
    const t2 = t * t;
    return [s2 * s, 3 * s2 * t, 3 * s * t2, t2 * t];
  }

  function evalCubicWarpDelta(u, v, gridDx, gridDy) {
    const bu = bernstein3(u);
    const bv = bernstein3(v);
    let dx = 0;
    let dy = 0;
    for (let j = 0; j < 4; j++) {
      const wj = bv[j];
      const row = j * 4;
      for (let i = 0; i < 4; i++) {
        const w = wj * bu[i];
        dx += w * gridDx[row + i];
        dy += w * gridDy[row + i];
      }
    }
    return [dx, dy];
  }

  function evalBezierPath1D(u, p0, p1, p2, p3) {
    const [b0, b1, b2, b3] = bernstein3(u);
    return b0 * p0 + b1 * p1 + b2 * p2 + b3 * p3;
  }

  class MultiPendulumChain {
    constructor(configs) {
      this.configs = configs;
      this.nodes = configs.map(() => ({ angle: 0, vel: 0, prevAngle: 0 }));
    }

    reset() {
      for (const n of this.nodes) {
        n.angle = 0;
        n.vel = 0;
        n.prevAngle = 0;
      }
    }

    step(dt, targetAngle, rootImpulse, stiffnessMult = 1, dampingMult = 1) {
      const out = new Array(this.nodes.length);
      let parentAccel = rootImpulse;
      let parentAngle = targetAngle;

      for (let i = 0; i < this.nodes.length; i++) {
        const cfg = this.configs[i];
        const st = this.nodes[i];
        st.prevAngle = st.angle;

        const k = (cfg.stiffness * stiffnessMult) / Math.max(0.35, cfg.length);
        const c = cfg.damping * dampingMult;
        const force = (parentAngle - st.angle) * k + parentAccel * cfg.reaction;

        st.vel += force * dt;
        st.vel *= Math.exp(-c * dt);
        st.angle += st.vel * dt;

        if (st.angle > 1.35) {
          st.angle = 1.35;
          st.vel *= -0.2;
        } else if (st.angle < -1.35) {
          st.angle = -1.35;
          st.vel *= -0.2;
        }

        const segVel = (st.angle - st.prevAngle) / Math.max(0.001, dt);
        parentAccel = parentAccel * 0.45 + segVel * 0.95;
        parentAngle = st.angle * 0.85 + targetAngle * 0.15;

        out[i] = Math.max(-1.25, Math.min(1.25, st.angle * cfg.scale));
      }

      return out;
    }
  }

  class Live2DPhysicsEngine {
    constructor() {
      this.hairFrontChain = new MultiPendulumChain([
        { length: 0.8, reaction: 0.95, damping: 6.4, stiffness: 52, scale: 1.0 },
      ]);
      this.hairSideChain = new MultiPendulumChain([
        { length: 0.95, reaction: 1.0, damping: 5.5, stiffness: 46, scale: 0.85 },
        { length: 1.25, reaction: 1.15, damping: 4.4, stiffness: 36, scale: 1.15 },
      ]);
      this.hairBackChain = new MultiPendulumChain([
        { length: 1.15, reaction: 0.92, damping: 5.0, stiffness: 38, scale: 0.85 },
        { length: 1.45, reaction: 1.1, damping: 4.0, stiffness: 30, scale: 1.15 },
      ]);
      this.ahogeChain = new MultiPendulumChain([
        { length: 0.65, reaction: 1.45, damping: 3.6, stiffness: 68, scale: 1.15 },
      ]);
      this.catEarChain = new MultiPendulumChain([
        { length: 0.6, reaction: 1.25, damping: 5.4, stiffness: 88, scale: 1.0 },
      ]);
      this.eyeJellyXChain = new MultiPendulumChain([
        { length: 0.55, reaction: 1.35, damping: 4.2, stiffness: 95, scale: 1.0 },
      ]);
      this.eyeJellyYChain = new MultiPendulumChain([
        { length: 0.55, reaction: 1.45, damping: 4.0, stiffness: 98, scale: 1.0 },
      ]);
      this.lashWiggleChain = new MultiPendulumChain([
        { length: 0.45, reaction: 1.5, damping: 5.8, stiffness: 120, scale: 1.0 },
      ]);
      this.skirtChain = new MultiPendulumChain([
        { length: 1.45, reaction: 0.95, damping: 4.3, stiffness: 32, scale: 1.05 },
      ]);
      this.ribbonChain = new MultiPendulumChain([
        { length: 1.1, reaction: 1.15, damping: 3.8, stiffness: 34, scale: 0.85 },
        { length: 1.4, reaction: 1.35, damping: 3.1, stiffness: 26, scale: 1.2 },
      ]);

      this.prevAngleX = 0;
      this.prevAngleY = 0;
      this.prevAngleZ = 0;
      this.prevBodyX = 0;
      this.prevBodyZ = 0;
      this.prevGazeX = 0;
      this.prevGazeY = 0;
      this.prevEyeOpen = 1;
      this.elapsed = 0;
      this.blinkTimer = 2.4;
      this.blinkPhase = -1;
    }

    reset() {
      this.hairFrontChain.reset();
      this.hairSideChain.reset();
      this.hairBackChain.reset();
      this.ahogeChain.reset();
      this.catEarChain.reset();
      this.eyeJellyXChain.reset();
      this.eyeJellyYChain.reset();
      this.lashWiggleChain.reset();
      this.skirtChain.reset();
      this.ribbonChain.reset();
      this.blinkPhase = -1;
      this.blinkTimer = 2.2;
    }

    triggerBlink() {
      this.blinkPhase = 0;
    }

    update(dtRaw, input, config, allowAutoBlink = true) {
      const dt = Math.min(Math.max(dtRaw, 0.001), 0.05);
      this.elapsed += dt;
      const out = { ...input };

      if (config.breathEnabled) {
        const wave = 0.5 + 0.5 * Math.sin(this.elapsed * 1.82 * config.breathSpeed);
        out.ParamBreath = Math.min(1, Math.max(0, wave * Math.min(1.4, config.breathAmp)));
      }

      if (config.ledPulse) {
        const pulse = 0.09 * Math.sin(this.elapsed * 2.55) + 0.03 * Math.sin(this.elapsed * 5.2);
        out.ParamCatEarGlow = Math.max(0, Math.min(1.5, out.ParamCatEarGlow + pulse));
      }

      if (config.autoBlink && allowAutoBlink) {
        if (this.blinkPhase < 0) {
          this.blinkTimer -= dt;
          if (this.blinkTimer <= 0) {
            this.blinkPhase = 0;
            const isDoubleBlink = Math.random() < 0.16;
            const jitter = 0.65 + Math.random() * 0.7;
            this.blinkTimer = isDoubleBlink ? 0.28 : Math.max(1.2, config.blinkInterval * jitter);
          }
        } else {
          const blinkDuration = 0.19;
          this.blinkPhase += dt / blinkDuration;
          if (this.blinkPhase >= 1) {
            this.blinkPhase = -1;
          } else {
            const p = this.blinkPhase;
            const closedAmount =
              p < 0.36
                ? Math.sin((p / 0.36) * (Math.PI / 2))
                : Math.cos(((p - 0.36) / 0.64) * (Math.PI / 2));
            const mult = Math.max(0, 1 - closedAmount);
            out.ParamEyeLOpen *= mult;
            out.ParamEyeROpen *= mult;
          }
        }
      }

      if (config.enabled) {
        const vx = (out.ParamAngleX - this.prevAngleX) / dt;
        const vy = (out.ParamAngleY - this.prevAngleY) / dt;
        const vz = (out.ParamAngleZ - this.prevAngleZ) / dt;
        const vbx = (out.ParamBodyAngleX - this.prevBodyX) / dt;
        const vbz = (out.ParamBodyAngleZ - this.prevBodyZ) / dt;
        const vgx = (out.ParamEyeBallX - this.prevGazeX) / dt;
        const vgy = (out.ParamEyeBallY - this.prevGazeY) / dt;
        const avgEyeOpen = (out.ParamEyeLOpen + out.ParamEyeROpen) * 0.5;
        const vEyeOpen = (avgEyeOpen - this.prevEyeOpen) / dt;

        const kMult = config.hairStiffness;
        const dMult = config.hairDamping;
        const clothMult = config.clothIntensity;
        const jellyMult = config.eyeJellyIntensity;

        const breeze1 = Math.sin(this.elapsed * 1.45) * 0.042 + Math.sin(this.elapsed * 2.7) * 0.014;
        const breeze2 = Math.sin(this.elapsed * 1.2 + 0.8) * 0.05;

        const headGravityTilt = (-out.ParamAngleZ / 30) * 0.72 + (-out.ParamBodyAngleZ / 15) * 0.35;
        const hairImpulse = (-vx * 0.017 - vz * 0.025 - vbz * 0.032) * 16;

        const [hf] = this.hairFrontChain.step(dt, headGravityTilt * 0.68 + breeze1 * 0.75, hairImpulse * 0.85, kMult, dMult);
        out.ParamHairFront = hf;

        const [hs1, hs2] = this.hairSideChain.step(dt, headGravityTilt + breeze1, hairImpulse * 1.15, kMult, dMult);
        out.ParamHairSide1 = hs1;
        out.ParamHairSide2 = hs2;

        const [hb1, hb2] = this.hairBackChain.step(
          dt,
          headGravityTilt * 0.92 - (out.ParamAngleX / 30) * 0.25 + breeze2,
          hairImpulse * 0.95,
          kMult,
          dMult
        );
        out.ParamHairBack1 = hb1;
        out.ParamHairBack2 = hb2;

        const happyPerk = (out.ParamEyeLSmile + out.ParamEyeRSmile) * 0.5 * 0.2;
        const ahogeImpulse = (-vx * 0.024 - vz * 0.038 + vy * 0.022) * 18;
        const [ahogeOut] = this.ahogeChain.step(dt, headGravityTilt * 0.85 + breeze1 * 1.6 + happyPerk, ahogeImpulse, kMult, dMult);
        out.ParamAhoge = ahogeOut;

        const earImpulse = (-vy * 0.036 + Math.abs(vz) * 0.014) * 20 * config.earBounce;
        const earTarget = (out.ParamBreath - 0.5) * 0.14 * config.earBounce;
        const [earOut] = this.catEarChain.step(dt, earTarget, earImpulse, kMult, dMult);
        out.ParamCatEarBounce = earOut;

        const jellyImpulseX = (-vgx * 0.95 - vx * 0.016 - vz * 0.018) * 18 * jellyMult;
        const jellyImpulseY = (-vgy * 0.95 + vy * 0.018 + vEyeOpen * 0.55) * 18 * jellyMult;
        const [ejX] = this.eyeJellyXChain.step(dt, 0, jellyImpulseX, 1.0, 0.85);
        const [ejY] = this.eyeJellyYChain.step(dt, 0, jellyImpulseY, 1.0, 0.85);
        out.ParamEyeJellyX = ejX;
        out.ParamEyeJellyY = ejY;

        const lashImpulse = (vEyeOpen * 0.72 - vz * 0.018) * 16 * jellyMult;
        const [lashOut] = this.lashWiggleChain.step(dt, 0, lashImpulse, 1.0, 1.0);
        out.ParamLashWiggle = lashOut;

        const bodyGravityTilt = (-out.ParamBodyAngleZ / 12) * 0.85 + (-out.ParamBodyAngleX / 15) * 0.25;
        const clothImpulse = (-vbx * 0.042 - vbz * 0.055 - vx * 0.008) * 18 * clothMult;
        const [skirtOut] = this.skirtChain.step(dt, (bodyGravityTilt + breeze2 * 0.65) * clothMult, clothImpulse, kMult * 0.9, dMult);
        out.ParamSkirtSway = skirtOut;

        const [, ribTip] = this.ribbonChain.step(
          dt,
          (bodyGravityTilt * 1.15 + breeze1 * 1.25) * clothMult,
          clothImpulse * 1.32,
          kMult * 0.85,
          dMult * 0.92
        );
        out.ParamRibbonSway = ribTip;
      }

      this.prevAngleX = out.ParamAngleX;
      this.prevAngleY = out.ParamAngleY;
      this.prevAngleZ = out.ParamAngleZ;
      this.prevBodyX = out.ParamBodyAngleX;
      this.prevBodyZ = out.ParamBodyAngleZ;
      this.prevGazeX = out.ParamEyeBallX;
      this.prevGazeY = out.ParamEyeBallY;
      this.prevEyeOpen = (out.ParamEyeLOpen + out.ParamEyeROpen) * 0.5;
      return out;
    }
  }

  const VERT_SRC = `#version 300 es
precision highp float;
layout(location = 0) in vec2 a_pos;
layout(location = 1) in vec2 a_uv;

uniform vec2 u_canvasSize;
uniform vec2 u_viewportSize;
uniform float u_zoom;
uniform vec2 u_pan;
uniform vec2 u_offsetPx;

out vec2 v_uv;

void main() {
  v_uv = a_uv;
  float modelAspect = u_canvasSize.x / u_canvasSize.y;
  float viewAspect = u_viewportSize.x / u_viewportSize.y;

  float scaleX = 1.0;
  float scaleY = 1.0;
  if (viewAspect > modelAspect) {
    scaleX = modelAspect / viewAspect;
  } else {
    scaleY = viewAspect / modelAspect;
  }

  vec2 norm = ((a_pos + u_offsetPx) / u_canvasSize) * 2.0 - 1.0;
  norm.y = -norm.y;

  vec2 fitted = vec2(norm.x * scaleX, norm.y * scaleY) * u_zoom + u_pan;
  gl_Position = vec4(fitted, 0.0, 1.0);
}
`;

  const FRAG_SRC = `#version 300 es
precision highp float;
in vec2 v_uv;

uniform sampler2D u_tex;
uniform float u_opacity;
uniform float u_alphaCutoff;
uniform float u_ledGlow;
uniform float u_cheekBlush;
uniform float u_sparkleBoost;
uniform int u_mode;

out vec4 outColor;

void main() {
  if (u_mode == 1) {
    outColor = vec4(0.32, 0.78, 1.0, 0.44);
    return;
  }

  vec4 c = texture(u_tex, v_uv);
  if (u_mode == 2) {
    if (c.a < u_alphaCutoff) discard;
    outColor = vec4(1.0);
    return;
  }

  if (c.a <= 0.002) discard;

  if (u_mode == 3) {
    float sa = c.a * u_opacity;
    vec3 shadowCol = vec3(0.24, 0.19, 0.42);
    outColor = vec4(shadowCol * sa, sa);
    return;
  }

  if (u_ledGlow > 0.001) {
    float cyanMask = smoothstep(0.34, 0.85, c.b) * smoothstep(0.24, 0.75, c.g);
    float limeMask = smoothstep(0.42, 0.85, c.g) * (1.0 - smoothstep(0.35, 0.75, c.r * 0.5));
    c.rgb += vec3(0.08, 0.30, 0.45) * cyanMask * u_ledGlow * 0.7;
    c.rgb += vec3(0.20, 0.46, 0.09) * limeMask * u_ledGlow * 0.7;
    c.rgb = min(c.rgb, vec3(1.0));
  }

  if (u_sparkleBoost > 0.001) {
    c.rgb = min(vec3(1.0), c.rgb * (1.0 + u_sparkleBoost * 0.32));
  }

  if (u_cheekBlush > 0.001) {
    vec2 leftCheek = vec2(0.23, 0.69);
    vec2 rightCheek = vec2(0.77, 0.69);
    float dL = length((v_uv - leftCheek) * vec2(1.0, 1.55));
    float dR = length((v_uv - rightCheek) * vec2(1.0, 1.55));
    float blush = (smoothstep(0.24, 0.02, dL) + smoothstep(0.24, 0.02, dR)) * u_cheekBlush * 0.38;
    c.rgb = mix(c.rgb, vec3(1.0, 0.44, 0.54), clamp(blush, 0.0, 0.48));
  }

  float finalA = c.a * u_opacity;
  outColor = vec4(c.rgb * finalA, finalA);
}
`;

  function compileShader(gl, type, src) {
    const sh = gl.createShader(type);
    if (!sh) throw new Error("Failed to create shader");
    gl.shaderSource(sh, src);
    gl.compileShader(sh);
    if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
      const log = gl.getShaderInfoLog(sh);
      gl.deleteShader(sh);
      throw new Error(`Shader compile error: ${log}`);
    }
    return sh;
  }

  function createProgram(gl) {
    const vs = compileShader(gl, gl.VERTEX_SHADER, VERT_SRC);
    const fs = compileShader(gl, gl.FRAGMENT_SHADER, FRAG_SRC);
    const prog = gl.createProgram();
    if (!prog) throw new Error("Failed to create program");
    gl.attachShader(prog, vs);
    gl.attachShader(prog, fs);
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
      throw new Error(`Program link error: ${gl.getProgramInfoLog(prog)}`);
    }
    gl.deleteShader(vs);
    gl.deleteShader(fs);
    return prog;
  }

  function loadImage(url) {
    return new Promise((resolve, reject) => {
      const img = new Image();
      img.crossOrigin = "anonymous";
      img.onload = () => resolve(img);
      img.onerror = (e) => reject(new Error(`Failed to load ${url}: ${String(e)}`));
      img.src = url;
    });
  }

  function resolvePartUrl(src, baseUrl) {
    if (!src) return "";
    if (/^(data:|blob:|https?:|asset:)/i.test(src)) return src;
    if (!baseUrl) return src;
    const cleanBase = baseUrl.endsWith("/") ? baseUrl : `${baseUrl}/`;
    const normalized = src
      .replace(/^\.\/model\//, "")
      .replace(/^model\//, "")
      .replace(/^\.\//, "");
    return `${cleanBase}${normalized}`;
  }

  function rotate2D(x, y, px, py, rad) {
    const dx = x - px;
    const dy = y - py;
    const c = Math.cos(rad);
    const s = Math.sin(rad);
    return [px + dx * c - dy * s, py + dx * s + dy * c];
  }

  class Live2DWebGLRenderer {
    constructor(canvas) {
      this.canvas = canvas;
      const gl = canvas.getContext("webgl2", {
        alpha: true,
        antialias: true,
        premultipliedAlpha: true,
        stencil: true,
        preserveDrawingBuffer: false,
      });
      if (!gl) throw new Error("WebGL2 is not supported in this WebView.");
      this.gl = gl;
      this.program = createProgram(gl);
      this.manifest = null;
      this.parts = [];
      this.partMap = new Map();
      this.disposed = false;
      this.warpDx = new Float32Array(16);
      this.warpDy = new Float32Array(16);

      this.uCanvasSize = gl.getUniformLocation(this.program, "u_canvasSize");
      this.uViewportSize = gl.getUniformLocation(this.program, "u_viewportSize");
      this.uZoom = gl.getUniformLocation(this.program, "u_zoom");
      this.uPan = gl.getUniformLocation(this.program, "u_pan");
      this.uOffsetPx = gl.getUniformLocation(this.program, "u_offsetPx");
      this.uTex = gl.getUniformLocation(this.program, "u_tex");
      this.uOpacity = gl.getUniformLocation(this.program, "u_opacity");
      this.uAlphaCutoff = gl.getUniformLocation(this.program, "u_alphaCutoff");
      this.uLedGlow = gl.getUniformLocation(this.program, "u_ledGlow");
      this.uCheekBlush = gl.getUniformLocation(this.program, "u_cheekBlush");
      this.uSparkleBoost = gl.getUniformLocation(this.program, "u_sparkleBoost");
      this.uMode = gl.getUniformLocation(this.program, "u_mode");
    }

    async loadRig(manifest, baseUrl = "") {
      const gl = this.gl;
      for (const old of this.parts) {
        gl.deleteTexture(old.texture);
        gl.deleteBuffer(old.vertexBuffer);
        gl.deleteBuffer(old.uvBuffer);
        gl.deleteBuffer(old.indexBuffer);
        gl.deleteBuffer(old.wireIndexBuffer);
      }
      this.manifest = manifest;
      this.parts = [];
      this.partMap.clear();

      const sorted = [...(manifest.parts || [])].sort((a, b) => (a.zIndex || 0) - (b.zIndex || 0));
      const images = await Promise.all(sorted.map((p) => loadImage(resolvePartUrl(p.src, baseUrl))));
      if (this.disposed) return;

      for (let i = 0; i < sorted.length; i++) {
        const meta = sorted[i];
        const img = images[i];

        const tex = gl.createTexture();
        gl.bindTexture(gl.TEXTURE_2D, tex);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
        gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
        gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
        gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, img);
        gl.generateMipmap(gl.TEXTURE_2D);

        const cols = Math.max(2, meta.meshCols || 4);
        const rows = Math.max(2, meta.meshRows || 4);
        const vertCount = (cols + 1) * (rows + 1);
        const basePositions = new Float32Array(vertCount * 2);
        const deformedPositions = new Float32Array(vertCount * 2);
        const uvs = new Float32Array(vertCount * 2);

        let vi = 0;
        for (let r = 0; r <= rows; r++) {
          const v = r / rows;
          const py = meta.bounds.y + v * meta.bounds.h;
          for (let c = 0; c <= cols; c++) {
            const u = c / cols;
            const px = meta.bounds.x + u * meta.bounds.w;
            basePositions[vi] = px;
            basePositions[vi + 1] = py;
            deformedPositions[vi] = px;
            deformedPositions[vi + 1] = py;
            uvs[vi] = u;
            uvs[vi + 1] = v;
            vi += 2;
          }
        }

        const indices = [];
        const wireIndices = [];
        for (let r = 0; r < rows; r++) {
          for (let c = 0; c < cols; c++) {
            const tl = r * (cols + 1) + c;
            const tr = tl + 1;
            const bl = tl + (cols + 1);
            const br = bl + 1;
            indices.push(tl, bl, tr, tr, bl, br);
            wireIndices.push(tl, tr, tr, br, br, bl, bl, tl, tl, br);
          }
        }

        const vertexBuffer = gl.createBuffer();
        gl.bindBuffer(gl.ARRAY_BUFFER, vertexBuffer);
        gl.bufferData(gl.ARRAY_BUFFER, deformedPositions, gl.DYNAMIC_DRAW);

        const uvBuffer = gl.createBuffer();
        gl.bindBuffer(gl.ARRAY_BUFFER, uvBuffer);
        gl.bufferData(gl.ARRAY_BUFFER, uvs, gl.STATIC_DRAW);

        const indexBuffer = gl.createBuffer();
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, indexBuffer);
        gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(indices), gl.STATIC_DRAW);

        const wireIndexBuffer = gl.createBuffer();
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, wireIndexBuffer);
        gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(wireIndices), gl.STATIC_DRAW);

        const loaded = {
          meta: { ...meta, visible: meta.visible !== false, opacity: meta.opacity ?? 1 },
          texture: tex,
          vertexBuffer,
          uvBuffer,
          indexBuffer,
          wireIndexBuffer,
          indexCount: indices.length,
          wireIndexCount: wireIndices.length,
          basePositions,
          deformedPositions,
          uvs,
        };
        this.parts.push(loaded);
        this.partMap.set(meta.id, loaded);
      }
    }

    deformPart(part, p, manifest, timeSec) {
      const W = manifest.canvasWidth;
      const H = manifest.canvasHeight;
      const id = part.meta.id;

      const ax = p.ParamAngleX / 30;
      const ay = p.ParamAngleY / 30;
      const azRad = (p.ParamAngleZ * Math.PI) / 180;
      const bx = p.ParamBodyAngleX / 15;
      const by = p.ParamBodyAngleY / 10;
      const bzRad = (p.ParamBodyAngleZ * Math.PI) / 180;
      const bouncePx = (p.ParamBounceY || 0) * 18.0;
      const breath = p.ParamBreath;

      const bodyPivotX = W * 0.5;
      const bodyPivotY = H * 0.88;
      const neckBase0X = manifest.neckPivot[0] * W;
      const neckBase0Y = manifest.neckPivot[1] * H;
      const headBase0X = manifest.headPivot[0] * W;
      const headBase0Y = manifest.headPivot[1] * H;

      const calcUpperW = (canvasY) => Math.max(0, Math.min(1.05, (bodyPivotY - canvasY) / (bodyPivotY - headBase0Y)));

      const evalBodyPoint = (xIn, yIn, depthParallax = 1.0, applyBreathLift = true) => {
        const uw = calcUpperW(yIn);
        let nx = xIn + bx * 16 * uw * depthParallax;
        let ny = yIn - by * 8.5 * uw * depthParallax - (applyBreathLift ? breath * 7.2 * uw : 0) - bouncePx;
        const relX = nx - bodyPivotX;
        nx = bodyPivotX + relX * (1 - Math.abs(bx) * 0.05 * uw);
        const rollTheta = bzRad * 0.52 * Math.min(1, 0.32 + 0.68 * uw);
        return rotate2D(nx, ny, bodyPivotX, bodyPivotY, rollTheta);
      };

      const [liveNeckBaseX, liveNeckBaseY] = evalBodyPoint(neckBase0X, neckBase0Y, 1.0, true);
      const neckBaseUW = calcUpperW(neckBase0Y);
      const liveBodyRollAtNeck = bzRad * 0.52 * Math.min(1, 0.32 + 0.68 * neckBaseUW);

      const neckRoll = azRad * 0.32;
      const neckFollowX = ax * 6.5;
      const neckLenScale = 1 + ay * 0.14;
      const neckVecX = headBase0X - neckBase0X + neckFollowX;
      const neckVecY = (headBase0Y - neckBase0Y) * neckLenScale;
      const [liveHeadPivotX, liveHeadPivotY] = rotate2D(
        liveNeckBaseX + neckVecX,
        liveNeckBaseY + neckVecY,
        liveNeckBaseX,
        liveNeckBaseY,
        liveBodyRollAtNeck + neckRoll
      );
      const totalHeadRoll = liveBodyRollAtNeck + azRad * 0.78;

      const base = part.basePositions;
      const dst = part.deformedPositions;
      const uvs = part.uvs;
      const b = part.meta.bounds;

      let opacity = part.meta.opacity;
      let ledGlow = 0;
      let cheekBlush = 0;
      let sparkleBoost = 0;

      const openL = Math.max(0, Math.min(1.25, p.ParamEyeLOpen));
      const openR = Math.max(0, Math.min(1.25, p.ParamEyeROpen));
      const smileL = Math.max(0, Math.min(1, p.ParamEyeLSmile));
      const smileR = Math.max(0, Math.min(1, p.ParamEyeRSmile));
      const starry = Math.max(0, Math.min(1, p.ParamEyeStarry));
      const mouthOpen = Math.max(0, Math.min(1, p.ParamMouthOpenY));
      const mouthForm = Math.max(-1, Math.min(1, p.ParamMouthForm));
      const mouthFunnel = Math.max(0, Math.min(1, p.ParamMouthFunnel));
      const mouthPucker = Math.max(0, Math.min(1, p.ParamMouthPucker));
      const mouthX = Math.max(-1, Math.min(1, p.ParamMouthX));
      const cheekPuff = Math.max(0, Math.min(1, p.ParamCheekPuff));

      const closedFactorL = Math.max(
        openL < 0.32 ? (0.32 - openL) / 0.32 : 0,
        smileL > 0.76 && openL < 0.45 ? (smileL - 0.76) / 0.24 : 0
      );
      const closedFactorR = Math.max(
        openR < 0.32 ? (0.32 - openR) / 0.32 : 0,
        smileR > 0.76 && openR < 0.45 ? (smileR - 0.76) / 0.24 : 0
      );

      if (id === "eye_L_closed") opacity *= Math.min(1, closedFactorL);
      if (id === "eye_R_closed") opacity *= Math.min(1, closedFactorR);
      if (
        id === "eye_L_sclera" ||
        id === "eye_L_iris" ||
        id === "eye_L_highlight_main" ||
        id === "eye_L_highlight_sub" ||
        id === "eye_L_lashes_upper" ||
        id === "eye_L_lashes_lower"
      ) {
        opacity *= Math.max(0, 1 - closedFactorL * 1.15);
      }
      if (
        id === "eye_R_sclera" ||
        id === "eye_R_iris" ||
        id === "eye_R_highlight_main" ||
        id === "eye_R_highlight_sub" ||
        id === "eye_R_lashes_upper" ||
        id === "eye_R_lashes_lower"
      ) {
        opacity *= Math.max(0, 1 - closedFactorR * 1.15);
      }
      if (id === "eye_L_starry") opacity *= starry * Math.max(0, 1 - closedFactorL * 1.2);
      if (id === "eye_R_starry") opacity *= starry * Math.max(0, 1 - closedFactorR * 1.2);
      if (id === "eye_L_crease") opacity *= Math.max(0.28, 1 - closedFactorL * 0.7);
      if (id === "eye_R_crease") opacity *= Math.max(0.28, 1 - closedFactorR * 0.7);

      const poutBlend = Math.max(0, Math.min(1, Math.max((mouthPucker - 0.3) * 2.2, (mouthFunnel - 0.42) * 2.1)));
      const openAlpha = Math.max(0, Math.min(1, (mouthOpen - 0.06) * 6.5));

      if (id === "mouth_closed") opacity *= Math.max(0, Math.min(1, 1 - (mouthOpen - 0.04) * 7.0));
      if (id === "mouth_pout") opacity *= openAlpha * poutBlend;
      if (id === "mouth_cavity" || id === "mouth_tongue" || id === "mouth_teeth" || id === "mouth_lip_open") {
        opacity *= openAlpha * (1 - poutBlend * 0.96);
      }
      if (id === "mouth_teeth") {
        opacity *= Math.max(0.18, 1 - mouthPucker * 0.65 - mouthFunnel * 0.35);
      }

      if (id === "cat_ear_L" || id === "cat_ear_R") {
        ledGlow = Math.max(0, (p.ParamCatEarGlow - 0.45) * 0.95);
      }
      if (id === "butterfly_L" || id === "butterfly_R") {
        sparkleBoost = 0.25 + (smileL + smileR) * 0.2 + Math.abs(p.ParamCatEarBounce) * 0.35;
      }
      if (id === "face_base") cheekBlush = Math.max(0, p.ParamCheek);
      if (id.includes("highlight_main") || id.includes("highlight_sub") || id.includes("starry")) {
        sparkleBoost = 0.7 + (smileL + smileR) * 0.35 + starry * 0.45;
      }
      if (id === "neck_shadow") {
        opacity *= Math.max(0.35, Math.min(1.0, 0.72 - ay * 0.35));
      }

      const applyHeadTransform = (x, y, depthParallaxX, depthParallaxY, perspScale = 0.055) => {
        let rx = x - headBase0X + ax * 14.5 * depthParallaxX;
        let ry = y - headBase0Y - ay * 10.5 * depthParallaxY;
        const shrinkX = 1 - Math.abs(ax) * perspScale;
        const symCurveY = -Math.pow(rx / 180, 2) * ay * 2.2 * depthParallaxX;
        rx *= shrinkX;
        ry += symCurveY;
        const [rotX, rotY] = rotate2D(rx, ry, 0, 0, totalHeadRoll);
        return [liveHeadPivotX + rotX, liveHeadPivotY + rotY];
      };

      const neckCollarY = neckBase0Y + 8;
      const applyNeckDeform = (xIn, yIn) => {
        const neckSpan = Math.max(24, neckCollarY - headBase0Y);
        const neckT = Math.max(0, Math.min(1.4, (neckCollarY - yIn) / neckSpan));
        if (neckT <= 0.0001) return evalBodyPoint(xIn, yIn, 1.0, true);
        const clampedT = Math.min(1, neckT);
        const smoothW = clampedT * clampedT * (3 - 2 * clampedT);
        const overTab = Math.max(0, neckT - 1);
        let lx = xIn - neckBase0X;
        let ly = yIn - neckBase0Y;
        lx *= 1 - overTab * (0.14 + Math.abs(ax) * 0.16);
        ly *= 1 + ay * 0.14 * clampedT;
        lx += neckFollowX * smoothW;
        const localBend = neckRoll * smoothW + azRad * 0.36 * overTab;
        const [bxLocal, byLocal] = rotate2D(lx, ly, 0, 0, localBend);
        const [rootX, rootY] = evalBodyPoint(neckBase0X, neckBase0Y, 1.0, true);
        const [finalDx, finalDy] = rotate2D(bxLocal, byLocal, 0, 0, liveBodyRollAtNeck);
        return [rootX + finalDx, rootY + finalDy];
      };

      if (id === "face_base") {
        this.warpDx.fill(0);
        this.warpDy.fill(0);
        const puffX = cheekPuff * 12.0;
        const jawDrop = mouthOpen * 5.8;
        const turnCheek = ax * 6.2;
        this.warpDx[8] = -puffX + turnCheek * 0.65;
        this.warpDx[9] = -puffX * 0.3 + turnCheek;
        this.warpDx[10] = puffX * 0.3 + turnCheek;
        this.warpDx[11] = puffX + turnCheek * 0.65;
        this.warpDy[8] = cheekPuff * 2.5;
        this.warpDy[11] = cheekPuff * 2.5;
        this.warpDx[12] = -puffX * 0.4 + turnCheek * 0.22;
        this.warpDx[13] = turnCheek * 0.18;
        this.warpDx[14] = turnCheek * 0.18;
        this.warpDx[15] = puffX * 0.4 + turnCheek * 0.22;
        this.warpDy[13] = jawDrop;
        this.warpDy[14] = jawDrop;
      } else if (id === "back_hair") {
        this.warpDx.fill(0);
        this.warpDy.fill(0);
        const s1 = p.ParamHairBack1 * 19;
        const s2 = p.ParamHairBack2 * 36;
        const breathSpread = breath * 5.2;
        for (let c = 0; c < 4; c++) {
          const side = (c - 1.5) / 1.5;
          this.warpDx[4 + c] = s1 * 0.5;
          this.warpDx[8 + c] = s1 * 0.95 + side * breathSpread * 0.5;
          this.warpDx[12 + c] = s2 + side * breathSpread;
          this.warpDy[8 + c] = -Math.abs(s1) * 0.14;
          this.warpDy[12 + c] = -Math.abs(s2) * 0.19;
        }
      } else if (id === "skirt_pleated") {
        this.warpDx.fill(0);
        this.warpDy.fill(0);
        const sway1 = p.ParamSkirtSway * 16;
        const sway2 = p.ParamSkirtSway * 34;
        const flare = Math.abs(p.ParamSkirtSway) * 15 + breath * 4.0;
        for (let c = 0; c < 4; c++) {
          const side = (c - 1.5) / 1.5;
          this.warpDx[4 + c] = sway1 * 0.45 + side * flare * 0.25;
          this.warpDx[8 + c] = sway1 * 0.95 + side * flare * 0.65;
          this.warpDx[12 + c] = sway2 + side * flare;
          this.warpDy[8 + c] = -Math.abs(sway1) * 0.12 - side * p.ParamSkirtSway * 3.5;
          this.warpDy[12 + c] = -Math.abs(sway2) * 0.18 - side * p.ParamSkirtSway * 6.0;
        }
      }

      const mouthScaleX = 0.86 + mouthForm * 0.28 - mouthFunnel * 0.32 - mouthPucker * 0.38;
      const mouthScaleY = 0.24 + mouthOpen * 0.92 + mouthFunnel * 0.24 - mouthPucker * 0.16;
      const mouthShiftX = mouthX * 7.5;

      for (let i = 0; i < base.length; i += 2) {
        const bx0 = base[i];
        const by0 = base[i + 1];
        const u = uvs[i];
        const v = uvs[i + 1];

        let x = bx0;
        let y = by0;

        if (id === "body_inner") {
          if (by0 < neckCollarY) {
            [x, y] = applyNeckDeform(x, y);
          } else {
            const chestBell = Math.sin(Math.min(1, Math.max(0, (by0 - neckCollarY) / 240)) * Math.PI);
            x += (u - 0.5) * chestBell * breath * 4.8;
            [x, y] = evalBodyPoint(x, y, 1.0, true);
          }
        } else if (id === "jacket_torso") {
          const lapelSpread = (u - 0.5) * (breath * 7.8 + Math.abs(bx) * 3.5) * (0.35 + v * 0.65);
          const hemFloat = p.ParamSkirtSway * 7.0 * Math.pow(v, 1.5);
          x += lapelSpread + hemFloat;
          [x, y] = evalBodyPoint(x, y, 1.1, true);
        } else if (id === "skirt_pleated") {
          const [wdx, wdy] = evalCubicWarpDelta(u, v, this.warpDx, this.warpDy);
          x += wdx;
          y += wdy;
          [x, y] = evalBodyPoint(x, y, 1.05, true);
        } else if (id === "strap_R" || id === "strap_L") {
          const rootX = part.meta.pivot[0] * W;
          const rootY = part.meta.pivot[1] * H;
          const isLeft = id === "strap_L";
          const tipPow = Math.pow(v, 1.55);
          x += p.ParamRibbonSway * 22 * tipPow + (isLeft ? 1 : -1) * breath * 2.2 * tipPow;
          y -= Math.abs(p.ParamRibbonSway) * 4.5 * tipPow;
          [x, y] = rotate2D(x, y, rootX, rootY, p.ParamRibbonSway * 0.12);
          [x, y] = evalBodyPoint(x, y, 1.14, true);
        } else if (id === "hip_pouch_ribbon_L") {
          const rootX = part.meta.pivot[0] * W;
          const rootY = part.meta.pivot[1] * H;
          const pouchWeight = Math.min(1, v / 0.42);
          const ribbonExtra = Math.pow(Math.max(0, (v - 0.32) / 0.68), 1.45);
          x += p.ParamSkirtSway * 14 * pouchWeight + p.ParamRibbonSway * 32 * ribbonExtra;
          y -= Math.abs(p.ParamRibbonSway) * 5.5 * ribbonExtra;
          [x, y] = rotate2D(x, y, rootX, rootY, p.ParamSkirtSway * 0.08 + p.ParamRibbonSway * 0.09);
          [x, y] = evalBodyPoint(x, y, 1.12, true);
        } else if (id === "waist_ribbon") {
          const rootX = part.meta.pivot[0] * W;
          const rootY = part.meta.pivot[1] * H;
          const midW = Math.sin(v * Math.PI * 0.85);
          const tipPow = Math.pow(Math.max(0, (v - 0.16) / 0.84), 1.45);
          x += p.ParamSkirtSway * 16 * midW + p.ParamRibbonSway * 38 * tipPow + breath * 3.0 * tipPow;
          y -= Math.abs(p.ParamRibbonSway) * 7.5 * tipPow;
          [x, y] = rotate2D(x, y, rootX, rootY, p.ParamSkirtSway * 0.06 + p.ParamRibbonSway * 0.13);
          [x, y] = evalBodyPoint(x, y, 1.09, true);
        } else if (id === "ribbon_R") {
          const rootX = part.meta.pivot[0] * W;
          const rootY = part.meta.pivot[1] * H;
          const tipPow = Math.pow(v, 1.35);
          x += Math.sin(v * Math.PI) * p.ParamSkirtSway * 10 + p.ParamRibbonSway * 34 * tipPow;
          y -= Math.abs(p.ParamRibbonSway) * 6.5 * tipPow;
          [x, y] = rotate2D(x, y, rootX, rootY, p.ParamRibbonSway * 0.16);
          [x, y] = evalBodyPoint(x, y, 0.96, true);
        } else if (id === "arm_R" || id === "arm_L") {
          const isLeft = id === "arm_L";
          const sideSign = isLeft ? 1 : -1;
          const shoulderX = part.meta.pivot[0] * W;
          const shoulderY = part.meta.pivot[1] * H;
          const liftParam = isLeft ? (p.ParamArmL || 0) : (p.ParamArmR || 0);
          const swingParam = isLeft ? (p.ParamArmSwingL || 0) : (p.ParamArmSwingR || 0);
          const elbowParam = isLeft ? (p.ParamElbowL || 0) : (p.ParamElbowR || 0);

          const breathSwing = (breath - 0.5) * 0.036 * -sideSign;
          const physicsSwing = p.ParamSkirtSway * 0.035 + bzRad * 0.16;

          // 1. 2.5D 前后立体摆臂（跑步/走路用）
          const fwd = Math.max(0, swingParam);
          const bwd = Math.max(0, -swingParam);
          const lowerW = Math.pow(v, 1.18);
          const forearmW = Math.pow(Math.max(0, (v - 0.34) / 0.66), 1.35);

          const perspScaleX = 1.0 + (fwd * 0.075 - bwd * 0.085) * lowerW;
          const perspScaleY = 1.0 - fwd * 0.24 * lowerW - bwd * 0.06 * lowerW;
          let lx = shoulderX + (x - shoulderX) * perspScaleX;
          let ly = shoulderY + (y - shoulderY) * perspScaleY;

          ly -= fwd * 36.0 * forearmW;
          lx -= sideSign * (fwd * 24.0 * forearmW - bwd * 6.0 * lowerW);

          // 2. 两段关节运动学（Shoulder -> Elbow -> Hand）：
          // 当 elbowParam > 0 时，前臂绕肘关节向上内折，把手掌真正举到胸前/脸旁！
          if (Math.abs(elbowParam) > 0.001) {
            // 肘关节位于整条手臂网格中段 (v ≈ 0.44)
            const handX = isLeft ? b.x + b.w * 0.85 : b.x + b.w * 0.15;
            const handY = b.y + b.h * 0.92;
            const elbowX = shoulderX + (handX - shoulderX) * 0.44;
            const elbowY = shoulderY + (handY - shoulderY) * 0.44;
            // 在 v ∈ [0.30, 0.54] 平滑过渡，避免肘部硬折撕裂
            const rawT = Math.max(0, Math.min(1, (v - 0.30) / 0.24));
            const bendW = rawT * rawT * (3 - 2 * rawT);
            // arm_R (sideSign=-1) 逆时针内折 (<0) 举到胸前；arm_L (sideSign=+1) 顺时针内折 (>0) 举到胸前
            const elbowAngle = elbowParam * 2.18 * sideSign * bendW;
            [lx, ly] = rotate2D(lx, ly, elbowX, elbowY, elbowAngle);
          }

          // 3. 肩关节整体抬举/贴身角度
          const manualAngle = liftParam * 0.56 * -sideSign;
          const cuffWeight = Math.pow(v, 1.65);
          lx += p.ParamRibbonSway * 5.0 * cuffWeight;
          [lx, ly] = rotate2D(lx, ly, shoulderX, shoulderY, breathSwing + physicsSwing + manualAngle);

          const [liveShX, liveShY] = evalBodyPoint(shoulderX, shoulderY, 1.0, true);
          const shRoll = bzRad * 0.52 * Math.min(1, 0.32 + 0.68 * calcUpperW(shoulderY));
          const [rxArm, ryArm] = rotate2D(lx - shoulderX, ly - shoulderY, 0, 0, shRoll);
          x = liveShX + rxArm;
          y = liveShY + ryArm;
        } else if (id === "leg_R" || id === "leg_L") {
          const isLeft = id === "leg_L";
          const sideSign = isLeft ? 1 : -1;
          const hipX = part.meta.pivot[0] * W;
          const hipY = part.meta.pivot[1] * H;
          const stride = isLeft ? (p.ParamLegL || 0) : (p.ParamLegR || 0);

          // 2.5D 正面垂直迈步（不左右劈叉！）：
          // 前迈(stride > 0)：膝盖以下向上提膝透视缩短 + 轻微近大；
          // 后蹬(stride < 0)：轻微远小收窄 + 脚尖略微上提透视
          const fwd = Math.max(0, stride);
          const bwd = Math.max(0, -stride);
          const lowerW = Math.pow(v, 1.05);
          const calfW = Math.pow(Math.max(0, (v - 0.28) / 0.72), 1.25);

          const scaleX = 1.0 + (fwd * 0.055 - bwd * 0.065) * lowerW;
          const scaleY = 1.0 - fwd * 0.16 * lowerW - bwd * 0.05 * lowerW;

          let lx = hipX + (x - hipX) * scaleX - sideSign * (bwd * 4.0 * calfW);
          let ly = hipY + (y - hipY) * scaleY - fwd * 22.0 * calfW - bwd * 8.0 * calfW;
          // 极轻微的自然步态内旋（仅 0.035 rad，保持双腿笔直优雅）
          [lx, ly] = rotate2D(lx, ly, hipX, hipY, stride * 0.035 * -sideSign);

          const [liveHipX, liveHipY] = evalBodyPoint(hipX, hipY, 1.0, false);
          x = liveHipX + (lx - hipX);
          y = liveHipY + (ly - hipY);
        } else if (id === "neck_shadow") {
          [x, y] = applyNeckDeform(x + ax * 4.5, y - ay * 4.5);
        } else if (id === "twintail_L" || id === "twintail_R") {
          const isLeft = id === "twintail_L";
          const rootX = part.meta.pivot[0] * W;
          const rootY = part.meta.pivot[1] * H;
          const sideSign = isLeft ? 1 : -1;
          const midW = Math.sin(v * Math.PI * 0.9);
          const tipW = Math.pow(v, 1.65);
          const asym = isLeft ? 1.06 : 0.94;
          const gravSwing = -azRad * 0.36;
          const sway1 = (p.ParamHairBack1 * 22 + p.ParamHairSide1 * 10) * asym;
          const sway2 = (p.ParamHairBack2 * 48 + p.ParamHairSide2 * 18) * asym;
          const outwardBreath = sideSign * (breath * 5.5 + Math.abs(p.ParamHairBack2) * 8.0) * tipW;
          x += sway1 * midW + sway2 * tipW + outwardBreath;
          y -= Math.abs(sway2) * 0.14 * tipW;
          [x, y] = rotate2D(x, y, rootX, rootY, p.ParamHairBack1 * 0.11 + gravSwing * Math.min(1, v * 1.4));
          const parallaxX = -0.34 + ax * sideSign * 0.08;
          [x, y] = applyHeadTransform(x, y, parallaxX, -0.22, 0.045);
        } else if (id === "butterfly_L" || id === "butterfly_R") {
          const isLeft = id === "butterfly_L";
          const bPivotX = part.meta.pivot[0] * W;
          const bPivotY = part.meta.pivot[1] * H;
          const sideSign = isLeft ? 1 : -1;
          const flutter = ((smileL + smileR) * 0.5 * 0.1 + p.ParamCatEarBounce * 0.19) * sideSign;
          const wingStretch = 1 + p.ParamCatEarBounce * 0.06;
          x = bPivotX + (x - bPivotX) * wingStretch;
          y = bPivotY + (y - bPivotY) * (1 + Math.abs(p.ParamCatEarBounce) * 0.04);
          [x, y] = rotate2D(x, y, bPivotX, bPivotY, flutter);
          [x, y] = applyHeadTransform(x, y, -0.22, 0.06, 0.05);
        } else if (id === "back_hair") {
          const [wdx, wdy] = evalCubicWarpDelta(u, v, this.warpDx, this.warpDy);
          x += wdx;
          y += wdy;
          const crownBlend = Math.min(1, v / 0.3);
          const px = 0.45 * (1 - crownBlend) + -0.35 * crownBlend;
          const py = 0.42 * (1 - crownBlend) + -0.26 * crownBlend;
          [x, y] = applyHeadTransform(x, y, px, py, 0.04);
        } else if (id === "cat_ear_L" || id === "cat_ear_R") {
          const isLeft = id === "cat_ear_L";
          const earPivotX = part.meta.pivot[0] * W;
          const earPivotY = part.meta.pivot[1] * H;
          const perk = ((smileL + smileR) * 0.5 * 0.12 + p.ParamCatEarBounce * 0.17) * (isLeft ? 1 : -1);
          const squash = 1 + p.ParamCatEarBounce * 0.055;
          y = earPivotY + (y - earPivotY) * squash;
          [x, y] = rotate2D(x, y, earPivotX, earPivotY, perk);
          const sideFactor = isLeft ? 1 : -1;
          x = earPivotX + (x - earPivotX) * (1 + ax * sideFactor * 0.09);
          [x, y] = applyHeadTransform(x, y, -0.14, 0.1, 0.05);
        } else if (id === "ear_L" || id === "ear_R") {
          const isLeft = id === "ear_L";
          const sideSign = isLeft ? 1 : -1;
          const epX = part.meta.pivot[0] * W;
          x = epX + (x - epX) * Math.max(0.62, 1 + ax * sideSign * 0.2);
          [x, y] = applyHeadTransform(x, y, -0.32, -0.18, 0.04);
        } else if (id === "face_base") {
          const [wdx, wdy] = evalCubicWarpDelta(u, v, this.warpDx, this.warpDy);
          x += wdx;
          y += wdy;
          const chinLock = 1 - Math.pow(Math.max(0, (v - 0.58) / 0.42), 1.5) * 0.68;
          [x, y] = applyHeadTransform(x, y, 0.42 * chinLock, 0.36 * chinLock, 0.055);
        } else if (id === "nose") {
          [x, y] = applyHeadTransform(x, y, 0.88, 0.78, 0.04);
        } else if (id === "eye_L_sclera" || id === "eye_R_sclera") {
          const isLeft = id === "eye_L_sclera";
          const open = isLeft ? openL : openR;
          const smile = isLeft ? smileL : smileR;
          const eyeCx = b.x + b.w * 0.5;
          const eyeCy = b.y + b.h * 0.58;
          const lidScaleY = 0.05 + Math.max(0.04, open) * 0.95;
          y = eyeCy + (y - eyeCy) * lidScaleY;
          if (smile > 0.01 && v > 0.5) {
            const arch = evalBezierPath1D(u, 0, 1.0, 1.0, 0);
            y -= smile * 4.2 * arch * ((v - 0.5) / 0.5);
          }
          const sideSign = isLeft ? 1 : -1;
          x = eyeCx + (x - eyeCx) * (1 - Math.max(0, -ax * sideSign) * 0.1);
          [x, y] = applyHeadTransform(x, y, 0.72, 0.68, 0.05);
        } else if (id === "eye_L_iris" || id === "eye_R_iris") {
          const isLeft = id === "eye_L_iris";
          const open = isLeft ? openL : openR;
          const eyeCx = b.x + b.w * 0.5;
          const eyeCy = b.y + b.h * 0.5;
          const gazeX = p.ParamEyeBallX * 9.5 + p.ParamEyeJellyX * 1.2;
          const gazeY = -p.ParamEyeBallY * 6.5 + p.ParamEyeJellyY * 1.0;
          const pupilScale = open > 1.02 ? 1 - (open - 1.02) * 0.2 : 1.0;
          const jellySquashX = 1 + p.ParamEyeJellyX * 0.038 - p.ParamEyeJellyY * 0.028;
          const jellySquashY = 1 - p.ParamEyeJellyX * 0.028 + p.ParamEyeJellyY * 0.042;
          x = eyeCx + (x - eyeCx) * pupilScale * jellySquashX + gazeX;
          y = eyeCy + (y - eyeCy) * pupilScale * jellySquashY + gazeY;
          const sideSign = isLeft ? 1 : -1;
          x = eyeCx + (x - eyeCx) * (1 - Math.max(0, -ax * sideSign) * 0.09);
          [x, y] = applyHeadTransform(x, y, 0.74, 0.69, 0.05);
        } else if (id === "eye_L_highlight_main" || id === "eye_R_highlight_main") {
          const isLeft = id === "eye_L_highlight_main";
          const open = isLeft ? openL : openR;
          const eyeCx = b.x + b.w * 0.5;
          const eyeCy = b.y + b.h * 0.5;
          const gazeX = p.ParamEyeBallX * 10.0 + p.ParamEyeJellyX * 3.6;
          const gazeY = -p.ParamEyeBallY * 6.8 + p.ParamEyeJellyY * 3.0;
          const blinkSquishY = 0.68 + Math.min(1, open) * 0.32;
          const blinkSpreadX = 1 + (1 - Math.min(1, open)) * 0.18;
          x = eyeCx + (x - eyeCx) * blinkSpreadX + gazeX;
          y = eyeCy + (y - eyeCy) * blinkSquishY + gazeY;
          const sideSign = isLeft ? 1 : -1;
          x = eyeCx + (x - eyeCx) * (1 - Math.max(0, -ax * sideSign) * 0.09);
          [x, y] = applyHeadTransform(x, y, 0.76, 0.7, 0.05);
        } else if (id === "eye_L_highlight_sub" || id === "eye_R_highlight_sub") {
          const isLeft = id === "eye_L_highlight_sub";
          const eyeCx = b.x + b.w * 0.5;
          x += p.ParamEyeBallX * 9.0 - p.ParamEyeJellyX * 1.8;
          y += -p.ParamEyeBallY * 6.0 + p.ParamEyeJellyY * 2.2;
          const sideSign = isLeft ? 1 : -1;
          x = eyeCx + (x - eyeCx) * (1 - Math.max(0, -ax * sideSign) * 0.09);
          [x, y] = applyHeadTransform(x, y, 0.75, 0.7, 0.05);
        } else if (id === "eye_L_starry" || id === "eye_R_starry") {
          const isLeft = id === "eye_L_starry";
          const eyeCx = b.x + b.w * 0.5;
          const eyeCy = b.y + b.h * 0.5;
          const twinkle = 0.62 + 0.08 * Math.sin(timeSec * 5.2 + (isLeft ? 0.8 : 0));
          const starRot = Math.sin(timeSec * 2.4 + (isLeft ? 0.5 : 0)) * 0.07;
          const gazeX = p.ParamEyeBallX * 9.6 + p.ParamEyeJellyX * 3.0;
          const gazeY = -p.ParamEyeBallY * 6.5 + p.ParamEyeJellyY * 2.6;
          x = eyeCx + (x - eyeCx) * twinkle;
          y = eyeCy + (y - eyeCy) * twinkle;
          [x, y] = rotate2D(x, y, eyeCx, eyeCy, starRot);
          x += gazeX;
          y += gazeY;
          const sideSign = isLeft ? 1 : -1;
          x = eyeCx + (x - eyeCx) * (1 - Math.max(0, -ax * sideSign) * 0.09);
          [x, y] = applyHeadTransform(x, y, 0.76, 0.7, 0.05);
        } else if (id === "eye_L_lashes_upper" || id === "eye_R_lashes_upper") {
          const isLeft = id === "eye_L_lashes_upper";
          const open = isLeft ? openL : openR;
          const smile = isLeft ? smileL : smileR;
          const eyeCx = b.x + b.w * 0.5;
          const closeAmt = Math.max(0, 1 - open);
          const wideAmt = Math.max(0, open - 1);
          const dropCurve = evalBezierPath1D(u, 0.55, 1.12, 1.12, 0.55);
          y += closeAmt * 18.0 * dropCurve - wideAmt * 4.5 * dropCurve;
          if (smile > 0.01) {
            const smileArc = evalBezierPath1D(u, 0.15, -0.45, -0.45, 0.15);
            y += smile * 3.2 * smileArc;
          }
          const wingWeight = isLeft ? Math.pow(u, 2.2) : Math.pow(1 - u, 2.2);
          y += p.ParamLashWiggle * 3.0 * wingWeight;
          x += p.ParamLashWiggle * 1.1 * wingWeight * (isLeft ? 1 : -1);
          const sideSign = isLeft ? 1 : -1;
          x = eyeCx + (x - eyeCx) * (1 - Math.max(0, -ax * sideSign) * 0.1);
          [x, y] = applyHeadTransform(x, y, 0.73, 0.69, 0.05);
        } else if (id === "eye_L_lashes_lower" || id === "eye_R_lashes_lower") {
          const isLeft = id === "eye_L_lashes_lower";
          const smile = isLeft ? smileL : smileR;
          const eyeCx = b.x + b.w * 0.5;
          const arch = evalBezierPath1D(u, 0.1, 1.0, 1.0, 0.1);
          y -= smile * 4.2 * arch;
          const sideSign = isLeft ? 1 : -1;
          x = eyeCx + (x - eyeCx) * (1 - Math.max(0, -ax * sideSign) * 0.1);
          [x, y] = applyHeadTransform(x, y, 0.72, 0.68, 0.05);
        } else if (id === "eye_L_crease" || id === "eye_R_crease") {
          const isLeft = id === "eye_L_crease";
          const open = isLeft ? openL : openR;
          const smile = isLeft ? smileL : smileR;
          const eyeCx = b.x + b.w * 0.5;
          const closeAmt = Math.max(0, 1 - open);
          const wideAmt = Math.max(0, open - 1);
          const curve = evalBezierPath1D(u, 0.5, 1.08, 1.08, 0.5);
          y += closeAmt * 11.0 * curve - wideAmt * 5.0 * curve - smile * 1.8 * curve;
          const sideSign = isLeft ? 1 : -1;
          x = eyeCx + (x - eyeCx) * (1 - Math.max(0, -ax * sideSign) * 0.1);
          [x, y] = applyHeadTransform(x, y, 0.74, 0.7, 0.05);
        } else if (id === "eye_L_closed" || id === "eye_R_closed") {
          const isLeft = id === "eye_L_closed";
          const smile = isLeft ? smileL : smileR;
          const eyeCx = b.x + b.w * 0.5;
          const arch = evalBezierPath1D(u, 0.1, 1.1, 1.1, 0.1);
          y += (0.55 - smile) * 6.0 * arch;
          const sideSign = isLeft ? 1 : -1;
          x = eyeCx + (x - eyeCx) * (1 - Math.max(0, -ax * sideSign) * 0.1);
          [x, y] = applyHeadTransform(x, y, 0.73, 0.69, 0.05);
        } else if (id === "brow_L" || id === "brow_R") {
          const isLeft = id === "brow_L";
          const browY = isLeft ? p.ParamBrowLY : p.ParamBrowRY;
          const browAngle = isLeft ? p.ParamBrowLAngle : p.ParamBrowRAngle;
          const browForm = isLeft ? p.ParamBrowLForm : p.ParamBrowRForm;
          const cx = b.x + b.w * 0.5;
          const cy = b.y + b.h * 0.5;
          const archCurve = evalBezierPath1D(u, -0.3, 1.0, 1.0, -0.3);
          y -= browForm * 3.8 * archCurve;
          const angleRad = browAngle * 0.22 * (isLeft ? -1 : 1);
          [x, y] = rotate2D(x, y, cx, cy, angleRad);
          y -= browY * 10.5;
          [x, y] = applyHeadTransform(x, y, 0.76, 0.74, 0.05);
        } else if (id === "mouth_closed") {
          const cx = b.x + b.w * 0.5;
          const cornerCurve = evalBezierPath1D(u, 1.0, -0.15, -0.15, 1.0);
          const widthFactor = Math.max(0.45, 0.92 + mouthForm * 0.22 - mouthPucker * 0.36);
          x = cx + (x - cx) * widthFactor + mouthShiftX;
          y -= mouthForm * 5.0 * cornerCurve;
          y -= mouthX * (u - 0.5) * 6.0;
          [x, y] = applyHeadTransform(x, y, 0.76, 0.7, 0.05);
        } else if (id === "mouth_pout") {
          const cx = b.x + b.w * 0.5;
          const cy = b.y + b.h * 0.5;
          const poutScaleX = 0.72 + mouthFunnel * 0.4 - mouthPucker * 0.2;
          const poutScaleY = 0.52 + mouthOpen * 0.68 + mouthFunnel * 0.16 - mouthPucker * 0.14;
          x = cx + (x - cx) * poutScaleX + mouthShiftX * 0.85;
          y = cy + (y - cy) * poutScaleY;
          [x, y] = applyHeadTransform(x, y, 0.77, 0.71, 0.05);
        } else if (id === "mouth_cavity" || id === "mouth_lip_open") {
          const cx = b.x + b.w * 0.5;
          const topY = b.y + b.h * 0.24;
          const cornerLift = evalBezierPath1D(u, 1.0, 0.0, 0.0, 1.0) * (1 - v * 0.65);
          x = cx + (x - cx) * Math.max(0.42, mouthScaleX) + mouthShiftX;
          y = topY + (y - topY) * mouthScaleY - mouthForm * 4.2 * cornerLift;
          y -= mouthX * (u - 0.5) * 4.8;
          [x, y] = applyHeadTransform(x, y, 0.76, 0.7, 0.05);
        } else if (id === "mouth_teeth") {
          const cx = b.x + b.w * 0.5;
          const topY = b.y + b.h * 0.22;
          x = cx + (x - cx) * Math.max(0.55, mouthScaleX * 0.92) + mouthShiftX * 0.85;
          y = topY + (y - topY) * (0.55 + mouthOpen * 0.45) - mouthForm * 1.5;
          [x, y] = applyHeadTransform(x, y, 0.76, 0.7, 0.05);
        } else if (id === "mouth_tongue") {
          const cx = b.x + b.w * 0.5;
          const topY = b.y + b.h * 0.15;
          x = cx + (x - cx) * Math.max(0.5, mouthScaleX * 0.95) + mouthShiftX * 0.8;
          y = topY + (y - topY) * (0.38 + mouthOpen * 0.8) + mouthOpen * 3.2 + mouthPucker * 2.2;
          [x, y] = applyHeadTransform(x, y, 0.76, 0.7, 0.05);
        } else if (id === "hair_side_R" || id === "hair_side_L") {
          const isLeft = id === "hair_side_L";
          const rootX = part.meta.pivot[0] * W;
          const rootY = part.meta.pivot[1] * H;
          const midW = Math.sin(v * Math.PI * 0.85);
          const tipW = Math.pow(v, 1.75);
          const asym = isLeft ? 1.05 : 0.95;
          const swayX = (p.ParamHairSide1 * 15 * midW + p.ParamHairSide2 * 30 * tipW) * asym;
          const liftY = -Math.abs(p.ParamHairSide2) * 6.0 * tipW;
          x += swayX;
          y += liftY;
          [x, y] = rotate2D(x, y, rootX, rootY, p.ParamHairSide1 * 0.07);
          const sideSign = isLeft ? 1 : -1;
          const parallaxX = 0.76 + ax * sideSign * 0.12;
          [x, y] = applyHeadTransform(x, y, parallaxX, 0.76, 0.05);
        } else if (id === "hair_bangs") {
          const tipW = Math.pow(Math.max(0, (v - 0.18) / 0.82), 1.65);
          x += p.ParamHairFront * 15 * tipW;
          y -= Math.abs(p.ParamHairFront) * 2.8 * tipW;
          [x, y] = applyHeadTransform(x, y, 0.88, 0.82, 0.05);
        } else if (id === "headband") {
          [x, y] = applyHeadTransform(x, y, 0.84, 0.8, 0.045);
        } else if (id === "ahoge") {
          const rootX = part.meta.pivot[0] * W;
          const rootY = part.meta.pivot[1] * H;
          const tipFlex = 1 - v;
          y = rootY + (y - rootY) * (1 + p.ParamCatEarBounce * 0.085);
          x += p.ParamAhoge * 11 * tipFlex * tipFlex;
          [x, y] = rotate2D(x, y, rootX, rootY, p.ParamAhoge * 0.36);
          [x, y] = applyHeadTransform(x, y, 0.72, 0.88, 0.04);
        } else if (part.meta.group === "head" || part.meta.group === "face" || part.meta.group === "hair" || part.meta.group === "accessory") {
          [x, y] = applyHeadTransform(x, y, 0.65, 0.6, 0.05);
        } else {
          [x, y] = evalBodyPoint(x, y, 1.0, true);
        }

        dst[i] = x;
        dst[i + 1] = y;
      }

      return { opacity, ledGlow, cheekBlush, sparkleBoost };
    }

    drawPartMesh(part, opacity, ledGlow, cheekBlush, sparkleBoost, mode, offsetX = 0, offsetY = 0) {
      const gl = this.gl;
      gl.bindBuffer(gl.ARRAY_BUFFER, part.vertexBuffer);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, part.deformedPositions);
      gl.enableVertexAttribArray(0);
      gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);

      gl.bindBuffer(gl.ARRAY_BUFFER, part.uvBuffer);
      gl.enableVertexAttribArray(1);
      gl.vertexAttribPointer(1, 2, gl.FLOAT, false, 0, 0);

      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, part.texture);
      gl.uniform1i(this.uTex, 0);
      gl.uniform2f(this.uOffsetPx, offsetX, offsetY);
      gl.uniform1f(this.uOpacity, opacity);
      gl.uniform1f(this.uAlphaCutoff, 0.32);
      gl.uniform1f(this.uLedGlow, ledGlow);
      gl.uniform1f(this.uCheekBlush, cheekBlush);
      gl.uniform1f(this.uSparkleBoost, sparkleBoost);
      gl.uniform1i(this.uMode, mode);

      if (mode === 1) {
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, part.wireIndexBuffer);
        gl.drawElements(gl.LINES, part.wireIndexCount, gl.UNSIGNED_SHORT, 0);
      } else {
        gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, part.indexBuffer);
        gl.drawElements(gl.TRIANGLES, part.indexCount, gl.UNSIGNED_SHORT, 0);
      }
    }

    render(params, options) {
      const gl = this.gl;
      const manifest = this.manifest;
      if (!manifest || this.parts.length === 0) return;

      const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
      const displayW = Math.max(1, Math.floor(this.canvas.clientWidth * dpr));
      const displayH = Math.max(1, Math.floor(this.canvas.clientHeight * dpr));
      if (this.canvas.width !== displayW || this.canvas.height !== displayH) {
        this.canvas.width = displayW;
        this.canvas.height = displayH;
      }

      gl.viewport(0, 0, displayW, displayH);
      gl.clearStencil(0);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.STENCIL_BUFFER_BIT);

      gl.useProgram(this.program);
      gl.uniform2f(this.uCanvasSize, manifest.canvasWidth, manifest.canvasHeight);
      gl.uniform2f(this.uViewportSize, displayW, displayH);
      gl.uniform1f(this.uZoom, options.zoom);
      gl.uniform2f(this.uPan, options.panX, options.panY);

      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);

      const timeSec = performance.now() / 1000;
      const states = new Map();
      for (const part of this.parts) {
        states.set(part.meta.id, this.deformPart(part, params, manifest, timeSec));
      }

      const axNorm = params.ParamAngleX / 30;
      const bangsPart = this.partMap.get("hair_bangs");

      for (const part of this.parts) {
        if (!part.meta.visible) continue;
        const st = states.get(part.meta.id);
        if (!st || st.opacity <= 0.004) continue;

        if (part.meta.clipBy) {
          const maskPart = this.partMap.get(part.meta.clipBy);
          const maskState = maskPart ? states.get(maskPart.meta.id) : null;
          if (maskPart && maskPart.meta.visible && maskState && maskState.opacity > 0.01) {
            gl.enable(gl.STENCIL_TEST);
            gl.clear(gl.STENCIL_BUFFER_BIT);
            gl.colorMask(false, false, false, false);
            gl.stencilFunc(gl.ALWAYS, 1, 0xff);
            gl.stencilOp(gl.KEEP, gl.KEEP, gl.REPLACE);
            this.drawPartMesh(maskPart, 1, 0, 0, 0, 2);

            gl.colorMask(true, true, true, true);
            gl.stencilFunc(gl.EQUAL, 1, 0xff);
            gl.stencilOp(gl.KEEP, gl.KEEP, gl.KEEP);
            this.drawPartMesh(part, st.opacity, st.ledGlow, st.cheekBlush, st.sparkleBoost, 0);
            gl.disable(gl.STENCIL_TEST);
          }
        } else {
          this.drawPartMesh(part, st.opacity, st.ledGlow, st.cheekBlush, st.sparkleBoost, 0);
        }

        if (part.meta.id === "face_base" && bangsPart && bangsPart.meta.visible) {
          gl.enable(gl.STENCIL_TEST);
          gl.clear(gl.STENCIL_BUFFER_BIT);
          gl.colorMask(false, false, false, false);
          gl.stencilFunc(gl.ALWAYS, 1, 0xff);
          gl.stencilOp(gl.KEEP, gl.KEEP, gl.REPLACE);
          this.drawPartMesh(part, 1, 0, 0, 0, 2);

          gl.colorMask(true, true, true, true);
          gl.stencilFunc(gl.EQUAL, 1, 0xff);
          gl.stencilOp(gl.KEEP, gl.KEEP, gl.KEEP);
          this.drawPartMesh(bangsPart, 0.2 * bangsPart.meta.opacity, 0, 0, 0, 3, -axNorm * 4.5, 11);
          gl.disable(gl.STENCIL_TEST);
        }

        if (part.meta.id === "hair_bangs") {
          gl.enable(gl.STENCIL_TEST);
          gl.clear(gl.STENCIL_BUFFER_BIT);
          gl.colorMask(false, false, false, false);
          gl.stencilFunc(gl.ALWAYS, 1, 0xff);
          gl.stencilOp(gl.KEEP, gl.KEEP, gl.REPLACE);
          this.drawPartMesh(part, 1, 0, 0, 0, 2);

          gl.colorMask(true, true, true, true);
          gl.stencilFunc(gl.EQUAL, 1, 0xff);
          gl.stencilOp(gl.KEEP, gl.KEEP, gl.KEEP);

          const lashThroughIds = [
            "eye_R_lashes_upper",
            "eye_L_lashes_upper",
            "eye_R_crease",
            "eye_L_crease",
            "eye_R_closed",
            "eye_L_closed",
          ];
          for (const tid of lashThroughIds) {
            const tp = this.partMap.get(tid);
            const tst = tp ? states.get(tid) : null;
            if (tp && tp.meta.visible && tst && tst.opacity > 0.02) {
              this.drawPartMesh(tp, tst.opacity * 0.28, 0, 0, 0, 0);
            }
          }

          for (const bid of ["brow_R", "brow_L"]) {
            const bp = this.partMap.get(bid);
            const bst = bp ? states.get(bid) : null;
            if (bp && bp.meta.visible && bst && bst.opacity > 0.02) {
              this.drawPartMesh(bp, bst.opacity * 0.68, 0, 0, 0, 0);
            }
          }

          gl.disable(gl.STENCIL_TEST);
        }
      }

      if (options.showMeshWireframe) {
        gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
        for (const part of this.parts) {
          if (!part.meta.visible) continue;
          const st = states.get(part.meta.id);
          if (!st || st.opacity <= 0.05) continue;
          this.drawPartMesh(part, 0.45, 0, 0, 0, 1);
        }
      }
    }

    dispose() {
      this.disposed = true;
      const gl = this.gl;
      if (gl) {
        try {
          for (const p of this.parts) {
            gl.deleteTexture(p.texture);
            gl.deleteBuffer(p.vertexBuffer);
            gl.deleteBuffer(p.uvBuffer);
            gl.deleteBuffer(p.indexBuffer);
            gl.deleteBuffer(p.wireIndexBuffer);
          }
          if (this.program) {
            gl.deleteProgram(this.program);
          }
          const loseExt = gl.getExtension("WEBGL_lose_context");
          if (loseExt) {
            loseExt.loseContext();
          }
        } catch {
          // ignore if context already lost
        }
      }
      this.parts = [];
      this.partMap.clear();
      this.manifest = null;
      if (this.canvas) {
        this.canvas.width = 0;
        this.canvas.height = 0;
      }
    }
  }

  // =========================================================================
  // 程序化动作库（覆盖手部、头部、走路/跑步循环步态与全身互动，所有角色通用）
  // =========================================================================
  const MOTION_PRESETS = [
    { id: "wave", nameZh: "挥手", accent: "#38bdf8", duration: 2.3, loop: false },
    { id: "cheer", nameZh: "举手", accent: "#fbbf24", duration: 2.1, loop: false },
    { id: "walk", nameZh: "走路", accent: "#34d399", duration: 1.15, loop: true },
    { id: "run", nameZh: "跑步", accent: "#fb7185", duration: 0.68, loop: true },
    { id: "nod", nameZh: "点头", accent: "#60a5fa", duration: 1.5, loop: false },
    { id: "shake", nameZh: "摇头", accent: "#f87171", duration: 1.7, loop: false },
    { id: "tilt", nameZh: "歪头", accent: "#a78bfa", duration: 2.0, loop: false },
    { id: "shy", nameZh: "害羞", accent: "#f472b6", duration: 2.3, loop: false },
  ];

  class Live2DMotionPlayer {
    constructor() {
      this.activeId = null;
      this.elapsed = 0;
      this.duration = 0;
      this.loop = false;
      this.overrides = {};
    }

    setOverrides(map) {
      this.overrides = map && typeof map === "object" ? map : {};
    }

    getOverride(id) {
      const ov = this.overrides && this.overrides[id];
      return ov && typeof ov === "object" ? ov : {};
    }

    play(motionId) {
      const preset = MOTION_PRESETS.find((m) => m.id === motionId);
      if (!preset) return null;
      const ov = this.getOverride(preset.id);
      const isLoop = typeof ov.loop === "boolean" ? ov.loop : Boolean(preset.loop);
      // 再次点击正在播放的循环动作（走路/跑步）则优雅停止
      if (isLoop && this.activeId === preset.id) {
        this.stop();
        return null;
      }
      this.activeId = preset.id;
      this.elapsed = 0;
      this.duration = Math.max(0.2, Number(ov.duration) || preset.duration);
      this.loop = isLoop;
      return preset;
    }

    stop() {
      this.activeId = null;
      this.elapsed = 0;
      this.duration = 0;
      this.loop = false;
    }

    isPlaying() {
      return Boolean(this.activeId);
    }

    apply(dt, params) {
      if (!this.activeId) return null;
      const ov = this.getOverride(this.activeId);
      const speed = Math.max(0.25, Math.min(3.0, Number(ov.speed) || 1.0));
      const amp = Math.max(0.1, Math.min(2.5, Number(ov.amp) || 1.0));
      this.elapsed += dt * speed;
      if (!this.loop && this.elapsed >= this.duration) {
        this.activeId = null;
        return null;
      }

      const t = this.elapsed;
      let env = 1.0;
      let u = 0;
      if (this.loop) {
        u = (t % this.duration) / this.duration;
        const envIn = Math.min(1, t / 0.25);
        env = envIn * envIn * (3 - 2 * envIn) * amp;
      } else {
        u = t / this.duration;
        const envIn = Math.min(1, u / 0.16);
        const envOut = Math.min(1, (1 - u) / 0.22);
        env = envIn * envIn * (3 - 2 * envIn) * (envOut * envOut * (3 - 2 * envOut)) * amp;
      }

      const id = this.activeId;
      if (id === "wave") {
        // 真正的胸前挥手：大臂自然贴在身侧微抬，手肘向上内折把小臂与手掌举到胸前/锁骨旁左右轻摆！
        const waveOsc = Math.sin(t * 9.5);
        params.ParamArmR += -0.18 * env;
        params.ParamElbowR += (1.02 + waveOsc * 0.15) * env;
        params.ParamArmL += -0.22 * env;
        params.ParamAngleZ += (11 + waveOsc * 2.2) * env;
        params.ParamAngleX += 5 * env;
        params.ParamBodyAngleZ += 3.5 * env;
        params.ParamBounceY += Math.abs(waveOsc) * 0.12 * env;
        params.ParamEyeLSmile = Math.max(params.ParamEyeLSmile, 0.72 * env);
        params.ParamEyeRSmile = Math.max(params.ParamEyeRSmile, 0.72 * env);
        params.ParamMouthForm = Math.max(params.ParamMouthForm, 0.85 * env);
        params.ParamMouthOpenY = Math.max(params.ParamMouthOpenY, 0.34 * Math.abs(waveOsc) * env);
        params.ParamCheek = Math.max(params.ParamCheek, 0.52 * env);
      } else if (id === "cheer") {
        // 双手曲肘举到胸前/脸颊两侧欢呼 + 开心轻跳 + 星星眼
        const hop = Math.abs(Math.sin(u * Math.PI * 2));
        const sway = Math.sin(t * 10);
        params.ParamArmL += 0.25 * env;
        params.ParamArmR += 0.25 * env;
        params.ParamElbowL += (1.05 + sway * 0.1) * env;
        params.ParamElbowR += (1.05 - sway * 0.1) * env;
        params.ParamBounceY += hop * 0.65 * env;
        params.ParamLegL += hop * 0.2 * env;
        params.ParamLegR += hop * 0.2 * env;
        params.ParamAngleY += 9 * hop * env;
        params.ParamBodyAngleY += 4.5 * hop * env;
        params.ParamEyeStarry = Math.max(params.ParamEyeStarry, 0.95 * env);
        params.ParamEyeLSmile = Math.max(params.ParamEyeLSmile, 0.75 * env);
        params.ParamEyeRSmile = Math.max(params.ParamEyeRSmile, 0.75 * env);
        params.ParamMouthOpenY = Math.max(params.ParamMouthOpenY, 0.65 * env);
        params.ParamMouthForm = Math.max(params.ParamMouthForm, 0.9 * env);
        params.ParamCheek = Math.max(params.ParamCheek, 0.7 * env);
      } else if (id === "walk") {
        // 自然散步（循环）：双臂先自然贴身下垂，再做 2.5D 前后摆臂；双腿垂直交替提膝迈步
        const phase = u * Math.PI * 2;
        const s = Math.sin(phase);
        const bounce = Math.abs(Math.cos(phase));
        params.ParamLegL += s * 0.72 * env;
        params.ParamLegR += -s * 0.72 * env;
        // A-pose 手臂微微下垂贴近身体两侧，不再外张扇翅膀
        params.ParamArmL += -0.26 * env;
        params.ParamArmR += -0.26 * env;
        // 前后立体摆臂（与双腿反相位）
        params.ParamArmSwingL += -s * 0.68 * env;
        params.ParamArmSwingR += s * 0.68 * env;
        params.ParamBounceY += (bounce * 0.36 - 0.1) * env;
        params.ParamBodyAngleZ += s * 2.6 * env;
        params.ParamBodyAngleX += s * 4.8 * env;
        params.ParamAngleZ += -s * 2.5 * env;
        params.ParamAngleY += (bounce * 3.5 - 1.5) * env;
        params.ParamEyeLSmile = Math.max(params.ParamEyeLSmile, 0.25 * env);
        params.ParamEyeRSmile = Math.max(params.ParamEyeRSmile, 0.25 * env);
      } else if (id === "run") {
        // 元气跑步（循环）：双臂贴身自然曲肘前后大幅摆臂 + 双腿高频垂直提膝迈步 + 弹跳与头发飞扬
        const phase = u * Math.PI * 2;
        const s = Math.sin(phase);
        const bounce = Math.abs(Math.cos(phase));
        params.ParamLegL += s * 1.15 * env;
        params.ParamLegR += -s * 1.15 * env;
        // 双臂自然收向身侧（不左右乱摇！）
        params.ParamArmL += -0.34 * env;
        params.ParamArmR += -0.34 * env;
        // 强烈的前后曲肘摆臂（带微前倾常态偏移）
        params.ParamArmSwingL += (-s * 1.15 + 0.28) * env;
        params.ParamArmSwingR += (s * 1.15 + 0.28) * env;
        params.ParamBounceY += (bounce * 0.82 - 0.2) * env;
        params.ParamBodyAngleY += -4.0 * env;
        params.ParamBodyAngleZ += s * 4.5 * env;
        params.ParamBodyAngleX += s * 8.5 * env;
        params.ParamAngleZ += -s * 4.5 * env;
        params.ParamAngleY += (bounce * 6.5 - 3.0) * env;
        params.ParamMouthOpenY = Math.max(params.ParamMouthOpenY, (0.24 + bounce * 0.18) * env);
        params.ParamCheek = Math.max(params.ParamCheek, 0.55 * env);
      } else if (id === "nod") {
        const nodWave = -Math.abs(Math.sin(u * Math.PI * 2));
        params.ParamAngleY += nodWave * 21 * env;
        params.ParamBodyAngleY += nodWave * 4.5 * env;
        params.ParamEyeLSmile = Math.max(params.ParamEyeLSmile, 0.45 * env);
        params.ParamEyeRSmile = Math.max(params.ParamEyeRSmile, 0.45 * env);
        params.ParamMouthForm = Math.max(params.ParamMouthForm, 0.5 * env);
      } else if (id === "shake") {
        const osc = Math.sin(u * Math.PI * 3.5);
        params.ParamAngleX += osc * 25 * env;
        params.ParamAngleZ += -osc * 8 * env;
        params.ParamBodyAngleX += osc * 5 * env;
        params.ParamEyeBallX += -osc * 0.45 * env;
        params.ParamBrowLAngle -= 0.35 * env;
        params.ParamBrowRAngle -= 0.35 * env;
        params.ParamMouthForm = Math.min(params.ParamMouthForm, -0.35 * env);
      } else if (id === "tilt") {
        const hold = Math.sin(u * Math.PI);
        params.ParamAngleZ += 23 * hold * env;
        params.ParamAngleX += -8 * hold * env;
        params.ParamAngleY += 6 * hold * env;
        params.ParamBodyAngleZ += 7.5 * hold * env;
        params.ParamArmR += 0.32 * hold * env;
        params.ParamArmL += -0.15 * hold * env;
        params.ParamEyeBallX += 0.35 * hold * env;
        params.ParamEyeBallY += 0.25 * hold * env;
        params.ParamEyeStarry = Math.max(params.ParamEyeStarry, 0.8 * env);
        params.ParamEyeLOpen = Math.min(params.ParamEyeLOpen, 1 - 0.85 * Math.pow(hold, 2));
        params.ParamEyeLSmile = Math.max(params.ParamEyeLSmile, 0.85 * env);
        params.ParamMouthForm = Math.max(params.ParamMouthForm, 0.72 * env);
        params.ParamCheek = Math.max(params.ParamCheek, 0.6 * env);
      } else if (id === "shy") {
        const sway = Math.sin(t * 4.2);
        params.ParamAngleY += -18 * env;
        params.ParamAngleX += (12 + sway * 5) * env;
        params.ParamAngleZ += (-9 + sway * 4) * env;
        params.ParamBodyAngleZ += sway * 4.5 * env;
        params.ParamBodyAngleY += -4.5 * env;
        params.ParamArmL += -0.25 * env;
        params.ParamArmR += -0.25 * env;
        params.ParamElbowL += 0.72 * env;
        params.ParamElbowR += 0.72 * env;
        params.ParamEyeBallX += -0.65 * env;
        params.ParamEyeBallY += 0.45 * env;
        params.ParamCheek = Math.max(params.ParamCheek, 1.0 * env);
        params.ParamCheekPuff = Math.max(params.ParamCheekPuff, 0.82 * env);
        params.ParamMouthPucker = Math.max(params.ParamMouthPucker, 0.75 * env);
        params.ParamBrowLAngle += 0.45 * env;
        params.ParamBrowRAngle += 0.45 * env;
      }

      return this.activeId;
    }
  }

  window.Live2DEngine = {
    PARAM_DEFINITIONS,
    EXPRESSION_PRESETS,
    MOTION_PRESETS,
    createDefaultParams,
    Live2DPhysicsEngine,
    Live2DMotionPlayer,
    Live2DWebGLRenderer,
  };
})();
