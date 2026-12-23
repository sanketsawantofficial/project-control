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

  // Docs: the pages that answer what's typed, best first; the full list comes back when
  // the box is empty
  var docsMenu = document.getElementById('docsMenu');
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
    var fetchWords = function () {
      if (askedWords || !window.fetch) { return; }
      askedWords = true;
      fetch('search.json').then(function (answer) {
        if (!answer.ok) { throw new Error(String(answer.status)); }
        return answer.json();
      }).then(function (found) {
        // Kept in small letters too, to look through
        Object.keys(found).forEach(function (page) {
          found[page].low = found[page].text.toLowerCase();
          found[page].heads = found[page].heads.toLowerCase();
        });
        pageWords = found;
        if (search.value) { filterDocs(); }
      }).catch(function () { askedWords = false; });
    };
    // How well a page answers what was typed: its name first, then its headings, then how
    // often its words say it. 0: not at all. A word matches from its start ("mic" finds
    // "mics", never "dynamic")
    var times = function (text, word) {
      var count = 0;
      for (var i = text.indexOf(word); i >= 0 && count < 20; i = text.indexOf(word, i + word.length)) {
        if (i === 0 || !/[a-z0-9]/.test(text.charAt(i - 1))) { count++; }
      }
      return count;
    };
    var scoreOf = function (link, parts) {
      var page = (pageWords && pageWords[link.getAttribute('data-page')]) || {};
      var name = link.textContent.trim().toLowerCase();
      var heads = page.heads || '';
      var text = page.low || '';
      var score = 0;
      for (var p = 0; p < parts.length; p++) {
        var inName = times(name, parts[p]);
        var inHeads = times(heads, parts[p]);
        var inText = times(text, parts[p]);
        if (!inName && !inHeads && !inText) { return 0; }
        score += (inName ? 100 + (name.indexOf(parts[p]) === 0 ? 40 : 0) : 0) + Math.min(inHeads, 4) * 15 + Math.min(inText, 20);
      }
      return score;
    };
    // The words around the first match, so a result says why it's there
    var lineOf = function (link, word) {
      var page = (pageWords && pageWords[link.getAttribute('data-page')]) || {};
      var text = page.text || '';
      // Past the page's own name, which is over the line already
      var start = text.indexOf(link.textContent.trim()) === 0 ? link.textContent.trim().length : 0;
      var at = (page.low || '').indexOf(word, start);
      if (at < 0) { return ''; }
      var from = at < start + 40 ? start : text.indexOf(' ', at - 40) + 1;
      return (from > start ? '… ' : '') + text.slice(from, from + 110).trim().replace(/\s+\S*$/, '') + ' …';
    };
    var hits = document.createElement('ol');
    hits.className = 'docs-hits';
    hits.id = 'docsHits';
    hits.setAttribute('aria-label', 'Pages found, best first');
    hits.hidden = true;
    docsMenu.parentNode.appendChild(hits);
    var filterDocs = function () {
      var words = search.value.toLowerCase().trim();
      var parts = words.split(/\s+/).filter(Boolean);
      var found = document.getElementById('docsFound');
      while (hits.firstChild) { hits.removeChild(hits.firstChild); }
      hits.hidden = !words;
      docsMenu.hidden = !!words;
      if (!words) { found.textContent = ''; return; }
      var scored = [];
      for (var k = 0; k < links.length; k++) {
        var score = scoreOf(links[k], parts);
        if (score > 0) { scored.push({ link: links[k], score: score, at: k }); }
      }
      var closest = false;
      // Nothing holds every word: the closest pages, by how many of the words each one has
      if (!scored.length) {
        closest = true;
        for (var c = 0; c < links.length; c++) {
          var near = 0;
          for (var q = 0; q < parts.length; q++) {
            if (parts[q].length > 2) { near += scoreOf(links[c], [parts[q]]) ? 2 : scoreOf(links[c], [parts[q].slice(0, 4)]) ? 1 : 0; }
          }
          if (near > 0) { scored.push({ link: links[c], score: near, at: c }); }
        }
      }
      scored.sort(function (a, b) { return b.score - a.score || a.at - b.at; });
      if (closest) { scored = scored.slice(0, 3); }
      for (var h = 0; h < scored.length; h++) {
        var row = document.createElement('li');
        var hit = document.createElement('a');
        hit.href = scored[h].link.getAttribute('href');
        var name = document.createElement('b');
        name.textContent = scored[h].link.textContent.trim();
        hit.appendChild(name);
        var line = lineOf(scored[h].link, parts[0]);
        if (line) {
          var why = document.createElement('span');
          why.textContent = line;
          hit.appendChild(why);
        }
        row.appendChild(hit);
        hits.appendChild(row);
      }
      // What matched, in words (plan 4.21), and what Enter opens
      found.textContent = !scored.length ? 'Nothing matches'
        : closest ? 'Nothing matches all of it. Closest:'
        : (scored.length === 1 ? '1 page' : scored.length + ' pages, best first') + '. Enter opens the first.';
    };
    search.addEventListener('focus', fetchWords);
    search.addEventListener('input', function () { fetchWords(); filterDocs(); });
    // Esc clears the box first
    // Enter opens the best page; Down goes into the list
    search.addEventListener('keydown', function (e) {
      var first = hits.querySelector('a');
      if (e.key === 'Enter' && first) { e.preventDefault(); first.click(); return; }
      if (e.key === 'ArrowDown' && first) { e.preventDefault(); first.focus(); return; }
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
