(() => {
  const canvas = document.getElementById('fx');
  const ctx = canvas.getContext('2d');
  let w = 0, h = 0, dpr = Math.min(window.devicePixelRatio || 1, 2);
  let particles = [];
  const COUNT = 90;

  function resize() {
    w = window.innerWidth;
    h = window.innerHeight;
    canvas.width = Math.floor(w * dpr);
    canvas.height = Math.floor(h * dpr);
    canvas.style.width = w + 'px';
    canvas.style.height = h + 'px';
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  }

  function rand(min, max) { return Math.random() * (max - min) + min; }

  function makeParticle(randomY = true) {
    const x = rand(-40, w + 40);
    return {
      x,
      y: randomY ? rand(0, h + 40) : h + rand(10, 120),
      r: rand(1.5, 5.5),
      vx: rand(-0.5, 0.5),
      vy: rand(-1.8, -0.5),
      life: rand(0.4, 1),
      maxLife: rand(0.7, 1),
      hue: rand(12, 42),
      alpha: rand(0.15, 0.55),
      flicker: rand(0.01, 0.03)
    };
  }

  function init() {
    particles = [];
    for (let i = 0; i < COUNT; i++) particles.push(makeParticle(true));
  }

  function draw() {
    ctx.clearRect(0, 0, w, h);

    // soft warm glow at top-right / hero area
    const g = ctx.createRadialGradient(w * 0.72, h * 0.28, 20, w * 0.72, h * 0.28, Math.max(260, w * 0.25));
    g.addColorStop(0, 'rgba(255, 170, 80, 0.18)');
    g.addColorStop(0.35, 'rgba(255, 110, 40, 0.10)');
    g.addColorStop(1, 'rgba(255, 110, 40, 0)');
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, w, h);

    for (let i = 0; i < particles.length; i++) {
      const p = particles[i];
      p.x += p.vx + Math.sin((p.y + i) * 0.01) * 0.25;
      p.y += p.vy;
      p.life -= p.flicker;
      p.alpha *= 0.998;

      if (p.life <= 0 || p.y < -40 || p.alpha < 0.03) {
        particles[i] = makeParticle(false);
        continue;
      }

      const a = Math.max(0, Math.min(1, p.life)) * p.alpha;
      const grad = ctx.createRadialGradient(p.x, p.y, 0, p.x, p.y, p.r * 4);
      grad.addColorStop(0, `hsla(${p.hue}, 100%, 70%, ${a})`);
      grad.addColorStop(0.4, `hsla(${p.hue + 8}, 100%, 55%, ${a * 0.7})`);
      grad.addColorStop(1, `hsla(${p.hue + 15}, 100%, 45%, 0)`);
      ctx.fillStyle = grad;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r * 4, 0, Math.PI * 2);
      ctx.fill();

      // ember core
      ctx.fillStyle = `hsla(${p.hue}, 100%, 82%, ${a * 0.9})`;
      ctx.beginPath();
      ctx.arc(p.x, p.y, p.r * 0.5, 0, Math.PI * 2);
      ctx.fill();
    }

    requestAnimationFrame(draw);
  }

  window.addEventListener('resize', resize);
  resize();
  init();
  draw();
})();
