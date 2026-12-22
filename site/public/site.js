/* Small touches, no tracking: this device's own app first, the look button, the ready decks'
   picks, the docs search and "Did this help?". Everything works without this file too. */
(function () {
  'use strict';
  var root = document.documentElement;
  var all = function (find) { return Array.prototype.slice.call(document.querySelectorAll(find)); };

  // This device's own app first: classes site.css reads
  var ua = navigator.userAgent;
  var apple = /iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1);
  if (apple) { root.classList.add('is-phone', 'is-iphone'); }
  else if (/Android/i.test(ua)) { root.classList.add('is-phone', 'is-android'); }

  // On a phone: send the Windows download to the PC (the share sheet, or a mail to yourself)
  all('.send-windows').forEach(function (button) {
    button.addEventListener('click', function () {
      var url = new URL(button.getAttribute('data-url'), location.href).href;
      var words = 'The Windows app for my phone deck: ' + url;
      if (navigator.share) {
        navigator.share({ title: document.title, text: words, url: url }).catch(function () {});
      } else {
        location.href = 'mailto:?subject=' + encodeURIComponent('Windows app link') + '&body=' + encodeURIComponent(words);
      }
    });
  });

  // The menus close on a tap outside them, on Esc, and once a link in them is picked
  all('.menu, .docs-menu').forEach(function (menu) {
    document.addEventListener('click', function (event) {
      if (menu.open && (!menu.parentNode.contains(event.target) || event.target.closest('a'))) { menu.open = false; }
    });
    menu.addEventListener('keydown', function (event) {
      if (event.key === 'Escape' && menu.open) { menu.open = false; menu.querySelector('summary').focus(); }
    });
  });

  // Ready decks: the picks show their decks, and stay in this browser only
  var decks = document.getElementById('decks');
  if (decks) {
    var KEY = 'start-picks';
    var picks = [];
    try { picks = JSON.parse(localStorage.getItem(KEY) || '[]') || []; } catch (e) { picks = []; }
    var buttons = all('.pick[data-use]');
    var cards = all('.deck[data-uses]');
    var show = function () {
      var shown = 0;
      buttons.forEach(function (button) {
        button.setAttribute('aria-pressed', picks.indexOf(button.getAttribute('data-use')) >= 0 ? 'true' : 'false');
      });
      cards.forEach(function (card) {
        var fits = !picks.length || card.getAttribute('data-uses').split(' ').some(function (use) { return picks.indexOf(use) >= 0; });
        card.hidden = !fits;
        if (fits) { shown++; }
      });
      document.getElementById('deckCount').textContent = picks.length ? (shown === 1 ? '1 deck fits' : shown + ' decks fit') : '';
    };
    buttons.forEach(function (button) {
      button.addEventListener('click', function () {
        var use = button.getAttribute('data-use');
        var at = picks.indexOf(use);
        if (at >= 0) { picks.splice(at, 1); } else { picks.push(use); }
        try { localStorage.setItem(KEY, JSON.stringify(picks)); } catch (e) { /* kept for this visit only */ }
        show();
      });
    });
    show();
  }

  // The docs list opens as soon as something is typed in the search
  var docsMenu = document.getElementById('docsMenu');
  if (docsMenu) {
    var box = document.getElementById('docsSearch');
    box.addEventListener('input', function () { docsMenu.open = !!box.value; });
  }

  // Docs: filter the list of pages as you type.
  var docsNav = document.getElementById('docsNav');
  if (docsNav) {
    var links = docsNav.querySelectorAll('a');
    for (var d = 0; d < links.length; d++) {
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

  // A wide table scrolls sideways on a phone: the keyboard has to be able to reach it
  var tables = document.querySelectorAll('.prose table');
  for (var n = 0; n < tables.length; n++) {
    if (tables[n].scrollWidth > tables[n].clientWidth) { tables[n].tabIndex = 0; }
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
