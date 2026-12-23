// The home page's movement and its small demos (no libraries, nothing sent anywhere): the deck
// that works on the first screen, the wall of every key, one day as you scroll, the tiles you
// can press, the real app's pictures and the set-up line. Icons and actions: home-data.js.
// Without this file, and with less motion asked for, the page's words and pictures stand still.
{
  const $ = (s, r = document) => r.querySelector(s),
    $$ = (s, r = document) => [...r.querySelectorAll(s)];
  // Still: the device asks for less movement, or the visitor turned it off (theme.js decides)
  const RM = document.documentElement.dataset.motion === 'still',
    small = () => innerWidth <= 860,
    clamp = (v, a = 0, b = 1) => Math.min(b, Math.max(a, v)),
    mix = (a, b, t) => a + (b - a) * t,
    sm = t => t * t * (3 - 2 * t);
  const { icons: ICO, groups: GROUPS } = window.HOME;
  // The site's security header blocks style="..." in markup, so markup made here says data-css instead
  const dress = e => {
    $$('[data-css]', e).forEach(n => {
      n.style.cssText = n.dataset.css;
      n.removeAttribute('data-css');
    });
    return e;
  };
  const ic = (n, s = 26) =>
    `<svg width="${s}" height="${s}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${ICO[n]}"/></svg>`;
  $$('[data-i]').forEach(e =>
    e.insertAdjacentHTML('afterbegin', ic(e.dataset.i, e.matches('.big') || e.closest('#steps') ? 38 : e.id === 'pkey' ? 46 : 26)),
  );
  $('.hint').hidden = false;
  const buzz = p => {
    try {
      navigator.vibrate?.(p);
    } catch {}
  };
  $$('.pend').forEach(
    e =>
      (e.innerHTML =
        '<i class="beam"></i><svg viewBox="0 0 220 420" width="220" height="420"><path d="M110 0V286" stroke="#77777F" stroke-width="2.5"/><path class="shd" d="M92 284h36c4 0 7 2 9 6l55 82c4 7 0 14-8 14H36c-8 0-12-7-8-14l55-82c2-4 5-6 9-6z"/><ellipse class="blb" cx="110" cy="386" rx="78" ry="7"/></svg>'),
  );

  // Drawn people and a looping landscape, made for this page and saved as pictures so they are cheap to move
  const im = (n, c = '') => `<img src="img/home/${n}.webp" alt="" class="${c}" decoding="async">`,
    P = ['Asha', 'Riya', 'Meera', 'Tom'],
    face = i => im('wall' + i) + im('person' + i);
  const scene = () =>
    `<div class="scn" aria-hidden="true"><i class="sun"></i>${[1, 2, 3, 4].map(n => im('land' + n, 'l' + n)).join('')}${im('runner', 'hero2')}</div>`;

  // Every key: the app's own icon, its words, its colour
  const K = {
    mute: ['mic', 'Mute', '#B49CFF'],
    cam: ['camera', 'Camera', '#7FAEFF'],
    hand: ['hand', 'Raise hand', '#4FD8C8'],
    share: ['share', 'Share screen', '#F4F4F5'],
    leave: ['leave', 'Leave call', '#FFA266'],
    notes: ['note', 'Notes', '#E0C48F'],
    snap: ['snapLeft', 'Snap windows', '#7FAEFF'],
    type: ['text', 'Email sign-off', '#B49CFF'],
    cut: ['scissors', 'Cut the clip', '#4FD8C8'],
    lock: ['lock', 'Lock PC', '#FFA266'],
    live: ['stream', 'Go live', '#F4F4F5'],
    scene: ['camera', 'Just chatting', '#FF8FCF'],
    clip: ['scissors', 'Save a clip', '#4FD8C8'],
    lamp: ['lightbulb', 'Lamp', '#F9B45C'],
    play: ['play', 'Play', '#4FD8C8'],
    focus: ['hourglass', 'Focus', '#7FAEFF'],
    timer: ['clock', 'Timer', '#E0C48F'],
    night: ['moon', 'Good night', '#F9B45C'],
    soon: ['clock', 'Starting soon', '#F4F4F5'],
    rec: ['record', 'Record', '#F4F4F5'],
    mine: ['coffee', 'Coffee break', '#F9B45C'],
  };
  const PCH = `<div class="pc"><i class="shad"></i><i class="base"></i><i class="neck"></i><i class="bk"></i><div class="bez"></div><div class="scr" data-m="call">
<div class="lay call">${P.map((p, i) => `<div class="who ${i === 1 ? 'me' : ''}">${face(i)}<span>${i === 1 ? 'You' : p}</span>${i === 1 ? `<i class="mm">${ic('micOff', 18)}</i><i class="hd">Hand up</i><em>${p[0]}</em>` : ''}</div>`).join('')}<div class="cbar"><i>${ic('mic', 22)}</i><i>${ic('camera', 22)}</i><i>${ic('leave', 22)}</i></div></div>
<div class="lay work"><div class="wn doc"><b>Reply to Tom</b><p>Hi Tom,</p><p>The new cut is ready. I moved the beach shot to the start and took ten seconds off the end.</p><p class="ty"></p></div><div class="wn tab"><b>Holiday edit</b><div class="pv0">${im('view')}</div><div class="cut"><i></i><i></i><i></i></div></div></div>
<div class="lay live">${scene()}<div class="cm">${face(1)}</div><div class="lv">LIVE 0:00</div></div>
<div class="lay brb"><b>Be right back</b>Panic: everything is hidden</div><div class="lay lock"><b>23:30</b>Locked</div><div class="toast"></div></div></div>`;
  function rig(el, name, keys, o = {}) {
    el.innerHTML =
      (o.nopc ? '' : PCH) +
      `<div class="ph"><i class="ed"></i><i class="ed"></i><div class="face"><div class="stb"><span class="ck">Now</span><i></i></div><header><img src="logo.svg" alt="" width="36" height="36"><span><b class="nm"></b><small>Your PC is connected</small></span></header><div class="tabs"><b></b><span>Sounds</span><span>${ic('list', 16)}</span><span>${ic('hourglass', 16)}</span></div><div class="ks"></div><div class="dots"><i></i><i></i><i></i></div><div class="bar"><button type="button" class="bm" data-k="mute" aria-label="Mic">${ic('mic', 22)}</button><button type="button" class="pn">${ic('eyeOff', 22)}<span>Panic</span></button></div><div class="warn">You're talking, but your mic is muted<span>Unmute</span></div></div></div><i class="dot"></i>`;
    const q = s => $(s, el),
      scr = q('.scr') || document.createElement('div'),
      pc = q('.pc'),
      ph = q('.ph'),
      ks = q('.ks'),
      dot = q('.dot'),
      toast = q('.toast'),
      lv = q('.lv'),
      pn = q('.pn'),
      bm = q('.bm');
    let hid = 0,
      back = 'call',
      t0 = 0,
      tt,
      ty;
    const m = v => {
        if (hid) undo();
        scr.dataset.m = v;
      },
      say = t => {
        if (!toast) return;
        toast.textContent = t;
        toast.classList.add('sh');
        clearTimeout(tt);
        tt = setTimeout(() => toast.classList.remove('sh'), 1500);
      };
    const tog = (c, v) => scr.classList.toggle(c, v),
      key = id => ks.querySelector(`[data-k=${id}]`);
    const lit = (id, on, rd) => {
      const k = key(id);
      if (k) {
        k.classList.toggle('on', on);
        k.classList.toggle('rd', !!rd);
      }
    };
    const undo = () => {
      hid = 0;
      scr.dataset.m = back;
      pn.classList.remove('un');
      $('span', pn).textContent = 'Panic';
    };
    const fx = {
      mute() {
        if (scr.dataset.m !== 'live') m('call');
        const v = tog('muted');
        bm.classList.toggle('off', v);
        lit('mute', true, v);
        say(v ? 'Mic muted' : 'Mic on');
      },
      cam() {
        m('call');
        const v = tog('nocam');
        lit('cam', true, v);
        say(v ? 'Camera off' : 'Camera on');
      },
      hand() {
        m('call');
        lit('hand', tog('hand'));
      },
      share() {
        m('call');
        lit('share', 1);
        say('Sharing your screen');
      },
      leave() {
        say('Hold to leave');
      },
      notes() {
        say('Marked in your notes');
      },
      snap() {
        m('work');
        lit('snap', tog('snap'));
      },
      type() {
        m('work');
        const s = 'Thanks, talk soon. Riya',
          e = q('.ty');
        clearInterval(ty);
        let i = 0;
        if (RM) {
          e.textContent = s;
          return;
        }
        ty = setInterval(() => {
          e.textContent = s.slice(0, ++i);
          if (i >= s.length) clearInterval(ty);
        }, 38);
      },
      cut() {
        m('work');
        lit('cut', tog('cutd'));
      },
      lock() {
        m('lock');
      },
      live() {
        m('live');
        const v = tog('on');
        t0 = performance.now();
        lit('live', v, 1);
        say(v ? "You're live" : 'Stream ended');
      },
      scene() {
        m('live');
        lit('scene', tog('just'), 1);
      },
      soon() {
        m('live');
        say('Starting soon');
      },
      rec() {
        m('live');
        const v = tog('recd');
        lit('rec', v, 1);
        say(v ? 'Recording' : 'Recording saved');
      },
      clip() {
        m('live');
        say('Clip saved');
        scr.classList.remove('flash');
        void scr.offsetWidth;
        scr.classList.add('flash');
      },
      lamp() {
        lit('lamp', !!o.lamp?.());
      },
      play() {
        say('Playing');
        lit('play', 1);
      },
      focus() {
        say('Focus: 25 minutes');
        lit('focus', 1);
      },
      timer() {
        say('Timer: 10 minutes');
        lit('timer', 1);
      },
      night() {
        o.lamp?.(false);
        lit('lamp', 0);
        lit('night', 1);
        setTimeout(() => m('lock'), RM ? 0 : 500);
      },
      mine() {},
      panic() {
        if (hid) return undo();
        back = scr.dataset.m || 'call';
        scr.dataset.m = 'brb';
        hid = 1;
        pn.classList.add('un');
        $('span', pn).textContent = 'Undo';
      },
    };
    function fly(k, done) {
      // the press leaves the phone, and the key lights once the PC has done it
      k.classList.add('dn');
      k.insertAdjacentHTML('beforeend', '<i class="fing"></i>');
      setTimeout(() => {
        k.classList.remove('dn');
        $('.fing', k)?.remove();
      }, 260);
      if (RM || !pc) return done();
      const r = el.getBoundingClientRect(),
        a = k.getBoundingClientRect(),
        b = pc.getBoundingClientRect(),
        x = a.left + a.width / 2 - r.left,
        y = a.top + a.height / 2 - r.top,
        X = b.left + b.width * 0.45 - r.left,
        Y = b.top + b.height * 0.4 - r.top;
      dot.animate(
        [
          { transform: `translate(${x}px,${y}px) scale(.4)`, opacity: 1 },
          { transform: `translate(${(x + X) / 2}px,${Math.min(y, Y) - 36}px) scale(1.25)`, opacity: 1, offset: 0.55 },
          { transform: `translate(${X}px,${Y}px) scale(.3)`, opacity: 0 },
        ],
        { duration: 360, easing: 'ease-in-out' },
      );
      setTimeout(done, 300);
    }
    const press = id => {
      const k = id === 'panic' ? pn : key(id);
      if (k) fly(k, fx[id]);
    };
    function set(name, list) {
      q('.nm').textContent = name;
      q('.tabs b').textContent = name;
      ks.innerHTML = list
        .map(
          (id, i) =>
            `<button type="button" class="k in" data-css="animation-delay:${i * 35}ms" data-k="${id}"><span data-css="color:${K[id][2]}">${ic(K[id][0], 27)}</span><em>${K[id][1]}</em></button>`,
        )
        .join('');
      dress(ks);
    }
    set(name, keys);
    ks.addEventListener('animationend', e => e.target.classList.remove('in')); // a finished flip must not keep its own 3D layer
    const at = (e, s) =>
      e.target.closest(s) ||
      (e.clientX || e.clientY
        ? document
            .elementsFromPoint(e.clientX, e.clientY)
            .map(n => n.closest(s))
            .find(n => n && el.contains(n))
        : null);
    el.addEventListener('click', e => {
      const k = at(e, '.k,.pn,.bm');
      if (k) {
        buzz(12);
        el.dispatchEvent(new Event('mine'));
        fly(k, fx[k.dataset.k || 'panic']);
      }
      if (ph.classList.contains('warned') && at(e, '.warn span')) {
        ph.classList.remove('warned');
        say('Mic on');
      }
    });
    if (lv)
      setInterval(() => {
        if (scr.classList.contains('on')) {
          const s = ((performance.now() - t0) / 1000) | 0;
          lv.textContent = `LIVE ${(s / 60) | 0}:${String(s % 60).padStart(2, '0')}`;
        }
      }, 500);
    let vis = false;
    new IntersectionObserver(e => {
      vis = e[0].isIntersecting;
      el.classList.toggle('run', vis && !RM);
    }).observe(el);
    if (pc && !RM) {
      let n = 0;
      const wh = $$('.who', el);
      wh[0].classList.add('sp');
      setInterval(() => {
        if (!vis) return;
        n++;
        const s = [0, 2, 3, 0, 2, 1][n % 6];
        wh.forEach((w, i) => w.classList.toggle('sp', i === s && !(i === 1 && scr.classList.contains('muted'))));
      }, 2600);
    }
    return {
      el,
      pc,
      ph,
      scr,
      press,
      set,
      m,
      tog,
      key,
      lit,
      clock: t => (q('.ck').textContent = t),
      reset() {
        if (hid) undo();
        clearInterval(ty);
        ph.classList.remove('warned');
        bm.classList.remove('off');
        scr.classList.remove('muted', 'hand', 'nocam', 'snap', 'cutd', 'on', 'just', 'flash', 'recd');
        q('.ty').textContent = '';
      },
    };
  }
  const put = (e, o) => {
    e.style.transform = `translate3d(${o.x}px,${o.y}px,${o.z || 0}px) rotateX(${o.rx || 0}deg) rotateY(${o.ry || 0}deg) rotateZ(${o.rz || 0}deg) scale3d(${o.s},${o.s},${o.s})`;
    if (o.o !== undefined) e.style.opacity = o.o;
  };

  // First screen: a deck that works, playing by itself until someone touches it
  const top_ = $('#top'),
    hero = $('#hero'),
    A = rig($('#rig1'), 'Everyday', ['mute', 'cam', 'snap', 'type', 'live', 'scene', 'clip', 'lamp', 'lock'], {
      lamp: v => hero.classList.toggle('lon', v),
    });
  A.lit('lamp', true);
  if (!RM) {
    const h = $('.hero h1'),
      w = h.textContent.split(' ');
    h.setAttribute('aria-label', h.textContent);
    h.innerHTML = w.map((t, i) => `<span class="wd" aria-hidden="true"><i data-css="animation-delay:${i * 55}ms">${t}</i></span>`).join(' ');
    dress(h);
  }
  let px = 0,
    py = 0,
    hx = 0,
    hy = 0,
    auto = !RM,
    step = 0;
  const order = ['mute', 'snap', 'type', 'live', 'scene', 'clip', 'lamp', 'mute', 'lamp', 'panic', 'panic'];
  const hint = $('#hint'),
    pause = $('#pause');
  if (RM) {
    hint.textContent = 'Press any key. Movement is off, as your device asks.';
    pause.textContent = 'Turn it on';
  }
  document.addEventListener('motionchange', () => location.reload());
  const stop = w => {
    auto = false;
    hint.textContent = w || "You're in control";
    if (!RM) pause.textContent = 'Play';
  };
  A.el.addEventListener('mine', () => stop());
  pause.onclick = () => {
    if (RM) setMotion('play');
    else if (auto) stop('Paused. Press any key');
    else {
      auto = true;
      hint.textContent = 'Press any key';
      pause.textContent = 'Pause';
    }
  };
  let heroOn = true;
  new IntersectionObserver(e => (heroOn = e[0].isIntersecting), { threshold: 0.35 }).observe(A.el);
  setInterval(() => {
    if (auto && heroOn && !document.hidden) A.press(order[step++ % order.length]);
  }, 1750);
  addEventListener(
    'pointermove',
    e => {
      if (e.pointerType === 'mouse') {
        px = e.clientX / innerWidth - 0.5;
        py = e.clientY / innerHeight - 0.5;
      }
    },
    { passive: true },
  );
  const t0 = performance.now();
  function heroFrame() {
    hx += (px - hx) * 0.07;
    hy += (py - hy) * 0.07;
    const s = clamp(scrollY / innerHeight, 0, 1.2),
      i = RM ? 1 : 1 - Math.pow(1 - clamp((performance.now() - t0) / 1400), 4),
      W = A.el.clientWidth,
      H = A.el.clientHeight;
    top_.classList.toggle('dn2', !hero.classList.contains('lon') && scrollY < hero.offsetHeight - 90);
    if (small()) {
      put(A.pc, { x: 0, y: 0, s: Math.min(W, 560) / 790, rx: mix(34, 0, i), ry: s * 10, o: i });
      return;
    }
    const u = Math.min(W / 1240, H / 740);
    put(A.pc, { x: mix(480, 250, i) * u, y: (20 + s * 90) * u, z: -40, s: 0.9 * u, ry: -18 + hx * 12 + s * 10, rx: 4 - hy * 7, o: i });
    put(A.ph, {
      x: mix(740, 486, i) * u,
      y: (104 - s * 110) * u,
      z: 150,
      s: 0.78 * u,
      ry: mix(-70, -24, i) + hx * 22 + s * 26,
      rx: 6 - hy * 12,
      rz: 2,
    });
  }

  // The wall: one key for each real action. It builds itself as you scroll, then shows each group.
  const cv = $('#cv'),
    cx = cv.getContext('2d'),
    wt = $('#wt'),
    cats = $('#cats'),
    keys = GROUPS.flatMap((l, c) => l.map(([n, i]) => ({ n, i, c }))),
    paths = {};
  let seed = 7;
  const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  keys.forEach(k => {
    Object.assign(k, { rx: rnd(), ry: rnd(), rz: rnd() * 2 - 1, d: rnd() * 0.45, l: 0, m: 0, h: 0 });
    paths[k.i] ??= new Path2D(ICO[k.i]);
  });

  let cols = 17,
    cell = 44,
    cw = 0,
    chh = 0,
    pick = -1,
    hot = -1,
    own = false,
    wallOn = false,
    lastP = -1,
    wake = 0;
  function size() {
    const w = cv.parentElement.clientWidth;
    cols = small() ? 13 : 17;
    cell = w / cols;
    const rows = Math.ceil(keys.length / cols);
    cw = w;
    chh = cell * rows;
    const d = Math.min(devicePixelRatio || 1, 2);
    cv.style.height = chh + 'px';
    cv.width = w * d;
    cv.height = chh * d;
    cx.setTransform(d, 0, 0, d, 0, 0);
    SP = {};
    wake = 2;
  }
  let SP = {};
  const spr = (i, f) =>
    (SP[i + f] ??= (() => {
      const d = Math.min(devicePixelRatio || 1, 2) * 1.3,
        z = cell * 0.5,
        s = document.createElement('canvas');
      s.width = s.height = Math.ceil(z * d);
      const x = s.getContext('2d');
      x.scale((z * d) / 24, (z * d) / 24);
      x.lineWidth = cell < 30 ? 2.3 : 1.9;
      x.lineCap = x.lineJoin = 'round';
      x.strokeStyle = f;
      x.stroke(paths[i]);
      return s;
    })()); // each icon is drawn once, then stamped
  const rgb = (a, b, t) => `rgb(${a.map((v, i) => Math.round(mix(v, b[i], t))).join()})`;
  const dk = () => getComputedStyle(document.body).backgroundColor.match(/[\d.]+/g)[0] < 128;
  let D = dk();
  new MutationObserver(() => {
    D = dk();
    wake = 2;
  }).observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
  function choose(c) {
    pick = c;
    $$('button', cats).forEach((b, i) => b.setAttribute('aria-pressed', i === c));
    wake = 2;
  }
  const point = i => {
    hot = i;
    wake = 2;
    wt.textContent = i < 0 ? '' : keys[i].n;
  };
  function wallFrame() {
    if (!wallOn) return;
    const r = cv.getBoundingClientRect(),
      H = innerHeight,
      p = RM ? 1 : clamp((H * 0.98 - r.top) / (H * 0.62 + (small() ? 120 : 0)));
    if (p === lastP && wake <= 0) return;
    lastP = p;
    wake--;
    const base = D ? [40, 40, 45] : [29, 29, 33],
      dim = D ? [23, 23, 26] : [234, 233, 230],
      or = [247, 147, 30],
      g = cell * 0.86,
      R = cell * 0.25;
    let more = false;
    cx.clearRect(0, 0, cw, chh);
    const one = (k, i) => {
      const on = pick >= 0 && k.c === pick ? 1 : 0,
        off = pick >= 0 && !on ? 1 : 0,
        h = i === hot ? 1 : 0;
      for (const [f, v] of [
        ['l', on],
        ['m', off],
        ['h', h],
      ]) {
        const d = v - k[f];
        if (Math.abs(d) > 0.004) {
          k[f] += d * (RM ? 1 : 0.16);
          more = true;
        } else k[f] = v;
      }
      const t = clamp((p - k.d * 0.9) / 0.55),
        e = 1 - Math.pow(1 - t, 3),
        x = ((i % cols) + 0.5) * cell,
        y = (((i / cols) | 0) + 0.5) * cell,
        X = mix(k.rx * cw, x, e),
        Y = mix(k.ry * chh + (1 - e) * 160, y, e),
        s = mix(1.9, 1, e) * (1 + k.h * 0.5) * (1 - 0.1 * k.m);
      if (t <= 0) return;
      cx.save();
      cx.globalAlpha = Math.min(1, t * 2.2);
      cx.translate(X, Y);
      cx.rotate(k.rz * (1 - e) * 1.4);
      cx.scale(s, s);
      const bg = k.l > 0 ? rgb(base, or, k.l) : rgb(base, dim, k.m);
      cx.fillStyle = k.h > 0.02 ? rgb(bg.match(/\d+/g).map(Number), or, k.h) : bg;
      cx.beginPath();
      cx.roundRect(-g / 2, -g / 2, g, g, R);
      cx.fill();
      const z = cell * 0.5,
        put = (f, o) => {
          if (o > 0.02) {
            cx.globalAlpha = Math.min(1, t * 2.2) * o;
            cx.drawImage(spr(k.i, f), -z / 2, -z / 2, z, z);
          }
        },
        lk = Math.max(k.l, k.h);
      put('#F4F4F5', (1 - lk) * (1 - k.m));
      put('#160D02', lk);
      put(D ? '#585860' : '#A0A0A5', k.m * (1 - lk));
      cx.restore();
    };
    keys.forEach((k, i) => i !== hot && one(k, i));
    if (hot >= 0) one(keys[hot], hot);
    if (more) wake = 2;
  }
  new IntersectionObserver(
    e => {
      wallOn = e[0].isIntersecting;
      wake = 2;
    },
    { rootMargin: '60px' },
  ).observe(cv);
  size();
  const over = e => {
    const r = cv.getBoundingClientRect(),
      i = (((e.clientY - r.top) / cell) | 0) * cols + (((e.clientX - r.left) / cell) | 0);
    point(i >= 0 && i < keys.length ? i : -1);
    own = true;
  };
  cv.addEventListener('pointermove', over);
  cv.addEventListener('pointerdown', e => {
    over(e);
    if (hot >= 0) {
      buzz(8);
      choose(keys[hot].c);
    }
  });
  cv.addEventListener('pointerleave', () => {
    own = false;
  });
  cats.addEventListener('click', e => {
    const b = e.target.closest('button');
    if (b) {
      own = true;
      catsOwn = true;
      cats.classList.add('own');
      choose(+b.dataset.c);
      next();
    }
  });
  let catsOwn = false,
    ct = 0;
  const next = () => {
    const a = keys.map((k, i) => (k.c === pick || pick < 0 ? i : -1)).filter(i => i >= 0);
    point(a[(Math.random() * a.length) | 0]);
  };
  if (RM) {
    choose(0);
    wt.textContent = '';
  } else
    setInterval(() => {
      if (!wallOn || lastP < 1 || document.hidden) return;
      ct++;
      if (!catsOwn && !own && ct % 3 === 1) choose((pick + 1) % GROUPS.length);
      if (!own || catsOwn) next();
    }, 1150);

  // One day: the same phone and PC stay on screen while the scroll moves the camera, the clock and the light in the room
  const T = [570, 840, 1200, 1247, 1410],
    C = [
      // the hours, in minutes; the words for each are in the page
      { n: 'Meetings', k: ['mute', 'cam', 'hand', 'share', 'leave', 'notes', 'focus', 'timer', 'lamp'], go: ['mute', 'hand'], m: 'call' },
      { n: 'Work', k: ['snap', 'type', 'cut', 'lock', 'play', 'focus', 'timer', 'notes', 'lamp'], go: ['snap', 'type', 'cut'], m: 'work' },
      { n: 'Streaming', k: ['soon', 'live', 'scene', 'clip', 'rec', 'mute', 'lamp', 'play', 'timer'], go: ['live', 'clip', 'scene'], m: 'live' },
      { n: 'Streaming', k: ['soon', 'live', 'scene', 'clip', 'rec', 'mute', 'lamp', 'play', 'timer'], go: [], m: 'live' },
      { n: 'Everyday', k: ['lamp', 'play', 'timer', 'night', 'focus', 'lock', 'type', 'snap', 'notes'], go: ['night'], m: 'work' },
    ];
  const stage = $('#stage'),
    day = $('#day'),
    win = $('.win'),
    clk = $('#clk'),
    fmt = v => `${String((v / 60) | 0).padStart(2, '0')}:${String((v % 60) | 0).padStart(2, '0')}`;

  const strip = a => `<i class="dg"><s>${a.map(n => `<b>${n}</b>`).join('')}</s></i>`,
    N = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0];
  clk.innerHTML = `At <span>${strip([0, 1, 2])}${strip(N)}:${strip([0, 1, 2, 3, 4, 5, 0])}${strip(N)}</span>,`;
  const dg = $$('s', clk);
  const roll = v => {
    const c = (x, b) => Math.max(0, (x % b) - (b - 1)),
      h = v / 60;
    [
      Math.floor(h / 10) + (Math.floor(h) % 10 === 9 ? c(v, 60) : 0),
      (Math.floor(h) % 10) + c(v, 60),
      (Math.floor(v / 10) % 6) + c(v, 10),
      v % 10,
    ].forEach((n, i) => (dg[i].style.transform = `translate3d(0,${-n}em,0)`));
  };
  const chs = $$('.ch'),
    B = rig($('#rig2'), C[0].n, C[0].k, { lamp: v => stage.classList.toggle('lon', v) });
  const wide = [
      // camera marks: phone and PC, for wide screens (units of a 1440 x 860 screen). Words keep the left.
      { ph: { x: 70, y: 70, z: 150, s: 0.84, ry: 16, rx: 4 }, pc: { x: 350, y: 0, z: -60, s: 0.88, ry: -15, rx: 3, o: 1 } },
      { ph: { x: 548, y: 140, z: 180, s: 0.7, ry: -24, rx: 5 }, pc: { x: 266, y: 4, z: 0, s: 0.94, ry: 12, rx: 2, o: 1 } },
      { ph: { x: 20, y: 180, z: 190, s: 0.66, ry: 20, rx: 5 }, pc: { x: 400, y: 14, z: 60, s: 1.14, ry: -13, rx: 2, o: 1 } },
      { ph: { x: 190, y: 60, z: 220, s: 1.16, ry: -13, rx: 7, rz: 3 }, pc: { x: 640, y: -90, z: -260, s: 0.95, ry: -36, rx: 4, o: 0.4 } },
      { ph: { x: 110, y: 70, z: 120, s: 0.8, ry: 17, rx: 4 }, pc: { x: 390, y: 10, z: -120, s: 0.84, ry: -17, rx: 3, o: 1 } },
    ],
    tall = [
      // and for phones (units of a 390 x 780 screen)
      { ph: { x: 78, y: 216, z: 60, s: 0.62, ry: -13, rx: 3 }, pc: { x: -10, y: 24, s: 0.45, ry: 7, o: 1 } },
      { ph: { x: -92, y: 228, z: 60, s: 0.58, ry: 14, rx: 3 }, pc: { x: 6, y: 30, s: 0.46, ry: -7, o: 1 } },
      { ph: { x: 96, y: 232, z: 60, s: 0.56, ry: -14, rx: 3 }, pc: { x: -24, y: 34, s: 0.52, ry: 8, o: 1 } },
      { ph: { x: 0, y: 172, z: 80, s: 0.78, ry: -8, rx: 5, rz: 2 }, pc: { x: 60, y: -10, z: -140, s: 0.46, ry: -24, o: 0 } },
      { ph: { x: -80, y: 216, z: 60, s: 0.62, ry: 14, rx: 3 }, pc: { x: 8, y: 24, s: 0.45, ry: -7, o: 1 } },
    ];
  let cur = 0,
    atN = -1,
    timers = [];
  function enter(i) {
    atN = i;
    timers.forEach(clearTimeout);
    timers = [];
    const c = C[i];
    B.reset();
    B.set(c.n, c.k);
    B.m(c.m);
    if (i === 3) B.scr.classList.add('on');
    if (i === 4) B.scr.classList.add('snap');
    const lamp = i > 1;
    stage.classList.toggle('lon', lamp);
    B.lit('lamp', lamp);
    c.go.forEach((k, n) => timers.push(setTimeout(() => B.press(k), (i === 4 ? 900 : 520) + n * 1100)));
    if (i === 3) timers.push(setTimeout(() => B.ph.classList.add('warned'), 600));
  }
  function dayFrame() {
    const r = day.getBoundingClientRect(),
      H = innerHeight;
    if (r.bottom < -50 || r.top > H + 50) {
      top_.classList.remove('night');
      return;
    }
    const want = clamp(-r.top / (r.height - H)) * (C.length - 1);
    cur += (want - cur) * 0.17;
    const i = Math.min(C.length - 2, cur | 0),
      f = cur - i,
      g = sm(clamp((f - 0.24) / 0.52)),
      near = Math.round(cur),
      s = small(),
      M = s ? tall : wide,
      W = stage.clientWidth,
      S = stage.clientHeight,
      u = s ? Math.min(W / 390, S / 740) : Math.min(W / 1440, S / 800);
    if (near !== atN) enter(near);
    for (const k of ['ph', 'pc']) {
      const a = M[i][k],
        b = M[i + 1][k],
        o = {};
      for (const p of ['x', 'y', 'z', 's', 'rx', 'ry', 'rz']) o[p] = mix(a[p] || 0, b[p] || 0, g);
      o.x *= u;
      o.y *= u;
      o.z *= u;
      o.s *= u;
      if (k === 'pc') o.o = mix(a.o, b.o, g);
      if (s) o.y += clamp((740 - S) * 0.4, 0, 44);
      if (!s) {
        o.ry += hx * 8;
        o.rx -= hy * 6;
      }
      put(B[k], o);
    }
    const now = mix(T[i], T[i + 1], g);
    roll(now);
    B.clock(fmt(now));
    chs.forEach((c, n) => {
      const d = cur - n,
        v = 1 - clamp((Math.abs(d) - 0.32) / 0.14);
      c.style.opacity = v;
      c.style.visibility = v ? 'visible' : 'hidden';
      c.style.setProperty('--y', `${d * (d > 0 ? -40 : -90)}px`); // leaving, the words stay under their heading
    });
    const day0 = D ? 0.16 : 1,
      fall = sm(clamp((now - 990) / 90)),
      b = Math.round(D ? mix(24, 14, fall) : mix(238, 17, fall)),
      dark = b < 130;
    stage.style.background = `rgb(${b},${b},${b + (dark ? 2 : -3)})`;
    stage.classList.toggle('dark', dark);
    top_.classList.toggle('night', dark && r.top < 34 && r.bottom > 50);
    const q = (now - 570) / 420;
    win.style.opacity = day0 * (1 - sm(clamp((now - 900) / 120)));
    win.style.transform = `translate3d(${mix(8, 46, q)}%,${mix(2, -6, q)}%,0) skewX(${mix(-26, 14, q)}deg) scaleY(${mix(1.1, 0.86, q)})`;
  }

  // Things that start when they come into view
  const once = (sel, fn, th = 0.35) => {
    const o = new IntersectionObserver(
      es =>
        es.forEach(e => {
          if (e.isIntersecting) {
            o.unobserve(e.target);
            fn(e.target);
          }
        }),
      { threshold: th },
    );
    $$(sel).forEach(e => o.observe(e));
  };
  $$('.t,.can h2,.real h2,.start h2,.get h2,.nums div').forEach(e => e.classList.add('rv'));
  once('.rv', e => e.classList.add('go'), 0.12);

  // Tiles
  const wave = $('#wave'),
    tG = $('#tGuard');
  wave.innerHTML = '<i></i>'.repeat(small() ? 26 : 44);
  const ws = [...wave.children];
  let talking = false,
    wtm;
  const waveFrame = t => {
    if (!talking) return;
    ws.forEach((e, i) => (e.style.transform = `scaleY(${0.08 + 0.86 * Math.abs(Math.sin(t / 190 + i * 0.55) * Math.sin(t / 430 + i * 0.21))})`));
  };
  const quiet = () => {
    talking = false;
    ws.forEach(e => (e.style.transform = ''));
    tG.classList.remove('bad', 'okk');
  };
  const talk = u => {
    clearTimeout(wtm);
    quiet();
    talking = true;
    if (RM) ws.forEach((e, i) => (e.style.transform = `scaleY(${0.2 + 0.7 * Math.abs(Math.sin(i * 0.55) * Math.sin(i * 0.21))})`));
    wtm = setTimeout(
      () => {
        tG.classList.add('bad');
        if (u) buzz([120, 60, 120]);
      },
      RM ? 0 : 900,
    );
  };
  $('#talk').onclick = () => talk(1);
  $('#unmute').onclick = () => {
    clearTimeout(wtm);
    tG.classList.remove('bad');
    tG.classList.add('okk');
    wtm = setTimeout(quiet, 3500);
  };
  once(
    '#tGuard',
    () => {
      if (!RM) setTimeout(() => talk(0), 900);
    },
    0.6,
  );
  const dim = $('#dim'),
    tL = $('#tLamp'),
    setL = () => {
      tL.style.setProperty('--l', dim.value / 100);
      $('#dimv').textContent = dim.value + '%';
      $('#dimv').style.color = dim.value > 22 ? '#160D02' : '#F4F4F5';
    };
  dim.oninput = setL;
  setL();
  if (!RM)
    once(
      '#tLamp',
      () => {
        const s = performance.now();
        let mine = false;
        dim.addEventListener('pointerdown', () => (mine = true), { once: true });
        const f = t => {
          const p = (t - s) / 2600;
          if (mine || p > 1) return;
          dim.value = 65 + Math.sin(p * Math.PI * 2) * 33;
          setL();
          requestAnimationFrame(f);
        };
        requestAnimationFrame(f);
      },
      0.7,
    );
  const chat = [
      ['Twitch', 'pixel_pat', 'that clutch was unreal'],
      ['YouTube', 'Asha K', 'what headset do you use?'],
      ['Kick', 'ravi_plays', 'first time here, hi!'],
      ['Twitch', 'nightowl', 'gg'],
      ['YouTube', 'Meera', 'keep it up!'],
    ],
    ul = $('#msgs');
  let cn = 0,
    chatOn = false;
  const msg = () => {
    const [a, b, c] = chat[cn++ % chat.length],
      li = document.createElement('li'),
      s = document.createElement('small'),
      n = document.createElement('b');
    s.textContent = a;
    n.textContent = b + ' ';
    li.append(s, n, c);
    ul.append(li);
    while (ul.children.length > (small() ? 3 : 4)) ul.firstChild.remove();
  };
  msg();
  msg();
  msg();
  new IntersectionObserver(e => (chatOn = e[0].isIntersecting)).observe(ul);
  if (!RM) setInterval(() => chatOn && !document.hidden && msg(), 2100);
  $('#pkey').onclick = () => {
    buzz(30);
    const h = $('#tPanic').classList.toggle('hid');
    $('#pkey em').textContent = h ? 'Undo' : 'Panic';
    $('#pword').textContent = h ? 'Hidden. Your viewers see Be right back.' : 'Something private on screen? Press it and everything hides.';
  };

  // Change a key on the PC, see it on the phone
  const E3 = rig($('#rig3'), 'Everyday', ['mute', 'cam', 'snap', 'type', 'mine', 'clip', 'play', 'lamp', 'lock'], {
    nopc: 1,
    lamp: () => E3.key('lamp').classList.toggle('on'),
  });
  const mk = E3.key('mine');
  mk.classList.add('sel');
  E3.el.addEventListener('mine', () => mk.classList.remove('sel'));
  const cols8 = [
      ['White', '#F4F4F5'],
      ['Purple', '#B49CFF'],
      ['Blue', '#7FAEFF'],
      ['Teal', '#4FD8C8'],
      ['Orange', '#F9B45C'],
      ['Pink', '#FF8FCF'],
    ],
    icons = ['coffee', 'star', 'heart', 'bolt', 'headphones', 'gamepad'];
  const upd = () => {
    mk.classList.add('sel', 'upd');
    clearTimeout(mk.t);
    mk.t = setTimeout(() => mk.classList.remove('upd'), 320);
  };
  $('#kc').innerHTML = cols8
    .map(
      ([n, c], i) =>
        `<label class="sw"><input type="radio" name="kc" value="${c}" aria-label="${n}" ${i === 4 ? 'checked' : ''}><i data-css="background:${c}"></i></label>`,
    )
    .join('');
  dress($('#kc'));
  $('#ki').innerHTML = icons
    .map(
      (n, i) =>
        `<label class="si"><input type="radio" name="ki" value="${n}" aria-label="${n[0].toUpperCase() + n.slice(1)}" ${i ? '' : 'checked'}><i>${ic(n, 24)}</i></label>`,
    )
    .join('');
  $('#kn').oninput = e => {
    $('em', mk).textContent = e.target.value;
    upd();
  };
  $('#ed').onsubmit = e => e.preventDefault();
  $('#ed').onchange = e => {
    if (e.target.name === 'kc') {
      $('span', mk).style.color = e.target.value;
      upd();
    }
    if (e.target.name === 'ki') {
      $('span', mk).innerHTML = ic(e.target.value, 27);
      upd();
    }
  };

  // The real app: the window stands up straight as you reach it
  $('#seg').onclick = e => {
    const b = e.target.closest('button');
    if (!b) return;
    $$('#seg button').forEach(n => n.setAttribute('aria-pressed', n === b));
    $$('.frame img').forEach(n => n.classList.toggle('on', n.dataset.p === b.dataset.p));
  };
  const tilt = $('#tilt'),
    frame = $('.frame'),
    rph = $('.rph'),
    eph = $('.ephone'),
    stepsEl = $('#steps');
  function scrollFrame() {
    const H = innerHeight,
      a = tilt.getBoundingClientRect();
    if (a.top < H && a.bottom > 0 && !RM) {
      const p = sm(clamp((H - a.top) / (H * 0.72))),
        z = clamp((H - a.top) / (H + a.height));
      frame.style.transform = `perspective(1600px) rotateX(${mix(small() ? 16 : 28, 0, p)}deg) scale(${mix(0.86, 1, p)})`;
      rph.style.transform = `translate3d(0,${mix(120, -60, z)}px,0)`;
    }
    const t = eph.getBoundingClientRect();
    if (t.top < H && t.bottom > 0 && !small())
      put(E3.ph, { x: 0, y: mix(120, -60, RM ? 0.5 : clamp((H - t.top) / (H + t.height))), s: 0.98, ry: -22 + hx * 14, rx: 9 - hy * 8, rz: 4 });
    else if (small()) put(E3.ph, { x: 0, y: 0, s: 0.92, ry: -10, rx: 6, rz: 2 });
    const s = stepsEl.getBoundingClientRect();
    if (s.top < H && s.bottom > -200) {
      const p = RM ? 1 : clamp((H * 0.86 - s.top) / (small() ? s.height + 60 : H * 0.5));
      stepsEl.style.setProperty('--p', p);
      [...stepsEl.children].forEach((l, i) => l.classList.toggle('hit', p >= [0.04, 0.42, 0.8][i]));
    }
  }
  $$('.big').forEach(b => b.addEventListener('click', () => buzz(20)));

  let rw = innerWidth;
  addEventListener('resize', () => {
    if (innerWidth !== rw) {
      rw = innerWidth;
      size();
    }
    if (RM) heroFrame();
  });
  if (RM) {
    heroFrame();
    document.body.classList.add('still');
    B.el.remove();
    clk.remove();
    // Each hour gets its own picture: the phone's keys for it, and what they did on the PC
    const marks = [
      { ph: { x: -196, y: 18, z: 120, s: 0.6, ry: 16, rx: 4 }, pc: { x: 66, y: -26, s: 0.74, ry: -12, rx: 3 } },
      { ph: { x: 236, y: 22, z: 120, s: 0.6, ry: -18, rx: 4 }, pc: { x: -56, y: -26, s: 0.74, ry: 10, rx: 3 } },
      { ph: { x: 236, y: 22, z: 120, s: 0.6, ry: -18, rx: 4 }, pc: { x: -56, y: -26, s: 0.74, ry: 12, rx: 3 } },
      { ph: { x: 20, y: 6, z: 140, s: 0.66, ry: -10, rx: 5, rz: 2 }, pc: { x: 60, y: -30, z: -200, s: 0.8, ry: -20, rx: 3, o: 0.35 } },
      { ph: { x: -196, y: 18, z: 120, s: 0.6, ry: 16, rx: 4 }, pc: { x: 66, y: -26, s: 0.74, ry: -12, rx: 3 } },
    ];
    const hours = chs.map((c, i) => {
      const e = document.createElement('div');
      e.className = 'rig';
      e.inert = true;
      c.append(e);
      const h = C[i],
        r = rig(e, h.n, h.k, {});
      r.m(h.m);
      if (i === 3) r.scr.classList.add('on');
      if (i === 4) r.scr.classList.add('snap');
      r.lit('lamp', i > 1 && i < 4);
      h.go.forEach(k => r.press(k));
      if (i === 3) r.ph.classList.add('warned');
      r.clock(fmt(T[i]));
      return r;
    });
    const place = () =>
      hours.forEach((r, i) => {
        const u = Math.min(r.el.clientWidth / 720, r.el.clientHeight / 460);
        for (const k of ['ph', 'pc']) {
          const o = { o: 1, ...marks[i][k] };
          for (const p of ['x', 'y', 'z', 's']) o[p] = (o[p] || 0) * u;
          put(r[k], o);
        }
      });
    place();
    addEventListener('resize', place);
    const f = () => {
      wallFrame();
      scrollFrame();
    };
    for (let i = 0; i < 4; i++)
      setTimeout(() => {
        wallOn = true;
        wake = 9;
        f();
      }, i * 60);
    addEventListener('scroll', f, { passive: true });
  } else {
    let slow = 0,
      lt = 0;
    const loop = t => {
      // a phone that can't keep up gets the lighter drawing
      if (lt && !document.hidden) {
        const d = t - lt;
        slow = d > 34 && d < 400 ? slow + 1 : Math.max(0, slow - 0.25);
        if (slow > 45) document.body.classList.add('lite');
      }
      lt = t;
      if (scrollY < innerHeight * 1.4) heroFrame();
      wallFrame();
      dayFrame();
      waveFrame(t);
      scrollFrame();
      requestAnimationFrame(loop);
    };
    requestAnimationFrame(loop);
  }
}
