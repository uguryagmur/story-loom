// The threads of the first screen: they run in loosely, weave, and become the lines of the open
// book of the logo. Drawn on a canvas; without JavaScript the page shows the logo instead.
(() => {
  const hero = document.querySelector(".hero");
  const place = hero.querySelector(".hero-book");
  const canvas = hero.querySelector("canvas");
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  document.documentElement.classList.add("threads");

  const COLORS = ["#E0B95A", "#5FBE97", "#E08A74", "#7FB0E6", "#BB95D6", "#E59AB8", "#5EC2CC"];
  const PAGE = COLORS.length;
  const STEP = 3;
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const mouse = { x: 0, y: 0, force: 0, wanted: 0 };
  let width, height, scale, middle, top, line, left, shapes, low;

  const smooth = (v) => { const t = Math.min(1, Math.max(0, v)); return t * t * (3 - 2 * t); };
  const mix = (a, b, t) => a + (b - a) * t;

  // One line of the left page as in the logo, on its 1024 × 1024 square: from the edge of the
  // page over a gentle hill down across the spine.
  function pageLine(k) {
    const d = (k * 2.6) / (PAGE - 1);
    const p = [[146, 404 + 88 * d], [330, 342 + 88 * d], [462, 494 + 74 * d], [712 - 40 * d, 704 + 49 * d]];
    const points = [];
    for (let i = 0; i <= 60; i++) {
      const t = i / 60, u = 1 - t;
      const at = (c) => u * u * u * p[0][c] + 3 * u * u * t * p[1][c] + 3 * u * t * t * p[2][c] + t * t * t * p[3][c];
      points.push([(at(0) - 512) * scale, top + at(1) * scale]);
    }
    return points;
  }

  function measure() {
    const outer = hero.getBoundingClientRect(), box = place.getBoundingClientRect();
    const sharp = Math.min(2, devicePixelRatio || 1);
    width = outer.width;
    height = outer.height;
    canvas.width = width * sharp;
    canvas.height = height * sharp;
    ctx.setTransform(sharp, 0, 0, sharp, 0, 0);
    scale = Math.min(box.width / 740, box.height / 720);
    middle = box.left - outer.left + box.width / 2;
    top = box.top - outer.top + box.height / 2 - 512 * scale;
    line = Math.max(3.5, 11 * scale);
    left = middle - 366 * scale;
    shapes = COLORS.map((_, k) => pageLine(k));

    // Beside the text the threads come in below it, and climb to the page behind its end.
    const words = hero.querySelector(".hero-text p").getBoundingClientRect();
    const end = hero.querySelector(".actions").getBoundingClientRect().bottom - outer.top;
    const beside = words.right < box.left + box.width / 2;
    const band = beside ? Math.max(60, (height - end) / 2 - 22) : 150 * scale;
    const climb = beside ? Math.max(160 * scale, left - (words.right - outer.left) + 120) : left;
    low = { y: beside ? height - band - 8 : top + 540 * scale, band, climb, start: beside ? climb * 0.8 : 0 };
  }

  // The height of a thread at a distance from the spine, measured towards its own page.
  function heightAt(k, out, time, side) {
    const shape = shapes[k], edge = -shape[0][0];
    if (out < edge) {
      const x = -out;
      let i = 1;
      while (i < shape.length && shape[i][0] < x) i++;
      if (i === shape.length) return NaN;
      const [a, b] = [shape[i - 1], shape[i]];
      return mix(a[1], b[1], (x - a[0]) / (b[0] - a[0]));
    }
    const away = out - edge, reach = 100 * scale;
    const slope = (shape[0][1] - shape[1][1]) / (shape[1][0] - shape[0][0]);
    const page = shape[0][1] + slope * away * Math.exp(-away / reach);
    // Every other thread swings against its neighbours, so that they cross like warp and weft.
    const swing = (k % 2 ? 1 : -1) * (1 + 0.14 * Math.sin(k * 2.1 + time * 0.31));
    const wave = swing * Math.sin(away / (84 * scale) + 0.22 * Math.sin(k * 1.7 + time * 0.4) - time * 0.12);
    if (side < 0) return page + smooth(away / (260 * scale)) * wave * 40 * scale;
    const loose = smooth((away - low.start) / (220 * scale));
    const below = low.y + (k - (PAGE - 1) / 2) * low.band * mix(0.24, 0.1, loose);
    return mix(page, below, smooth(away / low.climb)) + loose * wave * low.band * 0.5;
  }

  function threads(time, shown) {
    const all = [];
    const count = Math.ceil(width / STEP) + 1;
    for (const side of [1, -1]) {
      for (let k = 0; k < PAGE; k++) {
        const ys = new Float32Array(count);
        for (let i = 0; i < count; i++) {
          const x = i * STEP, out = (middle - x) * side;
          let y = heightAt(k, out, time, side);
          const seen = side === 1 ? x < shown * width : x > width - shown * width;
          if (!seen) y = NaN;
          if (mouse.force > 0.01) {
            const dx = (x - mouse.x) / 90, dy = y - mouse.y;
            y += mouse.force * 26 * Math.exp(-dx * dx - (dy * dy) / 5000) * Math.sign(dy || 1);
          }
          ys[i] = y;
        }
        all.push({ k, side, ys, paint: paint(k, side) });
      }
    }
    return all;
  }

  // From the colour of the thread to the gold of the page.
  function paint(k, side) {
    const edge = middle - side * 366 * scale;
    const g = ctx.createLinearGradient(edge - side * 260 * scale, 0, middle + side * 170 * scale, 0);
    g.addColorStop(0, COLORS[k]);
    g.addColorStop(0.55, "#D9B45F");
    g.addColorStop(1, "#F3D98B");
    return g;
  }

  function stroke(thread, from, to) {
    ctx.beginPath();
    let on = false;
    for (let i = Math.max(0, from); i <= Math.min(thread.ys.length - 1, to); i++) {
      const y = thread.ys[i];
      if (Number.isNaN(y)) { on = false; continue; }
      if (on) ctx.lineTo(i * STEP, y); else ctx.moveTo(i * STEP, y);
      on = true;
    }
    ctx.stroke();
  }

  // Where two threads cross, one goes over the other: it gets a gap around it and is drawn again.
  function cross(a, b) {
    let nth = 0;
    const count = a.ys.length;
    for (let n = 1; n < count; n++) {
      // Counted from the page outwards, because there the threads stand still.
      const i = a.side === 1 ? count - n : n;
      const before = a.ys[i - 1] - b.ys[i - 1], after = a.ys[i] - b.ys[i];
      if (Number.isNaN(before + after) || before * after > 0 || before === after) continue;
      const over = (a.k + b.k + (a.side === b.side ? nth++ : 0)) % 2 ? a : b;
      const under = over === a ? b : a;
      // As far as the two are closer than the gap; longer where they cross at a flat angle.
      const clear = (n, way) => {
        while (n > 0 && n < count - 1) {
          const steep = (under.ys[n] - under.ys[n - way]) / STEP;
          if (!(Math.abs(a.ys[n] - b.ys[n]) < line * Math.hypot(1, steep))) break;
          n += way;
        }
        return n;
      };
      const from = clear(i - 1, -1), to = clear(i, 1);
      ctx.globalCompositeOperation = "destination-out";
      ctx.lineWidth = line * 1.9;
      ctx.strokeStyle = "#000";
      stroke(over, from, to);
      ctx.globalCompositeOperation = "source-over";
      ctx.lineWidth = line;
      ctx.strokeStyle = over.paint;
      stroke(over, from - 1, to + 1);
    }
  }

  // The shuttle of this loom is the nib of a pen, with its hole and its slit.
  function nib(time, scrolled) {
    ctx.save();
    ctx.translate(middle, top + Math.sin(time * 0.7) * 5 * scale + scrolled * 50 * scale);
    ctx.scale(scale, scale);
    const g = ctx.createLinearGradient(-60, 176, 60, 462);
    g.addColorStop(0, "#F3D98B");
    g.addColorStop(1, "#D0A146");
    ctx.fillStyle = g;
    ctx.beginPath();
    ctx.moveTo(0, 176);
    ctx.bezierCurveTo(78, 226, 78, 340, 0, 462);
    ctx.bezierCurveTo(-78, 340, -78, 226, 0, 176);
    ctx.fill();
    ctx.globalCompositeOperation = "destination-out";
    ctx.beginPath();
    ctx.arc(0, 299, 18, 0, 7);
    ctx.moveTo(-4.5, 310);
    ctx.lineTo(4.5, 310);
    ctx.lineTo(1.5, 437);
    ctx.lineTo(-1.5, 437);
    ctx.fill();
    ctx.restore();
  }

  function draw(time, shown) {
    const scrolled = Math.min(1, Math.max(0, scrollY / height));
    ctx.clearRect(0, 0, width, height);
        ctx.lineJoin = "round";
    ctx.lineWidth = line;
    const all = threads(time + scrolled * 9, shown);
    ctx.lineCap = "round";
    for (const t of all) { ctx.strokeStyle = t.paint; stroke(t, 0, t.ys.length); }
    ctx.lineCap = "butt";
    for (let i = 0; i < all.length; i++) for (let j = i + 1; j < all.length; j++) cross(all[i], all[j]);
    nib(time, scrolled);
  }

  let start = 0, visible = true, waiting = false;
  function frame(now) {
    waiting = false;
    start ||= now;
    const time = (now - start) / 1000;
    mouse.force += (mouse.wanted - mouse.force) * 0.08;
    draw(time, 1 - Math.pow(1 - Math.min(1, time / 2.6), 3));
    next();
  }
  function next() {
    if (waiting || !visible || still.matches) return;
    waiting = true;
    requestAnimationFrame(frame);
  }
  function restart() {
    measure();
    if (still.matches) draw(0, 1);
    next();
  }

  hero.addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse") return;
    const box = hero.getBoundingClientRect();
    Object.assign(mouse, { x: e.clientX - box.left, y: e.clientY - box.top, wanted: 1 });
  });
  hero.addEventListener("pointerleave", () => { mouse.wanted = 0; });
  new IntersectionObserver(([e]) => { visible = e.isIntersecting; next(); }).observe(hero);
  new ResizeObserver(restart).observe(hero);
  still.addEventListener("change", restart);
})();
