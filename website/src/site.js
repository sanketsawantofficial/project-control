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

  // The laptop app tabs: one picture at a time.
  var tabs = document.querySelectorAll('.showcase [role="tab"]');
  var shots = document.querySelectorAll('.showcase .shot');
  function show(index) {
    for (var i = 0; i < tabs.length; i++) {
      tabs[i].setAttribute('aria-selected', i === index ? 'true' : 'false');
      tabs[i].setAttribute('aria-pressed', i === index ? 'true' : 'false');
      shots[i].className = 'shot' + (i === index ? ' on' : '');
    }
  }
  for (var t = 0; t < tabs.length; t++) {
    tabs[t].addEventListener('click', (function (index) {
      return function () { show(index); };
    }(t)));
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
}());
