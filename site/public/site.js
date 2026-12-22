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

  // Start with a deck made for you (final design): the picks show their starting decks and
  // stay in this browser only; the right download for this computer comes first.
  var start = document.getElementById('start');
  if (start) {
    var KEY = 'start-picks';
    var picks = [];
    try { picks = JSON.parse(localStorage.getItem(KEY) || '[]') || []; } catch (e) { picks = []; }
    var buttons = start.querySelectorAll('.start-pick');
    var cards = start.querySelectorAll('.start-deck');
    var showPicks = function () {
      for (var i = 0; i < buttons.length; i++) {
        buttons[i].setAttribute('aria-pressed', picks.indexOf(buttons[i].getAttribute('data-use')) >= 0 ? 'true' : 'false');
      }
      for (var j = 0; j < cards.length; j++) {
        var its = (cards[j].getAttribute('data-uses') || '').split(' ');
        var fits = picks.length === 0 ? cards[j].getAttribute('data-deck') === 'everyday'
          : its.some(function (use) { return picks.indexOf(use) >= 0; });
        cards[j].hidden = !fits;
      }
      document.getElementById('startNone').hidden = picks.length > 0;
    };
    for (var b = 0; b < buttons.length; b++) {
      buttons[b].addEventListener('click', function (event) {
        var use = event.currentTarget.getAttribute('data-use');
        var at = picks.indexOf(use);
        if (at >= 0) picks.splice(at, 1); else picks.push(use);
        try { localStorage.setItem(KEY, JSON.stringify(picks)); } catch (e) { /* kept for this visit only */ }
        showPicks();
      });
    }
    showPicks();
    // The download for this computer; unknown systems keep both
    var ua = navigator.userAgent;
    var apple = /iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1);
    var system = apple ? 'iphone' : /Android/i.test(ua) ? 'android' : /Windows/.test(ua) ? 'windows' : '';
    var words = { windows: 'For this PC: the Windows app. Then put the Android app on your phone.',
      android: 'For this phone: the Android app. The PC app goes on your Windows computer.',
      iphone: 'For this iPhone: no app needed, the deck runs in Safari.' };
    if (system) {
      document.getElementById('startFor').textContent = words[system];
      var first = start.querySelector('[data-get="' + (system === 'iphone' ? 'windows' : system) + '"]');
      var other = start.querySelector('[data-get="' + (system === 'android' ? 'windows' : 'android') + '"]');
      if (first && other) { first.className = 'dl primary'; other.className = 'dl'; }
      if (system === 'iphone') {
        document.getElementById('startIphone').hidden = false;
        if (other) other.hidden = true;
      }
    }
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

  // On a phone: send the Windows download to the PC (the share sheet, or a mail to yourself)
  var sendLink = document.getElementById('send-windows');
  if (sendLink && /Android|iPhone|iPad|Mobile/i.test(navigator.userAgent)) {
    sendLink.hidden = false;
    sendLink.addEventListener('click', function () {
      var url = new URL(sendLink.getAttribute('data-url'), location.href).href;
      var words = 'The Windows app for my phone deck: ' + url;
      if (navigator.share) {
        navigator.share({ title: document.title, text: words, url: url }).catch(function () {});
      } else {
        location.href = 'mailto:?subject=' + encodeURIComponent('Windows app link') + '&body=' + encodeURIComponent(words);
      }
    });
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
      // Every page shows until something is typed
      links[d].hidden = false;
    }
    var search = document.getElementById('docsSearch');
    // Each page's words come from one file, fetched when the box is first used; until then,
    // and if it can't be fetched, the pages' names are searched
    var pageWords = null;
    var askedWords = false;
    var wordsOf = function (link) {
      return link.textContent.toLowerCase() + ' ' + ((pageWords && pageWords[link.getAttribute('data-page')]) || '');
    };
    var fetchWords = function () {
      if (askedWords || !window.fetch) { return; }
      askedWords = true;
      fetch('search.json').then(function (answer) {
        if (!answer.ok) { throw new Error(String(answer.status)); }
        return answer.json();
      }).then(function (found) {
        pageWords = found;
        if (search.value) { filterDocs(); }
      }).catch(function () { askedWords = false; });
    };
    var filterDocs = function () {
      var words = search.value.toLowerCase().trim();
      for (var k = 0; k < links.length; k++) {
        links[k].hidden = !!words && wordsOf(links[k]).indexOf(words) < 0;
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
      // What matched, in words (plan 4.21)
      var found = document.getElementById('docsFound');
      if (found) {
        var shown = 0;
        for (var s = 0; s < links.length; s++) { if (!links[s].hidden) shown++; }
        found.textContent = !words ? '' : shown === 0 ? 'Nothing matches' : shown === 1 ? '1 page' : shown + ' pages';
        // Nothing matched: offer the closest pages, by how many of the words each one holds
        if (words && shown === 0) {
          var parts = words.split(/\s+/).filter(function (w) { return w.length > 2; });
          var scored = [];
          for (var c = 0; c < links.length; c++) {
            var hay = wordsOf(links[c]);
            var score = 0;
            for (var p = 0; p < parts.length; p++) {
              if (hay.indexOf(parts[p]) >= 0) { score += 2; } else if (hay.indexOf(parts[p].slice(0, 4)) >= 0) { score += 1; }
            }
            if (score > 0) { scored.push({ link: links[c], score: score }); }
          }
          scored.sort(function (a, b) { return b.score - a.score; });
          if (scored.length) {
            found.appendChild(document.createTextNode('. Closest: '));
            for (var q = 0; q < Math.min(3, scored.length); q++) {
              if (q) { found.appendChild(document.createTextNode(', ')); }
              var near = document.createElement('a');
              near.href = scored[q].link.getAttribute('href');
              near.textContent = scored[q].link.textContent.trim();
              found.appendChild(near);
            }
          }
        }
      }
    };
    search.addEventListener('focus', fetchWords);
    search.addEventListener('input', function () { fetchWords(); filterDocs(); });
    // Esc clears the box first
    search.addEventListener('keydown', function (e) {
      if (e.key === 'Escape' && search.value) { search.value = ''; search.dispatchEvent(new Event('input')); e.preventDefault(); }
    });
  }

  // Try it here: a pretend deck and a pretend stream. It changes this page only; nothing is sent anywhere.
  var tryBox = document.getElementById('try');
  if (tryBox) {
    tryBox.hidden = false;
    var names = {soon: 'Starting soon', gaming: 'Gameplay', brb: 'Be right back', chat: 'Just chatting'};
    var pretend = {scene: 'gaming', muted: false, hidden: false, cam: true, rec: false, talking: false};
    var bit = function (id) { return document.getElementById(id); };
    var stream = bit('try-stream');
    var toastTimer = 0;
    var toast = function (words) {
      var t = bit('try-toast');
      t.textContent = words;
      t.classList.add('show');
      clearTimeout(toastTimer);
      toastTimer = setTimeout(function () { t.classList.remove('show'); }, 1800);
    };
    var draw = function () {
      var keys = tryBox.querySelectorAll('[data-try="scene"]');
      for (var k = 0; k < keys.length; k++) {
        keys[k].setAttribute('aria-pressed', keys[k].getAttribute('data-scene') === pretend.scene ? 'true' : 'false');
      }
      tryBox.querySelector('[data-try="cam"]').setAttribute('aria-pressed', pretend.cam ? 'true' : 'false');
      tryBox.querySelector('[data-try="rec"]').setAttribute('aria-pressed', pretend.rec ? 'true' : 'false');
      var mic = tryBox.querySelector('.try-dock [data-try="mic"]');
      mic.setAttribute('aria-pressed', pretend.muted ? 'true' : 'false');
      mic.setAttribute('aria-label', pretend.muted ? 'Mic: muted' : 'Mic: on');
      bit('try-mic').textContent = pretend.muted ? 'Muted' : 'On';
      tryBox.querySelector('[data-try="panic"]').setAttribute('aria-pressed', pretend.hidden ? 'true' : 'false');
      bit('try-panic').textContent = pretend.hidden ? 'Undo' : 'Panic';
      stream.setAttribute('data-scene', pretend.scene);
      stream.classList.toggle('hidden-all', pretend.hidden);
      stream.classList.toggle('muted', pretend.muted);
      stream.classList.toggle('talking', pretend.talking && !pretend.muted);
      stream.classList.toggle('no-cam', !pretend.cam);
      tryBox.classList.toggle('hidden-all', pretend.hidden);
      bit('try-rec').hidden = !pretend.rec;
      bit('try-micword').textContent = pretend.muted ? 'Muted' : 'Mic on';
      var line = pretend.hidden ? 'Everything hidden · Undo brings it back' : 'On air · ' + names[pretend.scene];
      bit('try-line').textContent = line;
      bit('try-say').textContent = pretend.hidden ? 'Stream shows a safe screen, mic muted' : 'Scene: ' + names[pretend.scene] + (pretend.muted ? ', mic muted' : '');
      if (!pretend.muted || pretend.hidden) { bit('try-banner').hidden = true; }
      tryBox.querySelector('.try-phone').classList.toggle('warn', !bit('try-banner').hidden);
    };
    // As in the app, a key lights up only once the stream confirms it: a short wait first
    var confirm = function (key, change) {
      key.classList.add('busy');
      setTimeout(function () { key.classList.remove('busy'); change(); draw(); }, 120);
    };
    // The Music bar: drag up or down (or the arrow keys); the fill follows, the number snaps to 5
    var bar = tryBox.querySelector('[data-try="bar"]');
    var setLevel = function (level) {
      level = Math.max(0, Math.min(100, Math.round(level / 5) * 5));
      bar.style.setProperty('--fill', level + '%');
      bar.setAttribute('aria-valuenow', String(level));
      bar.setAttribute('aria-valuetext', level + '%');
      bit('try-level').textContent = level + '%';
      if (navigator.vibrate && bar.getAttribute('data-last') !== String(level)) { try { navigator.vibrate(4); } catch (e) {} }
      bar.setAttribute('data-last', String(level));
    };
    var fromPointer = function (event) {
      var box = bar.getBoundingClientRect();
      setLevel(100 * (box.bottom - event.clientY) / box.height);
    };
    bar.addEventListener('pointerdown', function (event) { bar.setPointerCapture(event.pointerId); fromPointer(event); });
    bar.addEventListener('pointermove', function (event) { if (bar.hasPointerCapture(event.pointerId)) { fromPointer(event); } });
    bar.addEventListener('keydown', function (event) {
      var now = Number(bar.getAttribute('aria-valuenow'));
      if (event.key === 'ArrowUp' || event.key === 'ArrowRight') { setLevel(now + 5); event.preventDefault(); }
      if (event.key === 'ArrowDown' || event.key === 'ArrowLeft') { setLevel(now - 5); event.preventDefault(); }
    });
    // A look: the deck in Midnight, Daylight, Studio or Mono; Panic stays red in every one
    var looks = tryBox.querySelectorAll('[data-look]');
    for (var l = 0; l < looks.length; l++) {
      looks[l].addEventListener('click', function (event) {
        var pick = event.currentTarget.getAttribute('data-look');
        var phone = tryBox.querySelector('.try-phone');
        phone.classList.remove('look-daylight', 'look-studio', 'look-mono');
        if (pick !== 'midnight') { phone.classList.add('look-' + pick); }
        for (var m = 0; m < looks.length; m++) { looks[m].setAttribute('aria-pressed', looks[m] === event.currentTarget ? 'true' : 'false'); }
      });
    }
    var talkTimer = 0;
    tryBox.addEventListener('click', function (event) {
      var key = event.target.closest('[data-try]');
      if (!key) { return; }
      var what = key.getAttribute('data-try');
      if (pretend.hidden && what !== 'panic' && what !== 'talk') { toast('Panic is on: press Undo first'); return; }
      if (what === 'scene') { confirm(key, function () { pretend.scene = key.getAttribute('data-scene'); }); }
      if (what === 'cam') { confirm(key, function () { pretend.cam = !pretend.cam; }); }
      if (what === 'rec') { confirm(key, function () { pretend.rec = !pretend.rec; toast(pretend.rec ? 'Recording started' : 'Recording saved'); }); }
      if (what === 'mic') { confirm(key, function () { pretend.muted = !pretend.muted; }); }
      if (what === 'panic') {
        confirm(key, function () {
          if (pretend.hidden) { pretend.hidden = false; pretend.muted = pretend.wasMuted; toast('Back as it was'); } else { pretend.wasMuted = pretend.muted; pretend.hidden = true; pretend.muted = true; }
        });
      }
      if (what === 'clip') { confirm(key, function () { toast('Clip saved'); }); }
      if (what === 'bar') { return; }
      if (what === 'sound') { confirm(key, function () { toast('Playing: Applause'); }); }
      if (what === 'talk') {
        pretend.talking = true;
        clearTimeout(talkTimer);
        talkTimer = setTimeout(function () { pretend.talking = false; draw(); }, 2500);
        if (pretend.muted && !pretend.hidden) { bit('try-banner').hidden = false; if (navigator.vibrate) { navigator.vibrate(120); } }
        draw();
      }
    });
    // The pretend stream's clock and the countdown on Starting soon
    var seconds = 0;
    var clock = function (n) { return Math.floor(n / 60) + ':' + ('0' + (n % 60)).slice(-2); };
    setInterval(function () {
      seconds += 1;
      bit('try-time').textContent = clock(seconds);
      bit('try-count').textContent = clock(Math.max(0, 120 - seconds % 121));
    }, 1000);
    draw();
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
  // The phone's menu closes once a link in it is picked, or on a tap outside it
  var menu = document.querySelector('.top-menu');
  if (menu) {
    menu.addEventListener('click', function (event) {
      if (event.target.closest && event.target.closest('a')) { menu.open = false; }
    });
    document.addEventListener('click', function (event) {
      if (menu.open && !menu.contains(event.target)) { menu.open = false; }
    });
  }
}());
