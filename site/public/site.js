/* Small touches, no tracking: the visitor's device first, "updated N minutes ago",
   and the laptop app tabs. Everything works without this file too. */
(function () {
  'use strict';

  // Sections rise into view as you scroll; without this file they simply show.
  document.documentElement.className += ' js';
  var reveal = document.querySelectorAll('.reveal');
  if ('IntersectionObserver' in window) {
    var watcher = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting) {
          entry.target.className += ' in';
          watcher.unobserve(entry.target);
        }
      });
    }, {rootMargin: '0px 0px -8% 0px'});
    for (var r = 0; r < reveal.length; r++) { watcher.observe(reveal[r]); }
  } else {
    for (var q = 0; q < reveal.length; q++) { reveal[q].className += ' in'; }
  }

  // The counts roll up from nought once they come into view (owner, 11 Dec): the page
  // already shows the true number, so without this file, or with less motion, nothing moves.
  var still = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  var rolls = document.querySelectorAll('.roll[data-to]');
  var roll = function (el) {
    var to = parseInt(el.getAttribute('data-to'), 10) || 0;
    var plus = el.hasAttribute('data-plus') ? '+' : '';
    var start = null;
    var step = function (now) {
      if (start === null) { start = now; }
      var t = Math.min(1, (now - start) / 1400);
      var eased = 1 - Math.pow(1 - t, 3);
      el.textContent = Math.round(to * eased) + plus;
      if (t < 1) { requestAnimationFrame(step); }
    };
    requestAnimationFrame(step);
  };
  if (!still && rolls.length && 'IntersectionObserver' in window) {
    var counter = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting) { roll(entry.target); counter.unobserve(entry.target); }
      });
    });
    for (var n = 0; n < rolls.length; n++) { counter.observe(rolls[n]); }
  }

  // Depth: the hero's pictures and glow move at their own pace as the page scrolls
  var layers = document.querySelectorAll('[data-depth]');
  var glowLayer = document.querySelector('.hero .glow');
  if (!still && layers.length) {
    var ticking = false;
    var place = function () {
      ticking = false;
      var y = Math.min(window.scrollY, 1200);
      for (var d = 0; d < layers.length; d++) {
        var speed = parseFloat(layers[d].getAttribute('data-depth')) || 0;
        layers[d].style.transform = 'translate3d(0,' + (y * speed).toFixed(1) + 'px,0)';
      }
      if (glowLayer) { glowLayer.style.translate = '0 ' + (y * 0.3).toFixed(1) + 'px'; }
    };
    window.addEventListener('scroll', function () {
      if (!ticking) { ticking = true; requestAnimationFrame(place); }
    }, {passive: true});
    place();
  }

  // The top bar tightens once the page scrolls.
  var top = document.querySelector('.top');
  if (top) {
    var onScroll = function () {
      top.classList.toggle('scrolled', window.scrollY > 12);
    };
    window.addEventListener('scroll', onScroll, {passive: true});
    onScroll();
  }

  // Installable and readable offline (sw.js): network first, so new builds show at once.
  if ('serviceWorker' in navigator && location.protocol === 'https:') {
    var here = document.currentScript ? document.currentScript.src.replace(/site\.js.*$/, '') : '';
    navigator.serviceWorker.register(here + 'sw.js').catch(function () { /* fine without */ });
  }

  // Android visitors see the Android app first.
  if (/Android/i.test(navigator.userAgent)) {
    document.documentElement.className += ' on-android';
  }

  // "updated 12 minutes ago", from the build's own time.
  var build = document.getElementById('build');
  var ago = document.getElementById('ago');
  if (build && ago) {
    var stamp = Date.parse(build.getAttribute('data-stamp') || '');
    if (!isNaN(stamp)) {
      var minutes = Math.max(0, Math.round((Date.now() - stamp) / 60000));
      var words = minutes < 1 ? 'just now' :
        minutes < 60 ? minutes + ' min ago' :
        minutes < 2880 ? Math.round(minutes / 60) + ' h ago' :
        Math.round(minutes / 1440) + ' days ago';
      ago.textContent = ' · updated ' + words;
    }
  }

  // The phone carousel: buttons move one screen, dots say where you are. A plain
  // scroller (swipe, trackpad, arrow keys) without this file.
  var carousel = document.getElementById('phoneCarousel');
  var dotsBox = document.getElementById('phoneDots');
  if (carousel) {
    var slides = carousel.querySelectorAll('.slide');
    var dots = [];
    for (var s = 0; s < slides.length && dotsBox; s++) {
      dots.push(dotsBox.appendChild(document.createElement('span')));
    }
    var step = function () {
      return slides.length > 1 ? slides[1].offsetLeft - slides[0].offsetLeft : carousel.clientWidth;
    };
    var markDots = function () {
      var at = Math.round(carousel.scrollLeft / Math.max(1, step()));
      for (var k = 0; k < dots.length; k++) { dots[k].className = k === at ? 'on' : ''; }
    };
    carousel.addEventListener('scroll', function () { window.requestAnimationFrame(markDots); }, {passive: true});
    markDots();
    var buttons = document.querySelectorAll('[data-carousel]');
    for (var b = 0; b < buttons.length; b++) {
      buttons[b].addEventListener('click', function (event) {
        var back = event.currentTarget.getAttribute('data-carousel') === 'prev';
        var jump = Math.max(step(), Math.floor(carousel.clientWidth / step()) * step());
        carousel.scrollBy({left: back ? -jump : jump, behavior: 'smooth'});
      });
    }
    carousel.addEventListener('keydown', function (event) {
      if (event.key === 'ArrowRight' || event.key === 'ArrowLeft') {
        event.preventDefault();
        carousel.scrollBy({left: event.key === 'ArrowLeft' ? -step() : step(), behavior: 'smooth'});
      }
    });
  }

  // Docs on a phone: the page list folds away until asked for; searching opens it.
  var docsMenu = document.getElementById('docsMenu');
  if (docsMenu && window.matchMedia && window.matchMedia('(max-width: 900px)').matches) {
    docsMenu.removeAttribute('open');
    var docsSearch = document.getElementById('docsSearch');
    if (docsSearch) {
      docsSearch.addEventListener('input', function () { docsMenu.setAttribute('open', ''); });
    }
  }

  // Docs: mark the page you're on, and filter the list as you type.
  var docsNav = document.getElementById('docsNav');
  if (docsNav) {
    var current = document.querySelector('.docs-body');
    var links = docsNav.querySelectorAll('a');
    for (var d = 0; d < links.length; d++) {
      if (current && links[d].getAttribute('data-page') === current.getAttribute('data-current')) {
        links[d].className = 'on';
      }
    }
    var search = document.getElementById('docsSearch');
    search.addEventListener('input', function () {
      var words = search.value.toLowerCase().trim();
      for (var k = 0; k < links.length; k++) {
        var text = links[k].textContent.toLowerCase() + ' ' + links[k].getAttribute('data-text');
        links[k].hidden = !!words && text.indexOf(words) < 0;
      }
      // A group heading shows only while one of its pages does.
      var heads = docsNav.querySelectorAll('.docs-group');
      for (var h = 0; h < heads.length; h++) {
        var next = heads[h].nextElementSibling;
        var any = false;
        while (next && next.tagName === 'A') {
          if (!next.hidden) { any = true; }
          next = next.nextElementSibling;
        }
        heads[h].hidden = !any;
      }
    });
  }

  // Try it here: a pretend deck. It changes this page only; nothing is sent anywhere.
  var tryBox = document.getElementById('try');
  if (tryBox) {
    tryBox.hidden = false;
    var pretend = {scene: 'Gaming', muted: false, hidden: false};
    var bit = function (id) { return document.getElementById(id); };
    var draw = function () {
      var keys = tryBox.querySelectorAll('[data-try="scene"]');
      for (var k = 0; k < keys.length; k++) {
        var on = keys[k].getAttribute('data-scene') === pretend.scene;
        keys[k].setAttribute('aria-pressed', on ? 'true' : 'false');
        keys[k].querySelector('small').textContent = on ? 'On air' : 'Scene';
      }
      tryBox.querySelector('.try-key[data-try="mic"]').setAttribute('aria-pressed', pretend.muted ? 'true' : 'false');
      bit('try-mic').textContent = pretend.muted ? 'Muted' : 'On';
      tryBox.querySelector('[data-try="panic"]').setAttribute('aria-pressed', pretend.hidden ? 'true' : 'false');
      bit('try-panic').textContent = pretend.hidden ? 'Bring back' : 'Hide everything';
      tryBox.classList.toggle('hidden-all', pretend.hidden);
      bit('try-line').textContent = pretend.hidden ? 'Live · Everything hidden' : 'Live · Scene: ' + pretend.scene;
      if (!pretend.muted) { bit('try-banner').hidden = true; }
    };
    tryBox.addEventListener('click', function (event) {
      var key = event.target.closest('[data-try]');
      if (!key) { return; }
      var what = key.getAttribute('data-try');
      if (what === 'scene' && !pretend.hidden) { pretend.scene = key.getAttribute('data-scene'); }
      if (what === 'mic') { pretend.muted = !pretend.muted; }
      if (what === 'panic') { pretend.hidden = !pretend.hidden; }
      if (what === 'clip') {
        bit('try-clip').textContent = 'Saved';
        setTimeout(function () { bit('try-clip').textContent = 'Replay'; }, 1500);
      }
      draw();
      if (what === 'talk') {
        if (pretend.muted) { bit('try-banner').hidden = false; } else { bit('try-line').textContent = 'Mic is on: they hear you'; }
      }
    });
  }

  // Did this help (docs pages): posts the page's name and the answer only when pressed.
  var helped = document.querySelector('form.helped');
  if (helped) {
    var thank = function (words) {
      helped.classList.add('done');
      document.getElementById('helped-q').textContent = typeof words === 'string' ? words : 'Thanks: that helps us fix the help pages.';
    };
    if (/[?&]thanks/.test(location.search)) { thank(); }
    helped.addEventListener('submit', function (event) {
      var pressed = event.submitter;
      if (!pressed || !window.fetch) { return; }
      event.preventDefault();
      var body = new URLSearchParams(new FormData(helped));
      body.set('answer', pressed.value);
      fetch('/', {method: 'POST', headers: {'Content-Type': 'application/x-www-form-urlencoded'}, body: body.toString()})
        .then(function (answer) { thank(answer.ok ? null : "Couldn't send it. No harm done."); },
          function () { thank("Couldn't send it. No harm done."); });
    });
  }
}());
