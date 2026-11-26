/* The laptop app window. Asks the app what OBS confirmed once a second, while the
   window is open, and shows it. Labels and names are always set as text. */
(function () {
  'use strict';

  var token = (location.search.match(/[?&]t=([^&]+)/) || [])[1] || '';
  var data = null;
  var clockOffset = 0;
  var deckPage = 0;
  var busy = false;

  var ICONS = window.DECK_ICONS || {};
  function $(id) { return document.getElementById(id); }
  var MAX_KEYS = 48; // a page's keys, as settings.py allows

  function icon(name) {
    var ns = 'http://www.w3.org/2000/svg';
    var svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    var path = document.createElementNS(ns, 'path');
    path.setAttribute('d', ICONS[name] || ICONS.app);
    svg.appendChild(path);
    return svg;
  }

  // A small square button with an icon only: its name in a tooltip and for screen readers.
  function iconButton(iconName, label, danger) {
    var b = document.createElement('button');
    b.type = 'button';
    b.className = 'btn quiet icon-btn s' + (danger ? ' danger-text' : '');
    b.title = label;
    b.setAttribute('aria-label', label);
    b.appendChild(icon(iconName));
    return b;
  }

  // Buttons marked data-icon get their icon in front of their words (or alone, with a
  // tooltip and a label for screen readers, where the meaning is plain).
  Array.prototype.forEach.call(document.querySelectorAll('[data-icon]'), function (button) {
    button.insertBefore(icon(button.getAttribute('data-icon')), button.firstChild);
  });

  // Talking to the app

  function get() {
    return fetch('/api/state?t=' + token, {cache: 'no-store'}).then(function (r) {
      if (!r.ok) { throw new Error(r.status); }
      return r.json();
    });
  }

  function act(what, extra) {
    var body = {t: token, what: what};
    for (var key in extra || {}) { body[key] = extra[key]; }
    return fetch('/api/do', {
      method: 'POST',
      headers: {'Content-Type': 'application/json'},
      body: JSON.stringify(body)
    }).then(function (r) {
      return r.json().catch(function () { return {ok: false, text: 'The app answered strangely. Try again.'}; });
    }).catch(function () {
      // The app stopped or the network broke: every caller still gets an answer to show
      return {ok: false, text: 'Lost the app. Is it still running?'};
    });
  }

  function poll() {
    if (document.hidden) { return; }
    get().then(function (fresh) {
      data = fresh;
      if (typeof data.state.now === 'number') {
        clockOffset = data.state.now - Date.now() / 1000;
      }
      render();
    }).catch(function () {
      setConn('bad', 'App stopped');
    });
  }

  // Pages

  // Pages that became a part of Settings: their old addresses still lead there
  var MOVED = {micguard: 'set-mic', you: 'set-you'};

  function showPage() {
    var page = (location.hash || '#home').slice(1);
    if (MOVED[page]) {
      var section = MOVED[page];
      history.replaceState(null, '', '#settings');
      page = 'settings';
      setTimeout(function () { if ($(section)) { $(section).scrollIntoView({block: 'start'}); } }, 0);
    }
    if (!$('page-' + page)) { page = 'home'; }
    var pages = document.querySelectorAll('.page');
    for (var i = 0; i < pages.length; i++) {
      pages[i].hidden = pages[i].id !== 'page-' + page;
    }
    var links = document.querySelectorAll('.nav a');
    for (var j = 0; j < links.length; j++) {
      links[j].classList.toggle('on', links[j].getAttribute('data-page') === page);
    }
  }

  function setConn(kind, words) {
    $('conn').className = 'conn ' + kind;
    $('connText').textContent = words;
  }

  function clock(seconds) {
    seconds = Math.max(0, Math.floor(seconds));
    var h = Math.floor(seconds / 3600);
    var m = Math.floor(seconds / 60) % 60;
    var s = seconds % 60;
    return (h ? h + ':' : '') + (h && m < 10 ? '0' : '') + m + ':' + (s < 10 ? '0' : '') + s;
  }

  function streamWords(state) {
    if (state.stream === 'live' && state.liveSince) {
      return 'Live ' + clock(Date.now() / 1000 + clockOffset - state.liveSince);
    }
    return {starting: 'Going live…', stopping: 'Ending…', reconnecting: 'Reconnecting stream…'}[state.stream] || 'Off air';
  }

  function render() {
    if (!data) { return; }
    document.querySelector('.main').classList.remove('loading'); // the app answered: no more shapes
    var state = data.state;
    var connected = state.obs === 'connected';
    document.title = data.app;
    var practice = !!state.practice;
    $('practice').hidden = !practice;
    // A deck with no OBS key (Meetings, Work…) doesn't need OBS: nothing here asks for it.
    var obsView = data.deck.usesObs !== false || connected;
    var useObs = data.settings.useObs !== false;
    // Without OBS (Settings), its pages leave the sidebar too.
    var obsLinks = document.querySelectorAll('.nav a[data-page="obs"], .nav a[data-page="micguard"]');
    for (var o = 0; o < obsLinks.length; o++) { obsLinks[o].hidden = !useObs; }
    $('useObs').checked = useObs;
    fillChat();
    renderBackups();
    renderUpdates();
    renderSounds();
    drawMe();
    if (obsView) {
      setConn(connected ? (practice ? 'bad' : 'ok') : 'bad',
        connected ? (practice ? 'Practice OBS (not real)' : 'Connected to OBS') : 'OBS is closed');
    } else {
      setConn('ready', 'Ready');
    }

    // Alerts
    var alerts = data.alerts || [];
    var alert = $('alert');
    alert.hidden = alerts.length === 0;
    alert.textContent = alerts.map(function (a) { return a.text; }).join(' · ');
    alert.className = 'alert' + (alerts.length && alerts[0].kind !== 'mic_guard' ? ' calm' : '');

    // Home
    var profile = data.settings.activeProfile;
    $('homeSub').textContent = !obsView ? 'Everything on this deck runs on this laptop.' :
      (connected ? 'Everything here is what OBS has confirmed.' : (state.text || 'Waiting for OBS.'));
    $('statusCard').hidden = !obsView;
    $('readyCard').hidden = obsView;
    $('readyText').textContent = 'Your phone shows the ' + profile + ' deck. It works without OBS.';
    var obsTiles = document.querySelectorAll('.obs-only');
    for (var k = 0; k < obsTiles.length; k++) { obsTiles[k].hidden = !obsView; }
    renderPrecheck(connected && !state.live && obsView);
    var deckCount = data.settings.profiles.length;
    $('tileDeck').textContent = profile;
    $('tileDeckNote').textContent = deckCount > 1 ?
      deckCount + ' decks · switch on your phone' : 'Add more on the Deck page';
    $('tally').className = 'tally' + (state.live ? ' live' : '');
    $('tallyText').textContent = connected ? streamWords(state) : 'OBS is closed';
    $('scene').textContent = connected ? (state.scene || '—') : '—';
    var v = connected ? state.vertical : null; // the vertical canvas, from its plugin
    $('vline').hidden = !v;
    if (v) {
      $('vline').className = 'scene vline' + (v.live ? ' live' : '');
      $('vwords').textContent = (v.live ? (v.liveSince ? 'Live ' + clock(Date.now() / 1000 + clockOffset - v.liveSince) : 'Live') : 'Off air') +
        (v.scene ? ' · ' + v.scene : '') + (v.recording ? ' · Recording' : '');
    }
    document.querySelector('.status').classList.toggle('live', !!state.live);
    $('panic').disabled = !connected || !data.deck.panic;
    $('undo').disabled = !state.canUndo;

    var phones = data.phones.length;
    $('tilePhones').textContent = data.phonesConnected + ' connected';
    $('tilePhones').className = data.phonesConnected ? 'good' : '';
    $('tilePhonesNote').textContent = phones ? phones + ' paired' : 'None paired yet: connect one';
    $('navPhones').textContent = data.phonesConnected ? String(data.phonesConnected) : '';

    var mic = state.mic;
    $('tileMic').textContent = !connected ? '—' : (mic === 'muted' ? 'Muted' : (mic === 'on' ? 'On' : 'Not found'));
    $('tileMic').className = mic === 'muted' ? 'bad' : (mic === 'on' ? 'good' : '');
    $('tileMicNote').textContent = data.micGuard.on ? 'Mic Guard is on' : 'Mic Guard is off';

    $('tileRec').textContent = !connected ? '—' : (state.recording ? 'Recording' : 'Off');
    $('tileRec').className = state.recording ? 'bad' : '';
    var replay = state.replay;
    $('tileReplay').textContent = !connected ? '—' : (replay === true ? 'On' : (replay === false ? 'Off' : 'Not set up'));
    $('tileReplay').className = replay === true ? 'good' : (replay === false && state.live ? 'warnc' : '');
    $('tileReplayNote').textContent = replay === false ? 'Clips won’t save. Start it in OBS’s Controls.' : 'For the Clip key.';

    renderPhones();
    renderDecks();
    renderDeck(state);
    if (data.settings.welcomed === false && !chooserDismissed && $('chooser').hidden) {
      openChooser('welcome');
    } else if (tourAt < 0 && !tourDone() && $('chooser').hidden && $('importer').hidden && !draft) {
      startTour(); // once per laptop, after "What will you use it for?"
    }

    // Mic Guard
    $('mgOn').checked = !!data.micGuard.on;
    $('mgOnText').textContent = data.micGuard.on ? 'On' : 'Off';
    $('mgMic').textContent = 'Watching: ' + (data.micGuard.mic || 'no mic found in OBS');
    $('mgLevel').textContent = data.micGuard.thresholdDb + ' dB';

    // In OBS, About
    $('dockUrl').textContent = data.dockUrl;
    $('aboutName').textContent = data.app;
    var build = data.build || {};
    $('sideVersion').textContent = 'Version ' + data.version;
    $('aboutVersion').textContent = 'Version ' + data.version +
      (build.build && build.build !== 'dev' ? ' · build ' + build.build + (build.date ? ' · ' + build.date.slice(0, 10) : '') : ' · from the code');
  }

  // Before you go live: every check, passed or not, with one-click fixes.
  var precheckDrawn = '';

  function renderPrecheck(show) {
    $('precheckCard').hidden = !show;
    var checks = data.precheck || [];
    var drawn = JSON.stringify(checks);
    if (!show || drawn === precheckDrawn) { return; } // redrawn on a change only
    precheckDrawn = drawn;
    var list = $('precheckList');
    var passed = $('precheckOk');
    list.textContent = '';
    passed.textContent = '';
    checks.forEach(function (check) {
      var li = document.createElement('li');
      li.className = check.ok ? 'ok' : 'bad';
      li.appendChild(icon(check.ok ? 'check' : 'shield'));
      var words = document.createElement('span');
      words.textContent = check.words;
      li.appendChild(words);
      if (check.ok) { passed.appendChild(li); return; } // small, all on one line
      if (!check.ok && check.fix) {
        var fix = document.createElement('button');
        fix.type = 'button';
        fix.className = 'btn primary';
        fix.textContent = check.fixWords || 'Fix';
        fix.addEventListener('click', function () {
          fix.disabled = true;
          act('fix', {what_fix: check.fix}).then(function (r) { toast(r.text, !r.ok); poll(); });
        });
        li.appendChild(fix);
      }
      list.appendChild(li);
    });
  }

  function ago(seconds) {
    var minutes = Math.max(0, Math.floor((Date.now() / 1000 - seconds) / 60));
    if (minutes < 1) { return 'just now'; }
    if (minutes < 60) { return minutes + (minutes === 1 ? ' minute ago' : ' minutes ago'); }
    var hours = Math.floor(minutes / 60);
    return hours + (hours === 1 ? ' hour ago' : ' hours ago');
  }

  function renderPhones() {
    var list = $('phoneList');
    var ids = data.phones.map(function (p) {
      return p.id + ':' + p.name + ':' + (p.online ? 1 : 0) + ':' + (p.seen ? Math.floor((Date.now() / 1000 - p.seen) / 60) : '');
    }).join(',');
    if (list.getAttribute('data-ids') !== ids) {
      list.setAttribute('data-ids', ids);
      list.textContent = '';
      if (!data.phones.length) {
        var none = document.createElement('li');
        none.className = 'muted';
        none.textContent = 'None yet.';
        list.appendChild(none);
      }
      data.phones.forEach(function (phone) {
        var li = document.createElement('li');
        var name = document.createElement('span');
        name.className = 'phone-name';
        var title = document.createElement('b');
        title.appendChild(icon(phone.kind === 'tablet' ? 'tablet' : 'vertical'));
        title.appendChild(document.createTextNode(phone.name));
        var status = document.createElement('small');
        status.className = phone.online ? 'phone-status on' : 'phone-status';
        status.textContent = phone.online ? 'Connected now' : (phone.seen ? 'Last seen ' + ago(phone.seen) : 'Not connected since the app started');
        name.appendChild(title);
        name.appendChild(status);
        var remove = iconButton('trash', 'Remove ' + phone.name, true);
        remove.addEventListener('click', function () {
          ask({title: 'Remove ' + phone.name + '?', text: 'It will need the QR code again to connect.', ok: 'Remove', danger: true}).then(function (yes) {
            if (!yes) { return; }
            act('remove', {id: phone.id}).then(function (r) { toast(r.text, !r.ok); poll(); });
          });
        });
        var rename = iconButton('edit', 'Rename ' + phone.name);
        rename.addEventListener('click', function () {
          ask({title: 'Rename this phone', input: phone.name, ok: 'Save'}).then(function (typed) {
            if (!typed) { return; }
            act('rename_phone', {id: phone.id, name: typed}).then(function (r) {
              toast(r.text, !r.ok);
              list.setAttribute('data-ids', '');
              poll();
            });
          });
        });
        var buttons = document.createElement('span');
        buttons.className = 'phone-buttons';
        buttons.appendChild(rename);
        buttons.appendChild(remove);
        li.appendChild(name);
        li.appendChild(buttons);
        list.appendChild(li);
      });
    }

    var box = $('waiting');
    var wids = data.waiting.map(function (w) { return w.id; }).join(',');
    if (box.getAttribute('data-ids') !== wids) {
      box.setAttribute('data-ids', wids);
      box.textContent = '';
      box.hidden = data.waiting.length === 0;
      data.waiting.forEach(function (w) {
        var row = document.createElement('div');
        row.className = 'row';
        var words = document.createElement('span');
        words.textContent = 'A phone called "' + w.name + '" typed the code. Pair it?';
        var yes = document.createElement('button');
        yes.className = 'btn primary';
        yes.type = 'button';
        yes.textContent = 'Yes, pair it';
        var no = document.createElement('button');
        no.className = 'btn quiet';
        no.type = 'button';
        no.textContent = 'No';
        yes.addEventListener('click', function () { act('approve', {id: w.id, answer: 'yes'}).then(poll); });
        no.addEventListener('click', function () { act('approve', {id: w.id, answer: 'no'}).then(poll); });
        row.appendChild(words);
        row.appendChild(yes);
        row.appendChild(no);
        box.appendChild(row);
      });
      if (data.waiting.length) { location.hash = '#phones'; }
    }
  }

  // Deck: shows the deck; in edit mode, a draft copy that only Save sends

  var draft = null; // {pages, panic} while editing
  var selected = -1; // key index being edited on deckPage
  var picking = false; // Select keys: clicks pick keys for a change to all of them
  var picked = []; // their indexes on deckPage
  var lists = {scenes: [], sources: []};

  function clone(x) { return JSON.parse(JSON.stringify(x)); }

  // The deck being shown and edited is the profile in use.
  function activeProfile() {
    var profiles = data.settings.profiles;
    for (var i = 0; i < profiles.length; i++) {
      if (profiles[i].name === data.settings.activeProfile) { return profiles[i]; }
    }
    return profiles[0];
  }

  function deckPages() {
    if (draft) { return draft.pages; }
    return activeProfile().pages;
  }

  // A folder open on the Deck page: its key's place on the deck's own pages.
  var folderAt = null; // {page, index}

  function folderKey() {
    if (!folderAt) { return null; }
    var page = deckPages()[folderAt.page];
    var key = page && page.keys[folderAt.index];
    if (key && key.folder) { return key; }
    folderAt = null; // the folder went (another deck, deleted, cancelled)
    return null;
  }

  // The pages on show: the deck's, or the open folder's.
  function levelPages() {
    var key = folderKey();
    return key ? key.folder : deckPages();
  }

  function openFolder(index) {
    folderAt = {page: deckPage, index: index};
    deckPage = 0;
    closeDrawer();
    render();
  }

  function leaveFolder() {
    if (folderAt) { deckPage = folderAt.page; }
    folderAt = null;
    closeDrawer();
    render();
  }

  // Key search: every key on every page of the deck (and inside its folders), by its
  // name or what it does. A result opens its page and lights the key up.
  var foundKey = null; // {label} to light up after the jump
  function keyWords(key) {
    var words = [key.label || ''];
    var steps = key.steps || (key.action ? [key.action] : []);
    steps.forEach(function (step) {
      for (var field in step) {
        if (Object.prototype.hasOwnProperty.call(step, field) && typeof step[field] === 'string') { words.push(step[field]); }
      }
      var type = typeOf(step.do);
      if (type) { words.push(type.label); }
    });
    if (key.second) { words.push(key.second.label || ''); }
    return words.join(' ').toLowerCase();
  }

  function findKeys(text) {
    var query = text.trim().toLowerCase();
    var found = [];
    if (!query) { return found; }
    deckPages().forEach(function (page, p) {
      page.keys.forEach(function (key, k) {
        if (keyWords(key).indexOf(query) >= 0) { found.push({where: [page.name], page: p, key: key}); }
        (key.folder || []).forEach(function (inner, f) {
          inner.keys.forEach(function (child) {
            if (keyWords(child).indexOf(query) >= 0) {
              found.push({where: [page.name, key.label, inner.name], page: p, folder: k, folderPage: f, key: child});
            }
          });
        });
      });
    });
    return found.slice(0, 30);
  }

  function drawFound() {
    var list = $('keyFound');
    var text = $('keyFind').value;
    var found = findKeys(text);
    list.textContent = '';
    list.hidden = !text.trim();
    if (!text.trim()) { return; }
    if (!found.length) {
      var none = document.createElement('li');
      none.className = 'muted small';
      none.textContent = 'No key matches \u201c' + text.trim() + '\u201d.';
      list.appendChild(none);
      return;
    }
    found.forEach(function (hit) {
      var li = document.createElement('li');
      var b = document.createElement('button');
      b.type = 'button';
      var name = document.createElement('b');
      name.textContent = hit.key.label;
      var where = document.createElement('span');
      where.className = 'muted small';
      where.textContent = hit.where.join(' \u203a ');
      b.appendChild(name);
      b.appendChild(where);
      b.addEventListener('click', function () {
        if (hit.folder !== undefined) {
          folderAt = {page: hit.page, index: hit.folder};
          deckPage = hit.folderPage;
        } else {
          folderAt = null;
          deckPage = hit.page;
        }
        foundKey = hit.key.label;
        selected = -1;
        closeDrawer();
        $('keyFind').value = '';
        drawFound();
        render();
      });
      li.appendChild(b);
      list.appendChild(li);
    });
  }
  $('keyFind').addEventListener('input', drawFound);
  $('keyFind').addEventListener('keydown', function (event) {
    if (event.key === 'Enter') {
      var first = $('keyFound').querySelector('button');
      if (first) { first.click(); }
    } else if (event.key === 'Escape') {
      $('keyFind').value = '';
      drawFound();
    }
  });

  function folderSize(key) {
    var count = 0;
    key.folder.forEach(function (page) { count += page.keys.length; });
    return count;
  }

  function renderDeck(state) {
    if (!draft) { picking = false; picked = []; } // selecting is part of editing
    var pages = levelPages();
    if (deckPage >= pages.length) { deckPage = Math.max(0, pages.length - 1); }
    var inside = folderKey();
    $('crumbs').hidden = !inside;
    if (inside) {
      $('crumbFrom').textContent = deckPages()[folderAt.page].name;
      $('crumbName').textContent = inside.label;
    }
    $('page-deck').classList.toggle('editing', !!draft);
    // While editing, one deck is on the table: the deck list and sharing wait.
    $('decks').hidden = !!draft;
    $('deckSub').textContent = draft ?
      'Editing ' + draft.profile + '. Click a key to change it; Save when you’re done.' :
      'Your phone shows the deck in use. Click a key to run it; Edit deck to change it.';
    $('pageTools').hidden = !draft;
    $('addObsScenes').hidden = !!folderAt;
    // Using the deck: the keys and where pages sit. Editing: everything else too.
    $('keyFindBox').hidden = !draft;
    if (!draft) { $('keyFound').hidden = true; }
    if (!draft) { $('panicCard').hidden = true; } // Panic opens from the bar while editing
    $('editMore').hidden = !!draft;
    $('dragHint').hidden = !draft;
    $('panicAdd').hidden = !draft;
    $('editCancel').hidden = !draft;
    $('editToggle').textContent = draft ? 'Save deck' : 'Edit deck';

    drawTabs(pages);

    var holder = $('deckKeys');
    holder.textContent = '';
    var keys = pages[deckPage] ? pages[deckPage].keys : [];
    keys.forEach(function (key, index) {
      var el = document.createElement('div');
      var label = document.createElement('b');
      label.textContent = key.label;
      var kind = document.createElement('span');
      if (key.folder) {
        el.className = 'key folder' + (draft && index === selected ? ' selected' : '');
        el.appendChild(icon(ICONS[key.icon] ? key.icon : 'folder'));
        var size = folderSize(key);
        kind.textContent = 'Folder · ' + size + (size === 1 ? ' key' : ' keys');
      } else {
        var many = isMany(key);
        var first = key.steps ? key.steps[0] : key.action;
        var target = !many && first.do === 'scene' ? first.name : '';
        el.className = 'key' + (!draft && target && target === state.scene ? ' on' : '') +
          (draft && index === selected ? ' selected' : '');
        var kindType = many ? null : typeOf(first.do);
        var fallback = many ? 'steps' : (kindType ? kindType.icon : 'app');
        el.appendChild(icon(ICONS[key.icon] ? key.icon : fallback));
        kind.textContent = many ? key.steps.length + ' steps' : (kindType ? kindType.label : first.do);
        if (key.second) { kind.textContent = 'Two-way \u00b7 then ' + key.second.label; }
      }
      el.appendChild(label);
      el.appendChild(kind);
      if (key.color) { el.setAttribute('data-color', key.color); }
      if (key.hidden) {
        el.classList.add('hidden-key');
        kind.textContent = 'Hidden on the phone';
      }
      if (foundKey && key.label === foundKey) {
        el.classList.add('found'); // the key just searched for: lit up for a moment
        setTimeout(function () { el.classList.remove('found'); }, 1600);
        if (el.scrollIntoView) { setTimeout(function () { el.scrollIntoView({block: 'nearest'}); }, 0); }
      }
      if (draft && picking) {
        el.tabIndex = 0;
        el.setAttribute('role', 'checkbox');
        el.setAttribute('aria-checked', picked.indexOf(index) >= 0 ? 'true' : 'false');
        if (picked.indexOf(index) >= 0) { el.classList.add('picked'); }
        el.addEventListener('click', function () { pickKey(index); });
      } else if (draft) {
        el.tabIndex = 0;
        el.addEventListener('click', function () { openKey(index); });
        dragKey(el, index);
      } else if (key.folder) {
        el.tabIndex = 0;
        el.setAttribute('role', 'button');
        el.addEventListener('click', function () { openFolder(index); });
      } else {
        // Not editing: a click presses the key, just like a tap on the phone
        el.tabIndex = 0;
        el.setAttribute('role', 'button');
        el.title = 'Click to run it · Edit deck to change it';
        var address = (folderAt ? folderAt.page + '.' + folderAt.index + '.' : '') + deckPage + '.' + index;
        var press = function () {
          el.classList.add('pressed');
          act('press', {key: address}).then(function (r) {
            el.classList.remove('pressed');
            toast(r.text, !r.ok);
            poll();
          });
        };
        el.addEventListener('click', press);
        el.addEventListener('keydown', function (event) {
          if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); press(); }
        });
      }
      holder.appendChild(el);
    });
    foundKey = null;
    renderBulk();
    if (draft && !picking) {
      var add = document.createElement('div');
      add.className = 'key add';
      add.tabIndex = 0;
      add.textContent = '+ Add key';
      add.addEventListener('click', addKey);
      holder.appendChild(add);
    }
    renderPanic();
    renderBar();
    renderMissing();
    renderSuggest();
  }

  // Favourites: suggestions from key counts (kept on this laptop). Applied only on a click.
  // Rare by design: "Not now" rests every suggestion for two weeks, and Settings turns them off.
  var DISMISS_STORE = 'deck.dismissedSuggestions';
  var REST_STORE = 'deck.suggestRestUntil';
  var OFF_STORE = 'deck.suggestOff';
  var REST_DAYS = 14;

  function dismissed() {
    try { return JSON.parse(localStorage.getItem(DISMISS_STORE) || '[]') || []; } catch (e) { return []; }
  }

  function suggestionsResting() {
    try {
      if (localStorage.getItem(OFF_STORE) === '1') { return true; }
      return Date.now() < Number(localStorage.getItem(REST_STORE) || 0);
    } catch (e) { return false; }
  }

  function currentSuggestion() {
    var suggest = data.suggest || {};
    var skip = dismissed();
    var options = [
      {kind: 'favourites', labels: suggest.favourites || [], title: 'Your most-used keys: put them first?',
        button: 'Put them first'},
      {kind: 'less_used', labels: suggest.lessUsed || [], title: 'Not pressed for two weeks: tuck them into a folder?',
        button: 'Into a folder'}
    ];
    for (var i = 0; i < options.length; i++) {
      var option = options[i];
      option.id = option.kind + ':' + option.labels.join('|');
      if (option.labels.length && skip.indexOf(option.id) < 0) { return option; }
    }
    return null;
  }

  function renderSuggest() {
    var option = currentSuggestion();
    var card = $('suggestCard');
    var live = data.state && data.state.stream === 'live';
    card.hidden = !!draft || !!folderAt || !option || live || suggestionsResting();
    if (card.hidden) { return; }
    $('suggestTitle').textContent = option.title;
    $('suggestNames').textContent = option.labels.join(', ');
    $('suggestApply').textContent = option.button;
  }

  $('suggestApply').addEventListener('click', function () {
    var option = currentSuggestion();
    if (!option) { return; }
    act('suggest_apply', {kind: option.kind}).then(function (r) { toast(r.text, !r.ok); poll(); });
  });
  $('suggestSkip').addEventListener('click', function () {
    var option = currentSuggestion();
    if (!option) { return; }
    try {
      localStorage.setItem(DISMISS_STORE, JSON.stringify(dismissed().concat([option.id]).slice(-20)));
      localStorage.setItem(REST_STORE, String(Date.now() + REST_DAYS * 86400000));
    } catch (e) { /* this time only */ }
    renderSuggest();
    toast('No suggestions for two weeks. Turn them off in Settings.');
  });
  try { $('suggestOn').checked = localStorage.getItem(OFF_STORE) !== '1'; } catch (e) { /* default on */ }
  $('suggestOn').addEventListener('change', function () {
    try { localStorage.setItem(OFF_STORE, $('suggestOn').checked ? '0' : '1'); } catch (e) { /* this time only */ }
    if ($('suggestOn').checked) {
      try { localStorage.removeItem(REST_STORE); } catch (e) { /* fine */ }
    }
    toast($('suggestOn').checked ? 'Suggestions on' : 'Suggestions off');
    renderSuggest();
  });
  // Updates: off unless turned on; then a note on Home when the website has a newer one.
  function renderUpdates() {
    var on = !!data.settings.checkUpdates;
    if (document.activeElement !== $('updatesOn')) { $('updatesOn').checked = on; }
    var newer = data.updates && data.updates.newer;
    $('updateNote').hidden = !(on && newer);
    if (newer) { $('updateTitle').textContent = 'Version ' + newer + ' is out'; }
  }
  $('updatesOn').addEventListener('change', function () {
    act('updates', {on: $('updatesOn').checked}).then(function (r) { toast(r.text, !r.ok); poll(); });
  });
  var siteLinks = document.querySelectorAll('[data-site]');
  for (var sl = 0; sl < siteLinks.length; sl++) {
    siteLinks[sl].addEventListener('click', function (event) {
      act('open_website', {page: event.currentTarget.getAttribute('data-site')}).then(function (r) { toast(r.text, !r.ok); });
    });
  }
  // A Home tile that leads to one part of Settings
  Array.prototype.forEach.call(document.querySelectorAll('[data-go-to]'), function (link) {
    link.addEventListener('click', function () {
      var id = link.getAttribute('data-go-to');
      setTimeout(function () { if ($(id)) { $(id).scrollIntoView({block: 'start'}); } }, 50);
    });
  });

  $('updateGet').addEventListener('click', function () {
    act('open_website').then(function (r) { toast(r.text, !r.ok); });
  });

  // Settings: the index on the side scrolls to a section and follows the reading.
  (function () {
    var nav = $('settingsNav');
    if (!nav) { return; }
    var links = nav.querySelectorAll('button[data-go]');
    function mark(id) {
      for (var i = 0; i < links.length; i++) {
        links[i].classList.toggle('on', links[i].getAttribute('data-go') === id);
      }
    }
    for (var i = 0; i < links.length; i++) {
      links[i].addEventListener('click', function (event) {
        var id = event.currentTarget.getAttribute('data-go');
        var section = $(id);
        if (section) { section.scrollIntoView({behavior: 'smooth', block: 'start'}); }
        mark(id);
      });
    }
    if (window.IntersectionObserver) {
      var seen = new IntersectionObserver(function (entries) {
        entries.forEach(function (entry) { if (entry.isIntersecting) { mark(entry.target.id); } });
      }, {root: document.querySelector('.main'), rootMargin: '0px 0px -70% 0px'});
      var sections = document.querySelectorAll('.settings-section');
      for (var j = 0; j < sections.length; j++) { seen.observe(sections[j]); }
    }
    mark('set-streaming');
  }());

  // Backups: the newest first, with when, how many decks and keys, and Restore.
  var backupsDrawn = '';
  function renderBackups() {
    var list = data.backups || [];
    var key = JSON.stringify(list);
    $('backupNone').hidden = list.length > 0;
    if (key === backupsDrawn) { return; }
    backupsDrawn = key;
    var ul = $('backupList');
    ul.textContent = '';
    list.forEach(function (backup) {
      var li = document.createElement('li');
      var when = document.createElement('span');
      when.className = 'backup-when';
      when.textContent = new Date(backup.at * 1000).toLocaleString([], {weekday: 'short', day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit'});
      if (backup.automatic) {
        var badge = document.createElement('span');
        badge.className = 'badge';
        badge.textContent = 'Automatic';
        when.appendChild(document.createTextNode(' '));
        when.appendChild(badge);
      }
      var what = document.createElement('span');
      what.className = 'muted small';
      what.textContent = backup.decks + (backup.decks === 1 ? ' deck, ' : ' decks, ') + backup.keys + (backup.keys === 1 ? ' key' : ' keys');
      var restore = document.createElement('button');
      restore.type = 'button';
      restore.className = 'btn quiet';
      restore.textContent = 'Restore';
      restore.addEventListener('click', function () {
        ask({title: 'Put back these decks?', text: 'The decks from ' + when.textContent + ' replace the ones you have now, which become the automatic backup.', ok: 'Restore', warning: true}).then(function (yes) {
          if (!yes) { return; }
          act('backup_restore', {id: backup.id}).then(function (r) { toast(r.text, !r.ok); backupsDrawn = ''; poll(); });
        });
      });
      var remove = iconButton('trash', 'Delete this backup', true);
      remove.addEventListener('click', function () {
        ask({title: 'Delete this backup?', text: 'The backup from ' + new Date(backup.at * 1000).toLocaleString() + ' goes for good.', ok: 'Delete', danger: true}).then(function (yes) {
          if (!yes) { return; }
          act('backup_delete', {id: backup.id}).then(function (r) { toast(r.text, !r.ok); backupsDrawn = ''; poll(); });
        });
      });
      var buttons = document.createElement('span');
      buttons.className = 'backup-buttons';
      buttons.appendChild(restore);
      buttons.appendChild(remove);
      li.appendChild(when);
      li.appendChild(what);
      li.appendChild(buttons);
      ul.appendChild(li);
    });
  }
  $('backupNow').addEventListener('click', function () {
    act('backup_now').then(function (r) { toast(r.text, !r.ok); backupsDrawn = ''; poll(); });
  });

  $('startOver').addEventListener('click', function () {
    ask({title: 'Start over?', text: 'Every deck goes back to how it was on a new install. A copy of your settings is kept.', ok: 'Start over', danger: true}).then(function (yes) {
      if (yes) { startOver(); }
    });
  });
  function startOver() {
    act('start_over', {phones: $('overPhones').checked, counts: $('overCounts').checked}).then(function (r) {
      toast(r.text, !r.ok);
      if (r.ok) {
        try {
          ['deck.tourDone', 'deck.dismissedSuggestions', 'deck.suggestRestUntil', 'deck.skippedScenes'].forEach(function (name) {
            localStorage.removeItem(name);
          });
        } catch (e) { /* fine */ }
        chooserDismissed = false;
        draft = null;
        location.hash = '#home';
        poll();
      }
    });
  }
  var chatFilled = false;
  function fillChat() {
    if (chatFilled || !data) { return; }
    chatFilled = true;
    $('chatTwitch').value = data.settings.chat ? data.settings.chat.twitch || '' : '';
    $('chatYoutube').value = data.settings.chat ? data.settings.chat.youtube || '' : '';
    $('chatKick').value = data.settings.chat ? data.settings.chat.kick || '' : '';
  }
  window.addEventListener('hashchange', function () { if (location.hash === '#settings') { chatFilled = false; fillChat(); } });
  $('chatSave').addEventListener('click', function () {
    act('chat', {twitch: $('chatTwitch').value, youtube: $('chatYoutube').value, kick: $('chatKick').value}).then(function (r) {
      toast(r.text, !r.ok);
      chatFilled = false;
      poll();
      setTimeout(fillChat, 400);
    });
  });
  // Typed but not saved: say so on the button, and when leaving Settings
  var unsaved = {};
  function watchUnsaved(ids, button) {
    ids.forEach(function (id) {
      $(id).addEventListener('input', function () {
        unsaved[button] = true;
        $(button).textContent = 'Save changes';
      });
      $(id).addEventListener('keydown', function (event) {
        if (event.key === 'Enter') { $(button).click(); }
      });
    });
    $(button).addEventListener('click', function () {
      unsaved[button] = false;
      $(button).textContent = 'Save';
    });
  }
  watchUnsaved(['chatTwitch', 'chatYoutube', 'chatKick'], 'chatSave');
  watchUnsaved(['meName'], 'meSave');
  var lastHash = location.hash;
  window.addEventListener('hashchange', function () {
    if (lastHash === '#settings' && location.hash !== '#settings' &&
        Object.keys(unsaved).some(function (k) { return unsaved[k]; })) {
      toast('Your Settings changes aren\u2019t saved yet: go back and press Save.', true);
    }
    lastHash = location.hash;
  });

  // You: a name and a colour, shown here and on every phone; a theme for this window.
  var ME_COLORS = {blue: '#0B63CE', green: '#30D158', purple: '#BF5AF2', orange: '#FF9F0A', pink: '#FF7AB8', teal: '#40C8E0'};
  var THEMES = [['dark', 'Dark'], ['light', 'Light'], ['midnight', 'Midnight'], ['sunset', 'Sunset'], ['forest', 'Forest'], ['coast', 'Neon Coast']];
  var THEME_STORE = 'deck.theme';
  var meColor = '';
  var meFilled = false;

  function initials(name) {
    var words = String(name || '').trim().split(/\s+/).filter(Boolean);
    return words.length ? (words[0].charAt(0) + (words[1] ? words[1].charAt(0) : '')).toUpperCase() : '?';
  }

  function paintAvatar(el, name, color, iconName) {
    el.textContent = '';
    if (iconName) {
      el.appendChild(icon(iconName));
    } else {
      el.textContent = initials(name);
    }
    el.style.background = ME_COLORS[color] || '#3A3A3C';
  }

  // The avatar: the person's initial, or one of a few icons
  var ME_ICONS = ['', 'mic', 'headphones', 'camera', 'music', 'scene', 'hand'];
  var meIcon = '';
  function drawMeIcons() {
    var holder = $('meIcons');
    holder.textContent = '';
    ME_ICONS.forEach(function (name) {
      var b = document.createElement('button');
      b.type = 'button';
      b.className = 'avatar-pick';
      b.setAttribute('role', 'radio');
      b.setAttribute('aria-checked', String(name === meIcon));
      b.setAttribute('aria-label', name ? name : 'Your initial');
      if (name) { b.appendChild(icon(name)); } else { b.textContent = initials($('meName').value) || 'A'; }
      b.addEventListener('click', function () {
        meIcon = name;
        drawMeIcons();
        paintAvatar($('meAvatar'), $('meName').value, meColor, meIcon);
      });
      holder.appendChild(b);
    });
  }

  function drawMeColors() {
    var holder = $('meColors');
    holder.textContent = '';
    Object.keys(ME_COLORS).forEach(function (name) {
      var b = document.createElement('button');
      b.type = 'button';
      b.className = 'swatch';
      b.style.background = ME_COLORS[name];
      b.setAttribute('role', 'radio');
      b.setAttribute('aria-label', name);
      b.setAttribute('aria-checked', String(name === meColor));
      b.addEventListener('click', function () {
        meColor = name;
        drawMeColors();
        paintAvatar($('meAvatar'), $('meName').value, meColor);
      });
      holder.appendChild(b);
    });
  }

  function theme() {
    try { return localStorage.getItem(THEME_STORE) || 'dark'; } catch (e) { return 'dark'; }
  }

  function applyTheme() {
    var now = theme();
    THEMES.forEach(function (t) { document.body.classList.toggle('theme-' + t[0], t[0] === now && now !== 'dark'); });
    var holder = $('themePicks');
    holder.textContent = '';
    THEMES.forEach(function (t) {
      var b = document.createElement('button');
      b.type = 'button';
      b.className = 'theme-pick theme-swatch-' + t[0];
      b.setAttribute('role', 'radio');
      b.setAttribute('aria-checked', String(t[0] === now));
      var dot = document.createElement('span');
      dot.className = 'theme-dot';
      var words = document.createElement('span');
      words.textContent = t[1];
      b.appendChild(dot);
      b.appendChild(words);
      b.addEventListener('click', function () {
        try { localStorage.setItem(THEME_STORE, t[0]); } catch (e) { /* this time only */ }
        applyTheme();
      });
      holder.appendChild(b);
    });
  }

  function greeting(name) {
    var hour = new Date().getHours();
    var part = hour < 5 ? 'Up late' : hour < 12 ? 'Good morning' : hour < 17 ? 'Good afternoon' : 'Good evening';
    return part + ', ' + name;
  }

  function drawMe() {
    var name = data.settings.me ? data.settings.me.name || '' : '';
    var color = data.settings.me ? data.settings.me.color || '' : '';
    var avatarIcon = data.settings.me ? data.settings.me.icon || '' : '';
    if (!meFilled) {
      meFilled = true;
      $('meName').value = name;
      meColor = color || 'blue';
      meIcon = avatarIcon;
      drawMeColors();
      drawMeIcons();
      paintAvatar($('meAvatar'), name, meColor, meIcon);
    }
    // The sidebar shows who you are; a click opens your profile to change it
    $('meChip').hidden = false;
    paintAvatar($('meChipAvatar'), name || '?', color, avatarIcon);
    $('meChipName').textContent = name || 'Add your name';
    $('greet').hidden = !name;
    $('greet').textContent = name ? greeting(name) : '';
  }

  $('meName').addEventListener('input', function () { paintAvatar($('meAvatar'), $('meName').value, meColor, meIcon); });
  $('meChip').addEventListener('click', function () {
    location.hash = '#settings';
    setTimeout(function () { $('set-you').scrollIntoView({block: 'start'}); $('meName').focus(); }, 60);
  });
  $('meSave').addEventListener('click', function () {
    act('me', {name: $('meName').value, color: meColor, icon: meIcon}).then(function (r) {
      toast(r.text, !r.ok);
      meFilled = false;
      poll();
    });
  });
  applyTheme();

  // Sounds: the person's own files, kept on this laptop, played from the phone.
  var soundsDrawn = '';

  function uploadSound(file) {
    var url = '/api/sound?t=' + encodeURIComponent(token) + '&file=' + encodeURIComponent(file.name) +
      '&name=' + encodeURIComponent(file.name.replace(/\.[^.]+$/, '').replace(/[_-]+/g, ' '));
    return fetch(url, {method: 'POST', body: file, headers: {'Content-Type': 'application/octet-stream'}})
      .then(function (r) { return r.json(); })
      .then(function (r) { toast(r.text, !r.ok); });
  }

  function addSounds(files) {
    var list = Array.prototype.slice.call(files || []);
    var next = Promise.resolve();
    list.forEach(function (file, n) {
      next = next.then(function () {
        if (list.length > 1) { toast('Adding ' + (n + 1) + ' of ' + list.length + ': ' + file.name); }
        return uploadSound(file);
      }).then(function () { soundsDrawn = ''; poll(); });
    });
  }

  // A volume: a slider that moves in steps of 5, and the number. Saved when it stops moving.
  function volumeControl(label, value, save) {
    var box = document.createElement('div');
    box.className = 'vol';
    var range = document.createElement('input');
    range.type = 'range';
    range.min = '0';
    range.max = '100';
    range.step = '5';
    range.value = String(value);
    range.setAttribute('aria-label', label);
    var shown = document.createElement('output');
    shown.textContent = value + '%';
    range.addEventListener('input', function () { shown.textContent = range.value + '%'; });
    range.addEventListener('change', function () { save(Number(range.value)); });
    box.appendChild(range);
    box.appendChild(shown);
    return box;
  }

  function saveMaster(value) {
    $('soundMaster').value = String(value);
    $('soundMasterValue').textContent = value + '%';
    act('sound_master', {volume: value}).then(function (r) { if (!r.ok) { toast(r.text, true); } poll(); });
  }
  $('soundMaster').addEventListener('input', function () { $('soundMasterValue').textContent = $('soundMaster').value + '%'; });
  $('soundMaster').addEventListener('change', function () { saveMaster(Number($('soundMaster').value)); });

  // The last box of the grid: where files go (click to pick them, or drop them on it).
  function dropTile() {
    var li = document.createElement('li');
    li.className = 'sound-add';
    li.id = 'soundDrop';
    var button = document.createElement('button');
    button.type = 'button';
    button.className = 'sound-add-btn';
    var art = icon('app');
    art.firstChild.setAttribute('d', 'M12 5v14 M5 12h14'); // a plus
    var big = document.createElement('b');
    big.className = 'when-idle';
    big.textContent = 'Add sounds';
    var hot = document.createElement('b');
    hot.className = 'when-files';
    hot.textContent = 'Drop to add';
    var small = document.createElement('span');
    small.textContent = 'Click, or drop files here. MP3, WAV, OGG, M4A, FLAC; 15 MB each';
    button.appendChild(art);
    button.appendChild(big);
    button.appendChild(hot);
    button.appendChild(small);
    button.addEventListener('click', function () { $('soundFile').click(); });
    li.appendChild(button);
    li.addEventListener('dragenter', function (event) { if (hasFiles(event)) { li.classList.add('hot'); } });
    li.addEventListener('dragleave', function (event) {
      if (!li.contains(event.relatedTarget)) { li.classList.remove('hot'); }
    });
    return li;
  }

  function renderSounds() {
    var onLaptop = !!data.settings.soundsOnLaptop;
    var where = $('soundWhere').querySelectorAll('button');
    for (var w = 0; w < where.length; w++) {
      where[w].setAttribute('aria-checked', String((where[w].getAttribute('data-value') === 'laptop') === onLaptop));
    }
    $('soundWhereNote').textContent = onLaptop ?
      'Plays on this laptop\u2019s speakers. Viewers hear it only if OBS captures your desktop audio.' :
      'Plays inside OBS: viewers hear it, and so do you. Without OBS, on this laptop.';
    if (document.activeElement !== $('soundMaster')) {
      $('soundMaster').value = String(data.soundMaster);
      $('soundMasterValue').textContent = data.soundMaster + '%';
    }
    var list = data.sounds || [];
    var key = JSON.stringify(list);
    $('soundEmpty').hidden = list.length > 0;
    // With no sounds, the big Add tile is the one way in: no Stop, no second Add
    $('soundStop').hidden = !list.length;
    $('soundAdd').hidden = !list.length;
    if (key === soundsDrawn) { return; }
    soundsDrawn = key;
    var grid = $('soundGrid');
    grid.textContent = '';
    list.forEach(function (sound, index) {
      var li = document.createElement('li');
      li.className = 'sound-tile';
      li.draggable = true;
      var play = document.createElement('button');
      play.type = 'button';
      play.className = 'sound-play';
      play.setAttribute('aria-label', 'Try ' + sound.name);
      play.appendChild(icon('sound'));
      play.addEventListener('click', function () {
        act('sound_play', {id: sound.id}).then(function (r) { toast(r.text, !r.ok); });
      });
      var name = document.createElement('b');
      name.textContent = sound.name;
      var volume = volumeControl('Volume of ' + sound.name, sound.volume, function (value) {
        act('sound_change', {id: sound.id, volume: value}).then(function () { soundsDrawn = ''; poll(); });
      });
      var tools = document.createElement('div');
      tools.className = 'sound-tools';
      var rename = iconButton('edit', 'Rename ' + sound.name);
      rename.addEventListener('click', function () {
        ask({title: 'Rename this sound', input: sound.name, ok: 'Save'}).then(function (typed) {
          if (!typed) { return; }
          act('sound_change', {id: sound.id, name: typed}).then(function (r) { toast(r.text, !r.ok); soundsDrawn = ''; poll(); });
        });
      });
      var remove = iconButton('trash', 'Delete ' + sound.name, true);
      remove.addEventListener('click', function () {
        ask({title: 'Delete \u201c' + sound.name + '\u201d?', text: 'Its copy on this laptop goes too.', ok: 'Delete', danger: true}).then(function (yes) {
          if (!yes) { return; }
          act('sound_delete', {id: sound.id}).then(function (r) { toast(r.text, !r.ok); soundsDrawn = ''; poll(); });
        });
      });
      tools.appendChild(rename);
      tools.appendChild(remove);
      li.appendChild(play);
      li.appendChild(name);
      li.appendChild(tools);
      li.appendChild(volume);
      li.addEventListener('dragstart', function (event) {
        event.dataTransfer.setData('text/plain', 'sound:' + index);
        event.dataTransfer.effectAllowed = 'move';
        li.classList.add('dragging');
      });
      li.addEventListener('dragend', function () {
        li.classList.remove('dragging');
        var marked = grid.querySelectorAll('.drop-target');
        for (var m = 0; m < marked.length; m++) { marked[m].classList.remove('drop-target'); }
      });
      li.addEventListener('dragover', function (event) {
        if (hasFiles(event)) { return; } // files: the page's frame takes them
        event.preventDefault();
        li.classList.add('drop-target');
      });
      li.addEventListener('dragleave', function (event) {
        if (!li.contains(event.relatedTarget)) { li.classList.remove('drop-target'); }
      });
      li.addEventListener('drop', function (event) {
        li.classList.remove('drop-target');
        if (hasFiles(event)) { return; }
        event.preventDefault();
        var raw = event.dataTransfer.getData('text/plain');
        if (raw.indexOf('sound:') === 0) {
          var from = Number(raw.slice(6));
          if (from !== index) {
            act('sound_move', {id: list[from].id, to: index}).then(function () { soundsDrawn = ''; poll(); });
          }
        }
      });
      grid.appendChild(li);
    });
    grid.appendChild(dropTile());
  }

  $('soundAdd').addEventListener('click', function () { $('soundFile').click(); });
  $('soundFile').addEventListener('change', function () {
    addSounds($('soundFile').files);
    $('soundFile').value = '';
  });
  $('soundStop').addEventListener('click', function () {
    act('sound_stop').then(function (r) { toast(r.text, !r.ok); });
  });
  var soundWhere = $('soundWhere').querySelectorAll('button');
  for (var sw = 0; sw < soundWhere.length; sw++) {
    soundWhere[sw].addEventListener('click', function (event) {
      act('sounds_where', {laptop: event.currentTarget.getAttribute('data-value') === 'laptop'}).then(function (r) { toast(r.text, !r.ok); poll(); });
    });
  }
  // Files from a folder: the whole page takes them, with a frame that says so.
  function hasFiles(event) {
    return !!(event.dataTransfer && Array.prototype.indexOf.call(event.dataTransfer.types || [], 'Files') >= 0);
  }
  var soundPage = $('page-sounds');
  var filesOver = 0; // dragenter and dragleave fire for every child: count them
  function showDrop(on) {
    if (!on) {
      filesOver = 0;
      var tile = $('soundDrop');
      if (tile) { tile.classList.remove('hot'); }
    }
    soundPage.classList.toggle('files-over', on);
  }
  soundPage.addEventListener('dragenter', function (event) {
    if (!hasFiles(event)) { return; }
    event.preventDefault();
    filesOver += 1;
    showDrop(true);
  });
  soundPage.addEventListener('dragover', function (event) {
    if (!hasFiles(event)) { return; }
    event.preventDefault();
    event.dataTransfer.dropEffect = 'copy';
    showDrop(true);
  });
  soundPage.addEventListener('dragleave', function (event) {
    if (!hasFiles(event)) { return; }
    filesOver = Math.max(0, filesOver - 1);
    if (!filesOver) { showDrop(false); }
  });
  soundPage.addEventListener('drop', function (event) {
    showDrop(false);
    if (event.dataTransfer && event.dataTransfer.files && event.dataTransfer.files.length) {
      event.preventDefault();
      addSounds(event.dataTransfer.files);
    }
  });
  // A file dropped anywhere else must never open in place of the app.
  window.addEventListener('dragover', function (event) { if (hasFiles(event)) { event.preventDefault(); } });
  window.addEventListener('drop', function (event) {
    if (hasFiles(event)) { event.preventDefault(); showDrop(false); }
  });

  $('useObs').addEventListener('change', function () {
    act('use_obs', {on: $('useObs').checked}).then(function (r) { toast(r.text, !r.ok); poll(); });
  });
  $('forgetCounts').addEventListener('click', function () {
    ask({title: 'Forget the key counts?', text: 'Suggestions start again from nothing.', ok: 'Forget', danger: true}).then(function (yes) {
      if (yes) { act('usage_forget').then(function (r) { toast(r.text, !r.ok); poll(); }); }
    });
  });

  // Scenes added to OBS after the deck was made: offered here, one click to add them all.
  // "Not these" is remembered in this window only (some scenes live inside others).
  var SKIP_STORE = 'deck.skippedScenes';

  function skippedScenes() {
    try { return JSON.parse(localStorage.getItem(SKIP_STORE) || '[]') || []; } catch (e) { return []; }
  }

  // Vertical scenes are remembered as "vertical:" + name, so the two lists never mix.
  function missingNow() {
    var skipped = skippedScenes();
    return {
      main: (data.missingScenes || []).filter(function (n) { return skipped.indexOf(n) < 0; }),
      vertical: (data.missingVertical || []).filter(function (n) { return skipped.indexOf('vertical:' + n) < 0; })
    };
  }

  function renderMissing() {
    var missing = missingNow();
    var names = missing.main.concat(missing.vertical.map(function (n) { return 'Vertical: ' + n; }));
    var box = $('missingScenes');
    box.hidden = !!draft || !!folderAt || !names.length;
    if (box.hidden) { return; }
    $('missingTitle').textContent = names.length === 1 ?
      '1 scene in OBS has no key yet' : names.length + ' scenes in OBS have no key yet';
    var shown = names.slice(0, 6).join(', ');
    $('missingNames').textContent = shown + (names.length > 6 ? ' and ' + (names.length - 6) + ' more' : '');
  }

  $('missingAdd').addEventListener('click', function () {
    var missing = missingNow();
    act('add_scenes', {names: missing.main, vertical: missing.vertical}).then(function (r) { toast(r.text, !r.ok); poll(); });
  });
  $('missingSkip').addEventListener('click', function () {
    var missing = missingNow();
    var skipped = skippedScenes().concat(missing.main, missing.vertical.map(function (n) { return 'vertical:' + n; }));
    try { localStorage.setItem(SKIP_STORE, JSON.stringify(skipped)); } catch (e) { /* this time only */ }
    renderMissing();
  });

  var PANIC_WORDS = {mute: 'Mute', unmute: 'Unmute', hide: 'Hide', show: 'Show', scene: 'Cut to'};

  function renderPanic() {
    var steps = draft ? draft.panic : data.settings.panic;
    var list = $('panicList');
    list.textContent = '';
    if (!steps.length) {
      var none = document.createElement('li');
      none.className = 'muted';
      none.textContent = 'No steps yet: Panic does nothing until you add some.';
      list.appendChild(none);
    }
    steps.forEach(function (step, index) {
      var li = document.createElement('li');
      var words = document.createElement('span');
      words.textContent = PANIC_WORDS[step.do] + ' ' + (step.name || step.source);
      li.appendChild(words);
      if (draft) {
        var remove = iconButton('trash', 'Remove this step', true);
        remove.addEventListener('click', function () { draft.panic.splice(index, 1); render(); });
        li.appendChild(remove);
      }
      list.appendChild(li);
    });
  }

  function fillSelect(select, names, current) {
    select.textContent = '';
    var all = names.slice();
    if (current && all.indexOf(current) < 0) { all.unshift(current); }
    all.forEach(function (name) {
      var option = document.createElement('option');
      option.value = name;
      option.textContent = name;
      select.appendChild(option);
    });
    if (current) { select.value = current; }
  }

  function startEditing() {
    var profile = activeProfile();
    draft = {profile: profile.name, pages: clone(profile.pages), bar: clone(profile.bar || []),
      showBar: typeof profile.showBar === 'boolean' ? profile.showBar : null,
      panic: clone(data.settings.panic),
      tabs: clone((data.deck && data.deck.tabs) || {order: [], hide: []})};
    selected = -1;
    act('obs_lists').then(function (r) {
      lists = {scenes: r.scenes || [], sources: r.sources || [], verticalScenes: r.verticalScenes || []};
      fillPanicTargets();
      render();
    });
    render();
  }

  function stopEditing() {
    draft = null;
    selected = -1;
    closeDrawer();
    render();
  }

  function save() {
    act('save_deck', {profile: draft.profile, pages: draft.pages, bar: draft.bar, showBar: draft.showBar, panic: draft.panic, tabs: draft.tabs}).then(function (r) {
      toast(r.text, !r.ok);
      if (r.ok) {
        draft = null;
        closeDrawer();
        poll();
      }
    });
  }

  // The key drawer: its choices and fields come from the action registry, so a new
  // kind of action needs no change here.

  var MEDIA_WORDS = {
    play_pause: 'Play/pause', next: 'Next track', previous: 'Previous track',
    volume_up: 'Volume up', volume_down: 'Volume down', volume_mute: 'Sound on/off'
  };

  function typeOf(id) {
    var types = (data && data.actionTypes) || [];
    for (var i = 0; i < types.length; i++) {
      if (types[i].id === id) { return types[i]; }
    }
    return null;
  }

  function buildDoSelect() {
    var select = $('kDo');
    if (select.getAttribute('data-built')) { return; }
    select.setAttribute('data-built', '1');
    var groups = {};
    (data.actionTypes || []).forEach(function (type) {
      if (!groups[type.packLabel]) {
        groups[type.packLabel] = document.createElement('optgroup');
        groups[type.packLabel].label = type.packLabel;
        select.appendChild(groups[type.packLabel]);
      }
      var option = document.createElement('option');
      option.value = type.id;
      option.textContent = type.label;
      groups[type.packLabel].appendChild(option);
    });
  }

  function currentKey() {
    return levelPages()[deckPage].keys[selected];
  }

  // Keys with several steps keep them in "steps"; one step is the same as one action.
  var stepAt = -1; // the step the drawer is changing; -1 for a one-action key

  function isMany(key) {
    return !!key.steps && key.steps.length > 1;
  }

  function doing(key) {
    return (key.steps || [key.action]).filter(function (step) { return step.do !== 'wait'; });
  }

  var side = 0; // a two-way key: 0 edits its first tap, 1 its second

  function editTarget(key) {
    if (key.second && side === 1) { return key.second.action; }
    return key.steps ? key.steps[stepAt] : key.action;
  }

  function openKey(index) {
    buildDoSelect();
    selected = index;
    side = 0;
    var key = currentKey();
    stepAt = key.steps ? 0 : -1;
    $('panicCard').hidden = true;
    $('drawer').hidden = false;
    document.body.classList.add('drawer-open');
    $('drawerTitle').textContent = 'Key ' + (index + 1);
    $('kLabel').value = key.label;
    keyBefore = clone(key); // Cancel and × put it back as it was
    $('kHidden').checked = !!key.hidden;
    fillPageMenus();
    drawDrawer();
    render();
    $('kLabel').focus();
  }

  var keyBefore = null;

  function fillPageMenus() {
    ['kCopyTo', 'kMoveTo'].forEach(function (id) {
      var menu = $(id);
      menu.textContent = '';
      var first = document.createElement('option');
      first.value = '';
      first.textContent = 'Choose a page…';
      menu.appendChild(first);
      levelPages().forEach(function (page, index) {
        if (id === 'kMoveTo' && index === deckPage) { return; }
        var o = document.createElement('option');
        o.value = String(index);
        o.textContent = page.name + (index === deckPage ? ' (this page)' : '');
        menu.appendChild(o);
      });
      menu.disabled = id === 'kMoveTo' && levelPages().length < 2;
    });
  }

  function cancelKey() {
    if (selected >= 0 && keyBefore) { levelPages()[deckPage].keys[selected] = keyBefore; }
    keyBefore = null;
    closeDrawer();
    render();
  }

  // Colour and icon: decoration the person picks. The icon follows what the key does
  // ("Automatic") until one is chosen.
  var KEY_COLORS = ['purple', 'indigo', 'teal', 'orange', 'pink', 'sand'];

  function autoIcon(key) {
    if (key.folder) { return 'folder'; }
    if (isMany(key)) { return ''; }
    var first = key.steps ? key.steps[0] : key.action;
    var type = first && typeOf(first.do);
    return type ? type.icon : '';
  }

  function iconIsAuto(key) {
    return !key.icon || key.icon === autoIcon(key);
  }

  function drawLooks(key) {
    var swatches = $('kColors');
    swatches.textContent = '';
    [''].concat(KEY_COLORS).forEach(function (name) {
      var swatch = document.createElement('button');
      swatch.type = 'button';
      swatch.className = 'swatch' + (name ? '' : ' none');
      swatch.setAttribute('role', 'radio');
      swatch.setAttribute('aria-label', name || 'No colour');
      swatch.setAttribute('aria-checked', (key.color || '') === name ? 'true' : 'false');
      if (name) { swatch.setAttribute('data-color', name); }
      swatch.addEventListener('click', function () {
        if (name) { key.color = name; } else { delete key.color; }
        drawLooks(key);
        render();
      });
      swatches.appendChild(swatch);
    });
    var button = $('kIconBtn');
    button.textContent = '';
    var shown = key.icon || autoIcon(key) || (isMany(key) ? 'steps' : 'app');
    button.appendChild(icon(ICONS[shown] ? shown : 'app'));
    button.appendChild(document.createTextNode(iconIsAuto(key) ? ' Automatic (follows what it does)' : ' Chosen: ' + shown));
  }

  function drawIconGrid(key) {
    var grid = $('kIconGrid');
    grid.textContent = '';
    var auto = document.createElement('button');
    auto.type = 'button';
    auto.className = 'auto';
    auto.textContent = 'Automatic: follows what the key does';
    auto.setAttribute('role', 'radio');
    auto.setAttribute('aria-checked', iconIsAuto(key) ? 'true' : 'false');
    auto.addEventListener('click', function () { pickIcon(key, autoIcon(key)); });
    grid.appendChild(auto);
    Object.keys(ICONS).sort().forEach(function (name) {
      var choice = document.createElement('button');
      choice.type = 'button';
      choice.title = name;
      choice.setAttribute('role', 'radio');
      choice.setAttribute('aria-label', name);
      choice.setAttribute('aria-checked', !iconIsAuto(key) && key.icon === name ? 'true' : 'false');
      choice.appendChild(icon(name));
      choice.addEventListener('click', function () { pickIcon(key, name); });
      grid.appendChild(choice);
    });
  }

  function pickIcon(key, name) {
    key.icon = name;
    $('kIconGrid').hidden = true;
    $('kIconBtn').setAttribute('aria-expanded', 'false');
    drawLooks(key);
    render();
  }

  $('kIconBtn').addEventListener('click', function () {
    var grid = $('kIconGrid');
    var open = grid.hidden;
    if (open) { drawIconGrid(currentKey()); }
    grid.hidden = !open;
    $('kIconBtn').setAttribute('aria-expanded', open ? 'true' : 'false');
  });

  function drawDrawer() {
    var key = currentKey();
    drawLooks(key);
    $('kIconGrid').hidden = true;
    $('kIconBtn').setAttribute('aria-expanded', 'false');
    var many = !!key.steps;
    var isFolder = !!key.folder;
    $('kOne').setAttribute('aria-checked', !many && !isFolder ? 'true' : 'false');
    $('kMany').setAttribute('aria-checked', many ? 'true' : 'false');
    $('kFolder').setAttribute('aria-checked', isFolder ? 'true' : 'false');
    $('kFolder').hidden = !!folderAt; // never a folder inside a folder
    $('kFolderBox').hidden = !isFolder;
    $('kAction').hidden = isFolder;
    $('kSteps').hidden = !many;
    if (isFolder) {
      var size = folderSize(key);
      $('kFolderCount').textContent = key.folder.length + (key.folder.length === 1 ? ' page · ' : ' pages · ') +
        size + (size === 1 ? ' key' : ' keys');
      return;
    }
    // A wait is only ever one of several steps.
    var options = $('kDo').querySelectorAll('option, optgroup');
    for (var i = 0; i < options.length; i++) {
      var type = typeOf(options[i].value);
      var stepOnly = options[i].tagName === 'OPTGROUP' ?
        options[i].label === STEPS_GROUP : !!(type && type.stepOnly);
      options[i].hidden = stepOnly && !many;
      options[i].disabled = stepOnly && !many;
    }
    if (many) { drawSteps(key); }
    // Two-way: for a key with one action (its second tap one action too)
    $('kTwoBox').hidden = many;
    $('kTwo').checked = !!key.second;
    $('kTwoSides').hidden = !key.second;
    if (!key.second) { side = 0; }
    $('kSide1').setAttribute('aria-checked', String(side === 0));
    $('kSide2').setAttribute('aria-checked', String(side === 1));
    $('kLabel2Field').hidden = side !== 1;
    if (key.second) { $('kLabel2').value = key.second.label; }
    var target = editTarget(key);
    $('kDo').value = target.do;
    renderFields(target);
  }

  var STEPS_GROUP = 'Steps';

  function stepWords(step) {
    if (step.do === 'wait') { return 'Wait ' + step.seconds + ' s'; }
    var type = typeOf(step.do);
    var name = type ? type.label : step.do;
    var detail = step.name || step.source || step.keys || step.text || step.url ||
      (step.path || step.file || '').split(/[\\/]/).pop();
    return detail ? name + ': ' + detail : name;
  }

  function drawSteps(key) {
    var list = $('kStepList');
    list.textContent = '';
    key.steps.forEach(function (step, index) {
      var li = document.createElement('li');
      li.className = index === stepAt ? 'on' : '';
      var pick = document.createElement('button');
      pick.type = 'button';
      pick.className = 'step-pick';
      if (index === stepAt) { pick.setAttribute('aria-current', 'step'); }
      var number = document.createElement('span');
      number.className = 'step-n';
      number.textContent = String(index + 1);
      var words = document.createElement('span');
      words.textContent = stepWords(step);
      pick.appendChild(number);
      pick.appendChild(words);
      pick.addEventListener('click', function () { stepAt = index; drawDrawer(); });
      li.appendChild(pick);
      [['\u2191', 'Move up', -1], ['\u2193', 'Move down', 1], ['\u2715', 'Remove step', 0]].forEach(function (spec) {
        var b = document.createElement('button');
        b.type = 'button';
        b.className = 'btn quiet step-tool';
        b.textContent = spec[0];
        b.setAttribute('aria-label', spec[1] + ' ' + (index + 1));
        b.addEventListener('click', function () { changeStep(index, spec[2]); });
        li.appendChild(b);
      });
      list.appendChild(li);
    });
    $('kStepTitle').textContent = 'Changing step ' + (stepAt + 1) + ' of ' + key.steps.length;
  }

  // Move a step up (-1) or down (1), or remove it (0).
  function changeStep(index, move) {
    var key = currentKey();
    var steps = key.steps;
    var follow = iconIsAuto(key);
    if (move === 0) {
      if (steps.length < 2) { toast('A key needs at least one step.', true); return; }
      steps.splice(index, 1);
      stepAt = Math.min(stepAt, steps.length - 1);
      if (follow) { key.icon = autoIcon(key); }
    } else {
      var to = index + move;
      if (to < 0 || to >= steps.length) { return; }
      steps.splice(to, 0, steps.splice(index, 1)[0]);
      stepAt = to;
    }
    drawDrawer();
    render();
  }

  function addStep(step) {
    var key = currentKey();
    var follow = iconIsAuto(key);
    key.steps.push(step);
    if (follow) { key.icon = autoIcon(key); } // several steps: their own icon
    stepAt = key.steps.length - 1;
    drawDrawer();
    render();
  }

  function newStep() {
    var scene = lists.scenes[0];
    if (scene && data.deck.usesObs !== false) { return {do: 'scene', name: scene}; }
    return {do: 'work.copy'};
  }

  // One action, several steps, or a folder of keys
  function useType(type, sure) {
    var key = currentKey();
    var now = key.folder ? 'folder' : (key.steps ? 'many' : 'one');
    if (type === now) { return; }
    if (now === 'folder') {
      var size = folderSize(key);
      if (size && !sure) {
        ask({title: 'Empty this folder?', text: 'The ' + size + (size === 1 ? ' key' : ' keys') + ' inside \u201c' + key.label + '\u201d go.', ok: 'Remove keys', danger: true}).then(function (yes) {
          if (yes) { useType(type, true); }
        });
        return;
      }
      var followBack = key.icon === 'folder' || !key.icon;
      delete key.folder;
      key.action = newStep();
      if (followBack) { key.icon = autoIcon(key); }
      now = 'one';
      if (type === 'one') { drawDrawer(); render(); return; }
    }
    if (type === 'folder') {
      var follow = iconIsAuto(key);
      key.folder = [{name: key.label || 'Folder', keys: []}];
      delete key.action;
      delete key.steps;
      if (follow) { key.icon = 'folder'; }
      stepAt = -1;
      drawDrawer();
      render();
      return;
    }
    useSteps(type === 'many');
  }

  function useSteps(many, sure) {
    var key = currentKey();
    if (many === !!key.steps) { return; }
    if (many) { delete key.second; side = 0; } // two-way keys are one action each way
    if (many) {
      key.steps = [key.action];
      delete key.action;
      stepAt = 0;
    } else {
      var keep = doing(key)[0] || newStep();
      if (key.steps.length > 1 && !sure) {
        ask({title: 'Keep only one step?', text: 'Only \u201c' + stepWords(keep) + '\u201d stays; the other steps go.', ok: 'Keep one', warning: true}).then(function (yes) {
          if (yes) { useSteps(false, true); }
        });
        return;
      }
      var wasAuto = iconIsAuto(key);
      key.action = keep;
      delete key.steps;
      stepAt = -1;
      if (wasAuto) { key.icon = autoIcon(key); }
    }
    drawDrawer();
    render();
  }

  // One input per field of the chosen action, with the values the key has now.
  function renderFields(action) {
    var type = typeOf($('kDo').value);
    var holder = $('kFields');
    holder.textContent = '';
    $('kHint').textContent = type ? type.hint : '';
    if (!type) { return; }
    type.fields.forEach(function (spec) {
      var label = document.createElement('label');
      label.className = 'field';
      label.textContent = spec.label;
      var input;
      var current = action && action.do === type.id ? action[spec.name] : '';
      if (spec.kind === 'scene' || spec.kind === 'source' || spec.kind === 'vscene') {
        input = document.createElement('select');
        var names = spec.kind === 'scene' ? lists.scenes :
          (spec.kind === 'vscene' ? (lists.verticalScenes || []) : lists.sources);
        if (!spec.required) { names = [''].concat(names); }
        fillSelect(input, names, current || '');
        if (!spec.required && input.firstElementChild) {
          input.firstElementChild.textContent = '(the scene on air)';
        }
      } else if (spec.kind === 'media') {
        input = document.createElement('select');
        (spec.choices || []).forEach(function (choice) {
          var option = document.createElement('option');
          option.value = choice;
          option.textContent = MEDIA_WORDS[choice] || choice;
          input.appendChild(option);
        });
        input.value = current || (spec.choices || [''])[0];
      } else if (spec.kind === 'cut') {
        input = document.createElement('input');
        input.type = 'checkbox';
        input.checked = current === 'cut';
        label.textContent = '';
        label.className = 'field check';
        label.appendChild(input);
        label.appendChild(document.createTextNode(' Cut straight to it (no transition)'));
      } else if (spec.kind === 'filter') {
        input = document.createElement('select');
        fillSelect(input, current ? [current] : [], current || '');
      } else if (spec.kind === 'seconds') {
        input = document.createElement('input');
        input.type = 'number';
        input.min = '0.1';
        input.max = '30';
        input.step = '0.1';
        input.value = current || '2';
      } else {
        input = document.createElement('input');
        input.value = current || (spec.kind === 'url' ? 'https://' : '');
      }
      input.id = 'kf-' + spec.name;
      input.setAttribute('data-field', spec.name);
      input.setAttribute('data-kind', spec.kind);
      input.addEventListener('change', function () {
        // A scene key is named after its scene, unless renamed by hand.
        if (spec.kind === 'scene' && spec.required && type.id === 'scene') {
          $('kLabel').value = input.value;
        } else if (spec.kind === 'source' && !$('kLabel').value) {
          $('kLabel').value = input.value;
        }
        readDrawer();
      });
      if (spec.kind !== 'cut') { label.appendChild(input); }
      holder.appendChild(label);
    });
    fillFilters();
  }

  // A Filter field lists the filters of the source picked above it, from OBS.
  function fillFilters() {
    var filter = $('kFields').querySelector('[data-kind="filter"]');
    var source = $('kFields').querySelector('[data-field="source"]');
    if (!filter || !source) { return; }
    var refill = function () {
      act('obs_filters', {source: source.value}).then(function (r) {
        var current = filter.value;
        fillSelect(filter, r.filters || [], (r.filters || []).indexOf(current) >= 0 ? current : (r.filters || [''])[0]);
        readDrawer();
      });
    };
    if (!source.getAttribute('data-filters')) {
      source.setAttribute('data-filters', '1');
      source.addEventListener('change', refill);
    }
    refill();
  }

  function readDrawer() {
    if (!draft || selected < 0) { return; }
    var key = currentKey();
    if (key.folder) { // a folder has a label, and its keys
      key.label = $('kLabel').value.trim() || key.label;
      render();
      return;
    }
    var type = typeOf($('kDo').value);
    var action = {do: $('kDo').value};
    var inputs = $('kFields').querySelectorAll('[data-field]');
    for (var i = 0; i < inputs.length; i++) {
      var input = inputs[i];
      var value = input.getAttribute('data-kind') === 'cut' ?
        (input.checked ? 'cut' : '') : String(input.value).trim();
      if (value) { action[input.getAttribute('data-field')] = value; }
    }
    key.label = $('kLabel').value.trim() || key.label;
    if (key.second && side === 1) {
      key.second.label = $('kLabel2').value.trim() || key.second.label;
      key.second.action = action;
      key.second.icon = (typeOf(action.do) || {}).icon || 'app';
      render();
      return;
    }
    var followIcon = iconIsAuto(key); // a chosen icon stays when what the key does changes
    if (key.steps) {
      key.steps[stepAt] = action;
      // Only the words change: the list stays, so a click on it isn't lost.
      var row = $('kStepList').children[stepAt];
      if (row) { row.querySelector('.step-pick span:last-child').textContent = stepWords(action); }
    } else {
      key.action = action;
    }
    if (followIcon) { key.icon = autoIcon(key); }
    drawLooks(key);
    render();
  }

  function addKey() {
    var keys = levelPages()[deckPage].keys;
    var scene = lists.scenes[0];
    if (scene && data.deck.usesObs !== false) {
      keys.push({label: scene, icon: 'scene', action: {do: 'scene', name: scene}});
    } else {
      keys.push({label: 'Copy', icon: 'copy', action: {do: 'work.copy'}});
    }
    openKey(keys.length - 1);
  }

  function moveKey(step) {
    var keys = levelPages()[deckPage].keys;
    var to = selected + step;
    if (to < 0 || to >= keys.length) { return; }
    var key = keys.splice(selected, 1)[0];
    keys.splice(to, 0, key);
    selected = to;
    render();
  }

  // Drag a key to a new place, or onto another page's tab, while editing.
  var dragFrom = -1;

  function clearDropMarks() {
    var marked = document.querySelectorAll('.drop-before, .drop-after, .drop-into');
    for (var i = 0; i < marked.length; i++) {
      marked[i].classList.remove('drop-before', 'drop-after', 'drop-into');
    }
  }

  function dropSide(el, event) {
    var box = el.getBoundingClientRect();
    return event.clientX < box.left + box.width / 2 ? 'before' : 'after';
  }

  function dragKey(el, index) {
    el.draggable = true;
    el.addEventListener('dragstart', function (event) {
      dragFrom = index;
      el.classList.add('dragging');
      event.dataTransfer.effectAllowed = 'move';
      try { event.dataTransfer.setData('text/plain', String(index)); } catch (e) { /* some browsers */ }
    });
    el.addEventListener('dragend', function () {
      dragFrom = -1;
      el.classList.remove('dragging');
      clearDropMarks();
    });
    el.addEventListener('dragover', function (event) {
      if (dragFrom < 0 || dragFrom === index) { return; }
      event.preventDefault();
      event.dataTransfer.dropEffect = 'move';
      var side = dropSide(el, event);
      el.classList.toggle('drop-before', side === 'before');
      el.classList.toggle('drop-after', side === 'after');
    });
    el.addEventListener('dragleave', function () { el.classList.remove('drop-before', 'drop-after'); });
    el.addEventListener('drop', function (event) {
      if (dragFrom < 0 || dragFrom === index) { return; }
      event.preventDefault();
      var to = index + (dropSide(el, event) === 'after' ? 1 : 0);
      if (dragFrom < to) { to -= 1; }
      var keys = levelPages()[deckPage].keys;
      var key = keys.splice(dragFrom, 1)[0];
      keys.splice(to, 0, key);
      dragFrom = -1;
      closeDrawer();
      render();
    });
  }

  function dropOnTab(tab, pageIndex) {
    tab.addEventListener('dragover', function (event) {
      if (dragFrom < 0) { return; }
      event.preventDefault();
      tab.classList.add('drop-into');
    });
    tab.addEventListener('dragleave', function () { tab.classList.remove('drop-into'); });
    tab.addEventListener('drop', function (event) {
      if (dragFrom < 0) { return; }
      event.preventDefault();
      var pages = levelPages();
      if (pages[pageIndex].keys.length >= MAX_KEYS) {
        toast(pages[pageIndex].name + ' is full', true);
        clearDropMarks();
        return;
      }
      var key = pages[deckPage].keys.splice(dragFrom, 1)[0];
      pages[pageIndex].keys.push(key);
      dragFrom = -1;
      closeDrawer();
      toast('Moved to ' + pages[pageIndex].name);
      render();
    });
  }

  // The phone's bottom bar: Mic, up to two pinned keys, Undo and Panic.
  var MAX_PINS = 2;

  function barKeys() {
    return draft ? draft.bar : (activeProfile().bar || []);
  }

  function barSlot(words, iconName, kind) {
    var slot = document.createElement('div');
    slot.className = 'bar-slot ' + kind;
    slot.appendChild(icon(iconName));
    var label = document.createElement('b');
    label.textContent = words;
    slot.appendChild(label);
    return slot;
  }

  // The tab row is the phone's swipe order: the deck's pages, then Sounds and Chat
  // where the deck puts them (Chat only on decks that use OBS). Editing, every tab moves
  // with ‹ ›, and Sounds and Chat can be hidden on this deck.
  var EXTRA = {sounds: {name: 'Sounds', icon: 'music'}, chat: {name: 'Chat', icon: 'chat'}};

  function tabEntries(pages) {
    var tabs = (draft ? draft.tabs : (data.deck && data.deck.tabs)) || {};
    var out = [];
    var next = 0;
    var have = {sounds: true, chat: !data.deck || data.deck.usesObs !== false};
    function add(name) {
      if (EXTRA[name] && have[name] && !out.some(function (e) { return e.kind === name; })) {
        out.push({kind: name, hidden: (tabs.hide || []).indexOf(name) >= 0});
      }
    }
    if (!folderAt) {
      (tabs.order || []).forEach(function (token) {
        if (token === 'page') {
          if (next < pages.length) { out.push({kind: 'page', index: next}); next += 1; }
        } else { add(token); }
      });
    }
    while (next < pages.length) { out.push({kind: 'page', index: next}); next += 1; }
    if (!folderAt) { add('sounds'); add('chat'); }
    return out;
  }

  function moveTab(entries, at, step) {
    var to = at + step;
    var moved = entries[at];
    entries[at] = entries[to];
    entries[to] = moved;
    var current = levelPages()[deckPage];
    var old = levelPages().slice();
    var order = [];
    var fresh = [];
    entries.forEach(function (entry) {
      if (entry.kind === 'page') {
        fresh.push(old[entry.index]);
        order.push('page');
      } else {
        order.push(entry.kind);
      }
    });
    var target = folderAt ? levelPages() : draft.pages;
    target.length = 0;
    fresh.forEach(function (page) { target.push(page); });
    deckPage = Math.max(0, fresh.indexOf(current));
    if (!folderAt) { draft.tabs.order = order; }
    render();
  }

  function drawTabs(pages) {
    var tabs = $('deckTabs');
    tabs.textContent = '';
    var entries = tabEntries(pages);
    tabs.hidden = entries.length < 2 && !draft;
    entries.forEach(function (entry, at) {
      if (!draft && entry.hidden) { return; } // a hidden page isn't on the phone
      var wrap = document.createElement('span');
      wrap.className = 'tab-wrap' + (entry.hidden ? ' tab-hidden' : '');
      var b = document.createElement('button');
      b.type = 'button';
      if (entry.kind === 'page') {
        b.textContent = pages[entry.index].name;
        b.className = entry.index === deckPage ? 'on' : '';
        b.addEventListener('click', function () { deckPage = entry.index; selected = -1; picked = []; closeDrawer(); render(); });
        if (draft && entry.index !== deckPage) { dropOnTab(b, entry.index); }
      } else {
        b.className = 'extra-tab';
        b.appendChild(icon(EXTRA[entry.kind].icon));
        b.appendChild(document.createTextNode(EXTRA[entry.kind].name));
        b.title = entry.kind === 'sounds' ?
          'Your sounds, on a page of their own. Change them on the Sounds page.' :
          'Live chat, on a page of its own. Set it up in Settings.';
        b.addEventListener('click', function () { location.hash = entry.kind === 'sounds' ? '#sounds' : '#settings'; });
      }
      wrap.appendChild(b);
      if (draft) {
        var tools = document.createElement('span');
        tools.className = 'tab-tools';
        var left = iconButton('left', 'Move left');
        left.disabled = at === 0;
        left.addEventListener('click', function () { moveTab(entries, at, -1); });
        var right = iconButton('right', 'Move right');
        right.disabled = at === entries.length - 1;
        right.addEventListener('click', function () { moveTab(entries, at, 1); });
        tools.appendChild(left);
        tools.appendChild(right);
        if (entry.kind !== 'page') {
          var eye = iconButton(entry.hidden ? 'eye' : 'eyeOff', (entry.hidden ? 'Show ' : 'Hide ') + EXTRA[entry.kind].name + ' on this deck');
          eye.addEventListener('click', function () {
            var hide = (draft.tabs.hide || []).filter(function (h) { return h !== entry.kind; });
            if (!entry.hidden) { hide.push(entry.kind); }
            draft.tabs.hide = hide;
            if (!draft.tabs.order || !draft.tabs.order.length) {
              draft.tabs.order = entries.map(function (e) { return e.kind === 'page' ? 'page' : e.kind; });
            }
            render();
          });
          tools.appendChild(eye);
        }
        wrap.appendChild(tools);
      }
      tabs.appendChild(wrap);
    });
  }

  function renderBar() {
    var holder = $('barPreview');
    holder.textContent = '';
    var pins = barKeys();
    holder.appendChild(barSlot('Mic', 'mic', 'fixed'));
    pins.forEach(function (key, index) {
      var first = key.steps ? key.steps[0] : key.action;
      var type = key.steps ? null : typeOf(first.do);
      var slot = barSlot(key.label, ICONS[key.icon] ? key.icon : (type ? type.icon : 'app'), 'pinned');
      if (draft && pins.length > 1) { dragPin(slot, index); } // swap the two pinned keys
      if (draft) {
        var out = document.createElement('button');
        out.type = 'button';
        out.className = 'btn quiet unpin';
        out.textContent = 'Unpin';
        out.setAttribute('aria-label', 'Unpin ' + key.label);
        out.addEventListener('click', function () { unpinKey(index); });
        slot.appendChild(out);
      }
      holder.appendChild(slot);
    });
    if (draft && pins.length < MAX_PINS) {
      var empty = barSlot(draft ? 'Add or drop a key' : 'Empty', 'pin', 'empty');
      if (draft) {
        empty.classList.add('clickable');
        empty.tabIndex = 0;
        empty.setAttribute('role', 'button');
        empty.title = 'Pick a key from this page for the bottom bar';
        empty.addEventListener('click', function () {
          var keys = levelPages()[deckPage].keys;
          var choices = [];
          keys.forEach(function (key, i) { if (!key.folder) { choices.push([String(i), key.label]); } });
          if (!choices.length) { toast('This page has no key to pin.', true); return; }
          ask({title: 'Pin a key to the bottom bar', text: 'From the page you\u2019re on. It stays on every page of the phone.', choices: choices, ok: 'Pin'}).then(function (value) {
            if (value !== null && value !== undefined) { pinKey(Number(value)); }
          });
        });
      }
      holder.appendChild(empty);
    }
    holder.appendChild(barSlot('Undo', 'undo', 'fixed'));
    var panicSlot = barSlot('Panic', 'shield', 'fixed panic');
    if (draft) {
      panicSlot.classList.add('clickable');
      panicSlot.tabIndex = 0;
      panicSlot.setAttribute('role', 'button');
      panicSlot.title = 'Choose what Panic does';
      panicSlot.addEventListener('click', openPanic);
    }
    holder.appendChild(panicSlot);
    $('barNote').textContent = draft ?
      'Drag a key here, or use Pin to the bottom bar. Up to ' + MAX_PINS + '.' :
      (pins.length ? 'Always in reach on every page of this deck.' :
        'Mic, Undo and Panic are always there. Pin up to two keys beside them while editing.');
    $('kPin').hidden = !draft || selected < 0 || !!(currentKey() && currentKey().folder);
    var showBar = draft ? draft.showBar : activeProfile().showBar;
    $('barShow').value = showBar === true ? 'show' : showBar === false ? 'hide' : 'auto';
    $('barShow').disabled = !draft;
    $('barCard').classList.toggle('bar-off', showBar === false);
  }

  $('barShow').addEventListener('change', function () {
    if (!draft) { return; }
    var v = $('barShow').value;
    draft.showBar = v === 'show' ? true : v === 'hide' ? false : null;
    render();
  });

  var pinFrom = -1;
  function dragPin(slot, index) {
    slot.draggable = true;
    slot.addEventListener('dragstart', function (event) {
      pinFrom = index;
      event.dataTransfer.effectAllowed = 'move';
      try { event.dataTransfer.setData('text/plain', 'pin' + index); } catch (e) { /* fine */ }
    });
    slot.addEventListener('dragend', function () { pinFrom = -1; });
    slot.addEventListener('dragover', function (event) {
      if (pinFrom < 0 || pinFrom === index) { return; }
      event.preventDefault();
      event.stopPropagation();
    });
    slot.addEventListener('drop', function (event) {
      if (pinFrom < 0 || pinFrom === index) { return; }
      event.preventDefault();
      event.stopPropagation();
      var moved = draft.bar.splice(pinFrom, 1)[0];
      draft.bar.splice(index, 0, moved);
      pinFrom = -1;
      render();
    });
  }

  function pinKey(index) {
    var keys = levelPages()[deckPage].keys;
    var key = keys[index];
    if (!key || key.folder) { toast('A folder can\u2019t go on the bottom bar', true); return; }
    if (draft.bar.length >= MAX_PINS) {
      toast('The bottom bar holds ' + MAX_PINS + ' keys. Unpin one first.', true);
      return;
    }
    keys.splice(index, 1);
    draft.bar.push(key);
    closeDrawer();
    toast(key.label + ' is on the bottom bar');
    render();
  }

  function unpinKey(index) {
    var pages = deckPages();
    var at = folderAt ? folderAt.page : deckPage;
    var target = pages[at] || pages[0];
    if (target.keys.length >= MAX_KEYS) { toast(target.name + ' is full', true); return; }
    var key = draft.bar.splice(index, 1)[0];
    target.keys.push(key);
    toast(key.label + ' is back on ' + target.name);
    render();
  }

  var barPreview = $('barPreview');
  barPreview.addEventListener('dragover', function (event) {
    if (!draft || dragFrom < 0) { return; }
    event.preventDefault();
    barPreview.classList.add('drop-into');
  });
  barPreview.addEventListener('dragleave', function () { barPreview.classList.remove('drop-into'); });
  barPreview.addEventListener('drop', function (event) {
    if (!draft || dragFrom < 0) { return; }
    event.preventDefault();
    barPreview.classList.remove('drop-into');
    var from = dragFrom;
    dragFrom = -1;
    pinKey(from);
  });

  // Bulk edit: pick keys on this page, then give them one colour, move them to another
  // page, or delete them, all at once. Saved with the rest by Save deck.
  function pickKey(index) {
    var at = picked.indexOf(index);
    if (at >= 0) { picked.splice(at, 1); } else { picked.push(index); }
    render();
  }

  function setPicking(on) {
    picking = on && !!draft;
    picked = [];
    if (picking) { closeDrawer(); }
    render();
  }

  function renderBulk() {
    var bar = $('bulkBar');
    bar.hidden = !(draft && picking);
    $('pickToggle').textContent = '';
    $('pickToggle').appendChild(icon('check'));
    $('pickToggle').appendChild(document.createTextNode(picking ? 'Stop selecting' : 'Select keys'));
    if (bar.hidden) { return; }
    var n = picked.length;
    $('bulkCount').textContent = n + (n === 1 ? ' key selected' : ' keys selected');
    ['bulkColor', 'bulkMove', 'bulkDelete', 'bulkCopy', 'bulkHide'].forEach(function (id) { $(id).disabled = !n; });
    var copyMenu = $('bulkCopy');
    copyMenu.textContent = '';
    var none = document.createElement('option');
    none.value = '';
    none.textContent = 'Choose a page…';
    copyMenu.appendChild(none);
    levelPages().forEach(function (page, index) {
      var o = document.createElement('option');
      o.value = String(index);
      o.textContent = page.name + (index === deckPage ? ' (this page)' : '');
      copyMenu.appendChild(o);
    });
    var color = $('bulkColor');
    color.textContent = '';
    [['', 'Choose…'], ['none', 'No colour']].concat(KEY_COLORS.map(function (c) {
      return [c, c.charAt(0).toUpperCase() + c.slice(1)];
    })).forEach(function (pair) {
      var o = document.createElement('option');
      o.value = pair[0];
      o.textContent = pair[1];
      color.appendChild(o);
    });
    var move = $('bulkMove');
    move.textContent = '';
    var first = document.createElement('option');
    first.value = '';
    first.textContent = 'Choose a page…';
    move.appendChild(first);
    levelPages().forEach(function (page, index) {
      if (index === deckPage) { return; }
      var o = document.createElement('option');
      o.value = String(index);
      o.textContent = page.name;
      move.appendChild(o);
    });
    move.disabled = !n || levelPages().length < 2;
  }

  function pickedKeys() {
    var keys = levelPages()[deckPage].keys;
    return picked.slice().sort(function (a, b) { return a - b; }).map(function (i) { return keys[i]; });
  }

  $('pickToggle').addEventListener('click', function () { setPicking(!picking); });
  // Scenes in OBS (and the vertical canvas, when it's there) with no key on this deck yet:
  // a key each, on this page or a new one when it's full. OBS asked afresh, so scenes made
  // while the app was open, or while OBS was closed when the deck was made, come too.
  $('addObsScenes').addEventListener('click', function () {
    act('obs_lists').then(function (r) {
      lists = {scenes: r.scenes || [], sources: r.sources || [], verticalScenes: r.verticalScenes || []};
      if (!lists.scenes.length && !lists.verticalScenes.length) {
        toast('OBS isn\u2019t open, or has no scenes. Open OBS and try again.', true);
        return;
      }
      var have = {};
      draft.pages.forEach(function (page) {
        page.keys.forEach(function (key) {
          (key.steps || (key.action ? [key.action] : [])).forEach(function (step) { have[step.do + ':' + step.name] = true; });
        });
      });
      var fresh = [];
      lists.scenes.forEach(function (name) {
        if (!have['scene:' + name]) { fresh.push({label: name.slice(0, 40), action: {do: 'scene', name: name}, icon: 'scene'}); }
      });
      lists.verticalScenes.forEach(function (name) {
        if (!have['vertical.scene:' + name]) { fresh.push({label: name.slice(0, 40), action: {do: 'vertical.scene', name: name}, icon: 'vertical'}); }
      });
      if (!fresh.length) { toast('Every scene in OBS already has a key.', null, 'info'); return; }
      var page = levelPages()[deckPage];
      if (page.keys.length + fresh.length > 48) {
        draft.pages.push({name: 'Scenes', keys: fresh});
        deckPage = draft.pages.length - 1;
      } else {
        page.keys = page.keys.concat(fresh);
      }
      fillPanicTargets();
      toast(fresh.length + (fresh.length === 1 ? ' scene added' : ' scenes added') + '. Save deck to keep them.', false);
      render();
    });
  });
  $('bulkDone').addEventListener('click', function () { setPicking(false); });
  $('bulkAll').addEventListener('click', function () {
    var keys = levelPages()[deckPage].keys;
    picked = picked.length === keys.length ? [] : keys.map(function (_, i) { return i; });
    render();
  });
  $('bulkColor').addEventListener('change', function () {
    var value = $('bulkColor').value;
    if (!value) { return; }
    pickedKeys().forEach(function (key) {
      if (value === 'none') { delete key.color; } else { key.color = value; }
    });
    toast('Colour changed on ' + picked.length + (picked.length === 1 ? ' key' : ' keys') + '. Save deck to keep it.', false);
    render();
  });
  $('bulkMove').addEventListener('change', function () {
    var to = Number($('bulkMove').value);
    if ($('bulkMove').value === '') { return; }
    var pages = levelPages();
    var moving = pickedKeys();
    if (pages[to].keys.length + moving.length > 48) { toast('That page has room for ' + (48 - pages[to].keys.length) + ' more keys.', true); render(); return; }
    pages[deckPage].keys = pages[deckPage].keys.filter(function (key) { return moving.indexOf(key) < 0; });
    pages[to].keys = pages[to].keys.concat(moving);
    toast(moving.length + (moving.length === 1 ? ' key' : ' keys') + ' moved to ' + pages[to].name + '. Save deck to keep it.', false);
    picked = [];
    render();
  });
  $('bulkCopy').addEventListener('change', function () {
    if ($('bulkCopy').value === '') { return; }
    var page = levelPages()[Number($('bulkCopy').value)];
    var copies = pickedKeys().map(clone);
    if (page.keys.length + copies.length > 48) { toast(page.name + ' has room for ' + (48 - page.keys.length) + ' more keys.', true); render(); return; }
    page.keys = page.keys.concat(copies);
    toast(copies.length + (copies.length === 1 ? ' key' : ' keys') + ' copied to ' + page.name + '. Save deck to keep it.', false);
    render();
  });
  $('bulkHide').addEventListener('click', function () {
    var keys = pickedKeys();
    var hide = keys.some(function (key) { return !key.hidden; });
    keys.forEach(function (key) { if (hide) { key.hidden = true; } else { delete key.hidden; } });
    toast((hide ? 'Hidden on the phone: ' : 'Shown again: ') + keys.length + (keys.length === 1 ? ' key' : ' keys') + '. Save deck to keep it.', false);
    render();
  });
  $('bulkDelete').addEventListener('click', function () {
    var n = picked.length;
    ask({title: 'Delete ' + n + (n === 1 ? ' key?' : ' keys?'), text: 'Cancel at the top undoes everything since Edit deck.', ok: 'Delete', danger: true}).then(function (yes) {
      if (!yes) { return; }
      var gone = pickedKeys();
      var page = levelPages()[deckPage];
      page.keys = page.keys.filter(function (key) { return gone.indexOf(key) < 0; });
      picked = [];
      toast(n + (n === 1 ? ' key deleted' : ' keys deleted') + '. Save deck to keep it.', false);
      render();
    });
  });

  function closeDrawer() {
    $('drawer').hidden = true;
    document.body.classList.remove('drawer-open');
    selected = -1;
    stepAt = -1;
  }

  function fillPanicTargets() {
    var kind = $('panicKind').value;
    var scenes = lists.scenes.length ? lists.scenes : deckSceneNames(); // OBS closed: the deck's
    fillSelect($('panicTarget'), kind === 'scene' ? scenes : lists.sources, '');
  }

  function deckSceneNames() {
    var found = [];
    (draft ? draft.pages : []).forEach(function (page) {
      page.keys.forEach(function (key) {
        (key.steps || (key.action ? [key.action] : [])).forEach(function (step) {
          if (step.do === 'scene' && step.name && found.indexOf(step.name) < 0) { found.push(step.name); }
        });
      });
    });
    return found;
  }

  function openPanic() {
    closeDrawer();
    fillPanicTargets();
    $('panicCard').hidden = false;
    document.body.classList.add('drawer-open');
  }
  function closePanic() {
    $('panicCard').hidden = true;
    if ($('drawer').hidden) { document.body.classList.remove('drawer-open'); }
  }
  $('panicClose').addEventListener('click', closePanic);
  $('panicDone').addEventListener('click', function () {
    closePanic();
    toast('Panic set. Save deck to keep it.', false);
  });

  $('editToggle').addEventListener('click', function () {
    if (draft) { readDrawer(); save(); } else { startEditing(); }
  });
  $('editCancel').addEventListener('click', stopEditing);
  $('kLabel').addEventListener('change', readDrawer);
  $('kDo').addEventListener('change', function () { renderFields(null); readDrawer(); });
  $('kOne').addEventListener('click', function () { readDrawer(); useType('one'); });
  $('kTwo').addEventListener('change', function () {
    readDrawer();
    var key = currentKey();
    if ($('kTwo').checked) {
      key.second = {label: 'Back', action: clone(key.action), icon: key.icon};
      side = 1;
    } else {
      delete key.second;
      side = 0;
    }
    drawDrawer();
    render();
  });
  $('kSide1').addEventListener('click', function () { readDrawer(); side = 0; drawDrawer(); });
  $('kSide2').addEventListener('click', function () { readDrawer(); side = 1; drawDrawer(); });
  $('kLabel2').addEventListener('input', function () { readDrawer(); });
  $('kMany').addEventListener('click', function () { readDrawer(); useType('many'); });
  $('kFolder').addEventListener('click', function () { readDrawer(); useType('folder'); });
  $('kOpenFolder').addEventListener('click', function () { readDrawer(); openFolder(selected); });
  $('crumbBack').addEventListener('click', leaveFolder);
  $('kAddStep').addEventListener('click', function () { readDrawer(); addStep(newStep()); });
  $('kAddWait').addEventListener('click', function () { readDrawer(); addStep({do: 'wait', seconds: '2'}); });
  $('kDone').addEventListener('click', function () {
    readDrawer();
    keyBefore = null;
    closeDrawer();
    render();
    toast('Key saved. Press Save deck to send it to your phone.', false, 'success');
  });
  $('kLeft').addEventListener('click', function () { moveKey(-1); });
  $('kRight').addEventListener('click', function () { moveKey(1); });
  $('kPin').addEventListener('click', function () { readDrawer(); pinKey(selected); });
  // Try a key from the laptop, before saving: what it would do on a phone tap.
  $('kTry').addEventListener('click', function () {
    readDrawer();
    var key = clone(currentKey());
    if (key.folder) { toast('A folder opens on the phone: nothing to try here', true); return; }
    if (key.second && side === 1) { key = key.second; }
    delete key.second;
    $('kTry').disabled = true;
    act('try_key', {key: key}).then(function (r) {
      $('kTry').disabled = false;
      toast(r.text, !r.ok);
      poll();
    }).catch(function () { $('kTry').disabled = false; });
  });
  $('kDelete').addEventListener('click', function () {
    var key = currentKey();
    ask({title: 'Delete \u201c' + key.label + '\u201d?', text: 'Cancel at the top undoes everything since Edit deck.', ok: 'Delete key', danger: true}).then(function (yes) {
      if (!yes) { return; }
      levelPages()[deckPage].keys.splice(selected, 1);
      closeDrawer();
      render();
      toast('Key deleted. Save deck to keep it.', false);
    });
  });
  $('kCancel').addEventListener('click', cancelKey);
  $('kClose').addEventListener('click', cancelKey);
  $('kHidden').addEventListener('change', function () {
    var key = currentKey();
    if ($('kHidden').checked) { key.hidden = true; } else { delete key.hidden; }
    render();
  });
  $('kDuplicate').addEventListener('click', function () {
    readDrawer();
    var keys = levelPages()[deckPage].keys;
    if (keys.length >= 48) { toast('This page is full.', true); return; }
    var copy = clone(currentKey());
    copy.label = (copy.label + ' copy').slice(0, 40);
    keys.splice(selected + 1, 0, copy);
    toast('Duplicated. Save deck to keep it.', false);
    openKey(selected + 1);
  });
  function sendKey(to, move) {
    readDrawer();
    var pages = levelPages();
    if (pages[to].keys.length >= 48) { toast(pages[to].name + ' is full.', true); return; }
    var key = currentKey();
    var copy = clone(key);
    pages[to].keys.push(copy);
    if (move) {
      pages[deckPage].keys.splice(selected, 1);
      closeDrawer();
    }
    toast((move ? 'Moved to ' : 'Copied to ') + pages[to].name + '. Save deck to keep it.', false);
    render();
    if (!move) { fillPageMenus(); }
  }
  $('kCopyTo').addEventListener('change', function () {
    if ($('kCopyTo').value !== '') { sendKey(Number($('kCopyTo').value), false); }
  });
  $('kMoveTo').addEventListener('change', function () {
    if ($('kMoveTo').value !== '') { sendKey(Number($('kMoveTo').value), true); }
  });
  $('pageAdd').addEventListener('click', function () {
    var pages = levelPages();
    if (folderAt && pages.length >= 10) { toast('A folder holds up to 10 pages.', true); return; }
    pages.push({name: 'Page ' + (pages.length + 1), keys: []});
    deckPage = pages.length - 1;
    closeDrawer();
    render();
  });
  $('pageRename').addEventListener('click', function () {
    var page = levelPages()[deckPage];
    ask({title: 'Rename this page', input: page.name, ok: 'Save'}).then(function (name) {
      if (name) { page.name = name.slice(0, 40); render(); }
    });
  });
  $('pageDelete').addEventListener('click', function () {
    var pages = levelPages();
    if (pages.length < 2) { toast(folderAt ? 'A folder needs at least one page.' : 'A deck needs at least one page.', true); return; }
    ask({title: 'Delete the page \u201c' + pages[deckPage].name + '\u201d?', text: 'Its keys go with it. Cancel at the top undoes everything since Edit deck.', ok: 'Delete page', danger: true}).then(function (yes) {
      if (!yes) { return; }
      pages.splice(deckPage, 1);
      deckPage = 0;
      closeDrawer();
      render();
    });
  });
  $('panicKind').addEventListener('change', fillPanicTargets);
  $('panicAddBtn').addEventListener('click', function () {
    var kind = $('panicKind').value;
    var target = $('panicTarget').value;
    if (!target) { toast('Open OBS first, so its scenes and sources are listed.', true); return; }
    var step = {do: kind};
    if (kind === 'scene') { step.name = target; step.transition = 'cut'; } else { step.source = target; }
    draft.panic.push(step);
    render();
  });

  // Decks: one for each use (Streaming, Meetings, Work…). The phone shows the one in use.

  var decksDrawn = '';

  function renderDecks() {
    var settings = data.settings;
    var names = settings.profiles.map(function (p) { return p.name; });
    var drawn = JSON.stringify([names, settings.activeProfile, !!draft, activeRules()]);
    if (drawn === decksDrawn) { return; } // redrawn only on a change, so focus stays put
    decksDrawn = drawn;
    var holder = $('deckChips');
    holder.textContent = '';
    names.forEach(function (name) {
      var current = name === settings.activeProfile;
      var chip = document.createElement('button');
      chip.type = 'button';
      chip.className = 'deck-chip' + (current ? ' on' : '');
      if (current) {
        chip.setAttribute('aria-current', 'true');
        chip.appendChild(icon('check'));
      }
      var words = document.createElement('span');
      words.textContent = name;
      chip.appendChild(words);
      chip.disabled = !!draft; // finish editing this deck first
      chip.addEventListener('click', function () {
        if (current) { return; }
        act('use_profile', {name: name}).then(function (r) {
          toast(r.text, !r.ok);
          deckPage = 0;
          folderAt = null;
          poll();
        });
      });
      holder.appendChild(chip);
    });
    drawAutoLine();
    $('deckRename').disabled = !!draft;
    $('deckRemove').hidden = names.length < 2; // the last deck can't go: no button, not a grey one
    $('deckRemove').disabled = !!draft;
    $('deckAdd').disabled = !!draft;
    $('deckImport').disabled = !!draft;
    $('decksNote').hidden = !draft;
  }

  // Decks that switch by themselves: programs in front, and the live deck

  function appName(program) {
    var names = data.appNames || {};
    if (names[program]) { return names[program]; }
    var base = program.replace(/\.exe$/, '');
    return base.charAt(0).toUpperCase() + base.slice(1);
  }

  function activeRules() {
    var profile = activeProfile();
    var rules = profile.switchWhen || {};
    return {apps: rules.apps || [], live: !!rules.live, hours: rules.hours || null};
  }

  function drawAutoLine() {
    var rules = activeRules();
    var line = $('autoWords');
    line.textContent = '';
    var parts = [];
    if (rules.apps.length) {
      parts.push('when ' + rules.apps.map(appName).join(' or ') + ' is in front');
    }
    if (rules.hours) {
      parts.push(rules.hours.from + '\u2013' + rules.hours.to + ' on ' + dayWords(rules.hours.days));
    }
    if (rules.live) { parts.push("while you're live"); }
    var lead = document.createElement('span');
    lead.textContent = parts.length ? 'Comes up by itself: ' : 'Comes up when you pick it. ';
    line.appendChild(lead);
    if (parts.length) {
      var what = document.createElement('b');
      what.textContent = parts.join(', and ');
      line.appendChild(what);
    }
    $('autoChange').textContent = parts.length ? 'Change' : 'Switch by itself…';
  }

  var DAYS = ['mon', 'tue', 'wed', 'thu', 'fri', 'sat', 'sun'];

  function dayWords(days) {
    var key = days.join(',');
    if (key === 'mon,tue,wed,thu,fri') { return 'weekdays'; }
    if (key === DAYS.join(',')) { return 'every day'; }
    if (key === 'sat,sun') { return 'weekends'; }
    return days.map(function (d) { return d.charAt(0).toUpperCase() + d.slice(1); }).join(', ');
  }

  function drawHours(hours) {
    $('autoHoursOn').checked = !!hours;
    $('autoHoursBox').hidden = !hours;
    var days = hours ? hours.days : ['mon', 'tue', 'wed', 'thu', 'fri'];
    var buttons = $('autoDays').querySelectorAll('button');
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].setAttribute('aria-pressed', String(days.indexOf(buttons[i].getAttribute('data-day')) >= 0));
    }
    $('autoFrom').value = hours ? hours.from : '09:00';
    $('autoTo').value = hours ? hours.to : '17:00';
  }

  function chosenHours() {
    if (!$('autoHoursOn').checked) { return null; }
    var days = [];
    var buttons = $('autoDays').querySelectorAll('button');
    for (var i = 0; i < buttons.length; i++) {
      if (buttons[i].getAttribute('aria-pressed') === 'true') { days.push(buttons[i].getAttribute('data-day')); }
    }
    return {days: days, from: $('autoFrom').value, to: $('autoTo').value};
  }

  $('autoHoursOn').addEventListener('change', function () { $('autoHoursBox').hidden = !$('autoHoursOn').checked; });
  var dayButtons = $('autoDays').querySelectorAll('button');
  for (var db = 0; db < dayButtons.length; db++) {
    dayButtons[db].addEventListener('click', function (event) {
      var b = event.currentTarget;
      b.setAttribute('aria-pressed', String(b.getAttribute('aria-pressed') !== 'true'));
    });
  }

  var autoChoice = {};
  var autoDeck = ''; // the deck the dialog is for, even if the phone's deck changes meanwhile

  function openAuto() {
    var profile = activeProfile();
    var rules = activeRules();
    autoDeck = profile.name;
    $('autoTitle').textContent = 'Show “' + profile.name + '” by itself';
    autoChoice = {};
    rules.apps.forEach(function (program) { autoChoice[program] = true; });
    // Suggestions: the programs its starting deck is for, then whatever is open now.
    var suggested = [];
    (data.templates || []).forEach(function (t) {
      if (t.name.toLowerCase() === profile.name.toLowerCase()) { suggested = suggested.concat(t.apps || []); }
    });
    drawAutoApps(rules.apps.concat(suggested));
    $('autoLive').checked = rules.live;
    drawHours(rules.hours);
    $('autoProgram').value = '';
    $('autoDialog').hidden = false;
    document.body.classList.add('chooser-open');
    act('running_apps').then(function (r) {
      var open = (r.apps || []).map(function (a) { return a.program; });
      drawAutoApps(rules.apps.concat(suggested, open));
    });
  }

  function drawAutoApps(programs) {
    var list = $('autoApps');
    list.textContent = '';
    var seen = {};
    programs.forEach(function (program) {
      program = String(program).toLowerCase();
      if (!program || seen[program]) { return; }
      seen[program] = true;
      var li = document.createElement('li');
      var label = document.createElement('label');
      var box = document.createElement('input');
      box.type = 'checkbox';
      box.checked = !!autoChoice[program];
      box.addEventListener('change', function () { autoChoice[program] = box.checked; });
      var words = document.createElement('span');
      var name = document.createElement('b');
      name.textContent = appName(program);
      var file = document.createElement('small');
      file.textContent = program;
      words.appendChild(name);
      words.appendChild(file);
      label.appendChild(box);
      label.appendChild(words);
      li.appendChild(label);
      list.appendChild(li);
    });
    if (!list.children.length) {
      var none = document.createElement('li');
      none.className = 'muted small';
      none.textContent = 'Open the program on this laptop, or type its name below.';
      list.appendChild(none);
    }
  }

  function closeAuto() {
    $('autoDialog').hidden = true;
    document.body.classList.remove('chooser-open');
  }

  $('autoChange').addEventListener('click', openAuto);
  $('autoCancel').addEventListener('click', closeAuto);
  $('autoAddBtn').addEventListener('click', function () {
    var program = $('autoProgram').value.trim().toLowerCase();
    if (!program) { return; }
    if (!/\.exe$/.test(program)) { program += '.exe'; }
    autoChoice[program] = true;
    var shown = [];
    var boxes = $('autoApps').querySelectorAll('small');
    for (var i = 0; i < boxes.length; i++) { shown.push(boxes[i].textContent); }
    drawAutoApps(shown.concat([program]));
    $('autoProgram').value = '';
  });
  $('autoSave').addEventListener('click', function () {
    var apps = Object.keys(autoChoice).filter(function (p) { return autoChoice[p]; });
    act('switch_rules', {name: autoDeck, apps: apps, live: $('autoLive').checked, hours: chosenHours()}).then(function (r) {
      toast(r.text, !r.ok);
      if (r.ok) { closeAuto(); decksDrawn = ''; poll(); }
    });
  });

  $('deckRename').addEventListener('click', function () {
    var old = data.settings.activeProfile;
    ask({title: 'Rename this deck', input: old, ok: 'Save'}).then(function (name) {
      if (!name || name === old) { return; }
      act('rename_profile', {name: old, new: name}).then(function (r) {
        toast(r.text, !r.ok);
        poll();
      });
    });
  });
  $('deckRemove').addEventListener('click', function () {
    var name = data.settings.activeProfile;
    ask({title: 'Remove the deck \u201c' + name + '\u201d?', text: 'All its keys go with it. The automatic backup keeps a copy.', ok: 'Remove deck', danger: true}).then(function (yes) {
      if (!yes) { return; }
      act('remove_profile', {name: name}).then(function (r) {
        toast(r.text, !r.ok);
        deckPage = 0;
        poll();
      });
    });
  });
  $('deckAdd').addEventListener('click', function () { openChooser('add'); });

  // "What will you use it for?": asked once, and again from "+ Add a deck". The choices
  // come from the app's catalogue of starting decks (project_control/templates/).

  var chooserDismissed = false;
  var chooserMode = '';
  var chosen = {};

  function openChooser(mode) {
    var adding = mode === 'add';
    var connected = data.state.obs === 'connected';
    var profiles = data.settings.profiles;
    // A first deck that was never used is replaced by what's picked, so it doesn't count.
    var unused = profiles.length === 1 && profiles[0].pages.every(function (p) { return !p.keys.length; });
    var have = {};
    if (!unused) {
      profiles.forEach(function (p) { have[p.name.toLowerCase()] = true; });
    }
    chooserMode = mode;
    chosen = {};
    $('chooserTitle').textContent = adding ? 'Add a deck' : 'What will you use it for?';
    $('chooserSub').textContent = adding ?
      'Each one becomes a deck you can switch to from your phone. Every key can be changed.' :
      'Pick one or more. Each one becomes a deck on your phone, and you can switch between them any time. Not streaming? Pick Work, Meetings or Everyday: no OBS needed.';
    $('chooserSkip').textContent = adding ? 'Cancel' : 'Skip for now';
    var holder = $('choices');
    holder.textContent = '';
    (data.templates || []).forEach(function (t) {
      var added = !t.repeatable && !!have[t.name.toLowerCase()];
      var card = document.createElement('button');
      card.type = 'button';
      card.className = 'choice';
      card.setAttribute('aria-pressed', 'false');
      var box = document.createElement('span');
      box.className = 'choice-icon';
      box.appendChild(icon(ICONS[t.icon] ? t.icon : 'app'));
      var tick = document.createElement('span');
      tick.className = 'tick';
      tick.appendChild(icon('check'));
      var name = document.createElement('b');
      name.textContent = t.name;
      var about = document.createElement('p');
      about.textContent = t.description;
      var meta = document.createElement('span');
      meta.className = 'meta';
      if (added) {
        meta.textContent = 'Set up already: one of your decks';
      } else if (t.fromObs && connected) {
        meta.textContent = 'Built from your OBS scenes';
      } else if (!t.keys) {
        meta.textContent = 'Empty, ready for your own keys';
      } else {
        meta.textContent = t.pages + (t.pages === 1 ? ' page · ' : ' pages · ') + t.keys + ' keys';
      }
      card.appendChild(box);
      card.appendChild(tick);
      card.appendChild(name);
      card.appendChild(about);
      card.appendChild(meta);
      if (added) {
        card.disabled = true;
        card.classList.add('added'); // shown ticked, not greyed: it's already yours
      } else {
        card.addEventListener('click', function () {
          chosen[t.id] = !chosen[t.id];
          card.setAttribute('aria-pressed', chosen[t.id] ? 'true' : 'false');
          updateChooser();
        });
      }
      holder.appendChild(card);
    });
    updateChooser();
    $('chooser').hidden = false;
    document.body.classList.add('chooser-open');
    var first = holder.querySelector('.choice:not([disabled])');
    if (first) { first.focus(); }
  }

  function chosenIds() {
    return Object.keys(chosen).filter(function (id) { return chosen[id]; });
  }

  function updateChooser() {
    var count = chosenIds().length;
    var go = $('chooserGo');
    go.disabled = count === 0;
    var verb = chooserMode === 'add' ? 'Add ' : 'Set up ';
    go.textContent = count ? verb + count + (count === 1 ? ' deck' : ' decks') : verb.trim();
  }

  function closeChooser() {
    chooserDismissed = true;
    $('chooser').hidden = true;
    document.body.classList.remove('chooser-open');
  }

  $('chooserGo').addEventListener('click', function () {
    var ids = chosenIds();
    if (!ids.length) { return; }
    $('chooserGo').disabled = true;
    act('add_templates', {ids: ids}).then(function (r) {
      toast(r.text, !r.ok);
      closeChooser();
      deckPage = 0;
      location.hash = '#deck';
      poll();
    });
  });
  $('chooserSkip').addEventListener('click', function () {
    if (chooserMode === 'welcome') { act('skip_welcome').then(poll); }
    closeChooser();
  });
  $('chooserImport').addEventListener('click', function () { $('importFile').click(); });
  document.addEventListener('keydown', function (event) {
    if (event.key !== 'Escape') { return; }
    if (!$('tour').hidden) { endTour(); return; }
    if (!$('autoDialog').hidden) { closeAuto(); } else if (!$('importer').hidden) { closeImporter(); } else if (!$('chooser').hidden) { $('chooserSkip').click(); }
  });

  // Share: save decks to a file, or add decks from one. The app checks a file first and
  // shows what it would add; nothing is added until "Add decks".

  function saveDecks(name) {
    act('export', {deck: name || ''}).then(function (r) {
      if (!r.ok) { toast(r.text, true); return; }
      var blob = new Blob([JSON.stringify(r.file, null, 2) + '\n'], {type: 'application/json'});
      var link = document.createElement('a');
      link.href = URL.createObjectURL(blob);
      link.download = r.name;
      document.body.appendChild(link);
      link.click();
      link.remove();
      setTimeout(function () { URL.revokeObjectURL(link.href); }, 10000);
      toast('Saved as "' + r.name + '" in your Downloads folder.', false);
    });
  }

  $('deckExport').addEventListener('click', function () { saveDecks(data.settings.activeProfile); });
  $('deckExportAll').addEventListener('click', function () { saveDecks(''); });
  $('deckImport').addEventListener('click', function () { $('importFile').click(); });

  var importText = '';

  $('importFile').addEventListener('change', function () {
    var file = $('importFile').files[0];
    $('importFile').value = ''; // the same file can be picked again
    if (!file) { return; }
    if (file.size > 512000) { toast('That file is too big to be a decks file.', true); return; }
    var reader = new FileReader();
    reader.onload = function () {
      importText = String(reader.result);
      act('import_check', {text: importText}).then(function (r) { showImport(file.name, r); });
    };
    reader.readAsText(file);
  });

  function noteList(box, title, items) {
    box.textContent = '';
    box.hidden = !items.length;
    if (!items.length) { return; }
    var head = document.createElement('b');
    head.textContent = title;
    box.appendChild(head);
    var shown = items.slice(0, 8);
    var words = document.createElement('span');
    words.textContent = shown.join(', ') + (items.length > shown.length ? ' and ' + (items.length - shown.length) + ' more' : '') + '.';
    box.appendChild(words);
  }

  function showImport(fileName, r) {
    $('importFrom').textContent = 'From ' + fileName;
    var list = $('importList');
    list.textContent = '';
    (r.decks || []).forEach(function (deck) {
      var li = document.createElement('li');
      li.appendChild(icon('grid'));
      var name = document.createElement('b');
      name.textContent = deck.name;
      var size = document.createElement('span');
      size.textContent = deck.pages + (deck.pages === 1 ? ' page · ' : ' pages · ') + deck.keys + (deck.keys === 1 ? ' key' : ' keys');
      li.appendChild(name);
      li.appendChild(size);
      list.appendChild(li);
    });
    var renamed = (r.renamed || []).map(function (x) { return '"' + x.from + '" becomes "' + x.to + '"'; });
    noteList($('importProblems'), 'This file can\u2019t be used', r.problems || []);
    noteList($('importRuns'), 'These keys open apps, files or websites, type text or press shortcuts chosen by the file. Check them before you use them:', r.runsThings || []);
    noteList($('importMissing'), 'These keys use files this laptop doesn\u2019t have, so they won\u2019t work until you change them:',
      r.missingFiles || []);
    noteList($('importRenamed'), 'You already have decks with these names, so:', renamed);
    var count = (r.decks || []).length;
    $('importGo').hidden = !r.ok;
    $('importGo').disabled = !r.ok;
    $('importGo').textContent = count === 1 ? 'Add 1 deck' : 'Add ' + count + ' decks';
    if (r.replacesBlank) {
      var note = document.createElement('p');
      note.className = 'muted small';
      note.textContent = 'Your empty deck makes way for these.';
      list.appendChild(note);
    }
    closeChooser();
    $('importer').hidden = false;
    document.body.classList.add('chooser-open');
    (r.ok ? $('importGo') : $('importCancel')).focus();
  }

  function closeImporter() {
    $('importer').hidden = true;
    document.body.classList.remove('chooser-open');
    importText = '';
  }

  $('importCancel').addEventListener('click', closeImporter);
  $('importGo').addEventListener('click', function () {
    $('importGo').disabled = true;
    act('import', {text: importText}).then(function (r) {
      toast(r.text, !r.ok);
      if (r.ok) {
        closeImporter();
        location.hash = '#deck';
      } else {
        $('importGo').disabled = false;
      }
      poll();
    });
  });

  // The first-run tour: once per laptop, after "What will you use it for?". Each step
  // opens the real page and points at the real control.
  var TOUR_STORE = 'deck.tourDone';
  var ALL_TOUR = [
    {page: 'phones', target: '#showQr', title: 'Connect your phone',
      text: 'Press Show QR code and scan it with your phone\u2019s camera. Same Wi-Fi as this laptop; nothing to install.'},
    {page: 'deck', target: '#decks', title: 'Your decks',
      text: 'One deck for each job. Edit deck changes the keys; Add a deck adds Meetings, Work and more. Your phone shows the one in use.'},
    {page: 'home', target: '#statusCard', title: 'Your safety net', obs: true,
      text: 'Panic hides everything in one tap, and Undo brings it back. Before you go live, the app checks your mic, your scene and your replay buffer.'},
    {page: 'settings', target: '#mgOn', title: 'Mic Guard', obs: true,
      text: 'Talk while your mic is muted, and your phone turns red and buzzes. It reads only a sound level: nothing is recorded.'},
    {page: 'obs', target: '#dockUrl', title: 'Inside OBS too', obs: true,
      text: 'Add Panic, Undo and Mic Guard as a panel in OBS: paste this address in Docks \u203a Custom Browser Docks.'}
  ];
  var TOUR = ALL_TOUR;
  var tourAt = -1;

  function tourDone() {
    try { return localStorage.getItem(TOUR_STORE) === '1'; } catch (e) { return true; }
  }

  function startTour() {
    // Without OBS, the steps about streaming are left out.
    var useObs = !data || data.settings.useObs !== false;
    TOUR = ALL_TOUR.filter(function (step) { return useObs || !step.obs; });
    tourAt = 0;
    $('tour').hidden = false;
    showTourStep();
  }

  function endTour() {
    tourAt = -1;
    $('tour').hidden = true;
    try { localStorage.setItem(TOUR_STORE, '1'); } catch (e) { /* asked again next time */ }
    location.hash = '#home';
  }

  function showTourStep() {
    var step = TOUR[tourAt];
    if (location.hash !== '#' + step.page) { location.hash = '#' + step.page; }
    showPage();
    $('tourStep').textContent = 'Step ' + (tourAt + 1) + ' of ' + TOUR.length;
    $('tourTitle').textContent = step.title;
    $('tourText').textContent = step.text;
    $('tourBack').hidden = tourAt === 0;
    $('tourNext').textContent = tourAt === TOUR.length - 1 ? 'Done' : 'Next';
    requestAnimationFrame(placeTour);
    $('tourNext').focus();
  }

  // The spotlight goes round the control; the card sits below it, or above if no room.
  function placeTour() {
    if (tourAt < 0) { return; }
    var target = document.querySelector(TOUR[tourAt].target);
    var spot = $('tourSpot');
    var card = $('tourCard');
    if (!target || !target.getClientRects().length) {
      spot.style.width = spot.style.height = '0px';
      card.style.left = '50%';
      card.style.top = '30%';
      card.style.transform = 'translateX(-50%)';
      return;
    }
    target.scrollIntoView({block: 'center'});
    var box = target.getBoundingClientRect();
    var pad = 8;
    spot.style.left = (box.left - pad) + 'px';
    spot.style.top = (box.top - pad) + 'px';
    spot.style.width = (box.width + pad * 2) + 'px';
    spot.style.height = (box.height + pad * 2) + 'px';
    card.style.transform = 'none';
    var below = box.bottom + pad + 16;
    var height = card.offsetHeight;
    var top = below + height < window.innerHeight ? below : Math.max(16, box.top - pad - 16 - height);
    var left = Math.min(Math.max(16, box.left), window.innerWidth - card.offsetWidth - 16);
    card.style.top = top + 'px';
    card.style.left = left + 'px';
  }

  $('tourNext').addEventListener('click', function () {
    if (tourAt >= TOUR.length - 1) { endTour(); return; }
    tourAt += 1;
    showTourStep();
  });
  $('tourBack').addEventListener('click', function () {
    if (tourAt > 0) { tourAt -= 1; showTourStep(); }
  });
  $('tourSkip').addEventListener('click', endTour);
  $('tourAgain').addEventListener('click', startTour);
  window.addEventListener('resize', placeTour);

  // Messages

  var toastTimer = null;
  // What happened, by type (docs/design/system.md › Feedback): toast(text, true) is an
  // error; toast(text, false), the answer to something done, a success; toast(text) news.
  var TOAST_ICONS = {success: 'M5 12.5l4.5 4.5L19 7.5', error: 'M7 7l10 10 M17 7L7 17',
    warning: 'M12 6v8 M12 18v.5', info: 'M12 11v6 M12 7v.5'};
  function toast(text, bad, kind) {
    if (!text) { return; }
    kind = kind || (bad === true ? 'error' : bad === false ? 'success' : 'info');
    var el = $('toast');
    el.textContent = '';
    var badge = document.createElement('span');
    badge.className = 'toast-icon';
    var glyph = icon('app');
    glyph.firstChild.setAttribute('d', TOAST_ICONS[kind] || TOAST_ICONS.info);
    badge.appendChild(glyph);
    var words = document.createElement('span');
    words.textContent = text;
    el.appendChild(badge);
    el.appendChild(words);
    el.className = 'toast show ' + kind;
    el.setAttribute('role', kind === 'error' ? 'alert' : 'status');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(function () { el.className = 'toast ' + kind; }, kind === 'error' ? 5000 : 2600);
  }
  $('toast').addEventListener('click', function () { $('toast').className = 'toast'; });

  // A question that needs an answer, in the app's own look (never the browser's box).
  // ask({title, text, ok, danger, input}) -> then(answer): true, the typed words, or
  // null for Cancel. Enter answers yes; Esc and a click outside cancel.
  var DIALOG_ICONS = {danger: 'M4 7h16 M10 11v6 M14 11v6 M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12 M9 7V4h6v3',
    warning: 'M12 3l10 18H2z M12 10v4 M12 17.5v.5', input: 'M4 20h4L19 9l-4-4L4 16z',
    info: 'M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M12 11v6 M12 7.5v.5'};
  function ask(options) {
    return new Promise(function (resolve) {
      var before = document.activeElement;
      var scrim = document.createElement('div');
      scrim.className = 'dialog-scrim';
      var box = document.createElement('div');
      var kind = options.danger ? 'danger' : (options.warning ? 'warning' : ('input' in options ? 'input' : 'info'));
      box.className = 'dialog ' + kind;
      box.setAttribute('role', 'alertdialog');
      box.setAttribute('aria-modal', 'true');
      var head = document.createElement('div');
      head.className = 'dialog-head';
      var badge = document.createElement('span');
      badge.className = 'dialog-icon';
      var glyph = icon('app');
      glyph.firstChild.setAttribute('d', DIALOG_ICONS[kind]);
      badge.appendChild(glyph);
      var words = document.createElement('div');
      var title = document.createElement('h2');
      title.className = 'dialog-title';
      title.id = 'dialogTitle';
      title.textContent = options.title;
      box.setAttribute('aria-labelledby', 'dialogTitle');
      words.appendChild(title);
      if (options.text) {
        var text = document.createElement('p');
        text.className = 'dialog-text';
        text.textContent = options.text;
        words.appendChild(text);
      }
      head.appendChild(badge);
      head.appendChild(words);
      box.appendChild(head);
      var field = null;
      if (options.choices) {
        field = document.createElement('select');
        field.className = 'dialog-input';
        field.setAttribute('aria-label', options.title);
        options.choices.forEach(function (pair) {
          var o = document.createElement('option');
          o.value = pair[0];
          o.textContent = pair[1];
          field.appendChild(o);
        });
        box.appendChild(field);
      } else if ('input' in options) {
        field = document.createElement('input');
        field.className = 'dialog-input';
        field.maxLength = 40;
        field.value = options.input || '';
        field.setAttribute('aria-label', options.title);
        box.appendChild(field);
      }
      var buttons = document.createElement('div');
      buttons.className = 'dialog-buttons';
      var cancel = document.createElement('button');
      cancel.type = 'button';
      cancel.className = 'btn quiet';
      cancel.textContent = options.cancel || 'Cancel';
      var ok = document.createElement('button');
      ok.type = 'button';
      ok.className = 'btn ' + (options.danger ? 'danger' : 'primary');
      ok.setAttribute('data-ok', '');
      ok.textContent = options.ok || 'OK';
      buttons.appendChild(cancel);
      buttons.appendChild(ok);
      box.appendChild(buttons);
      scrim.appendChild(box);
      document.body.appendChild(scrim);
      function done(answer) {
        document.removeEventListener('keydown', keys, true);
        scrim.remove();
        if (before && before.focus) { before.focus(); }
        resolve(answer);
      }
      function yes() {
        if (field && field.tagName === 'SELECT') {
          done(field.value);
        } else if (field) {
          var typed = field.value.trim();
          done(typed ? typed : null);
        } else {
          done(true);
        }
      }
      function keys(event) {
        if (event.key === 'Escape') { event.stopPropagation(); event.preventDefault(); done(null); }
        if (event.key === 'Enter') { event.preventDefault(); yes(); }
      }
      document.addEventListener('keydown', keys, true);
      cancel.addEventListener('click', function () { done(null); });
      ok.addEventListener('click', yes);
      scrim.addEventListener('click', function (event) { if (event.target === scrim) { done(null); } });
      (field || ok).focus();
      if (field && field.select && field.tagName === 'INPUT') { field.select(); }
    });
  }

  // Buttons

  $('panic').addEventListener('click', function () {
    act('panic').then(function (r) { toast(r.text, !r.ok); poll(); });
  });
  $('undo').addEventListener('click', function () {
    act('undo').then(function (r) { toast(r.text, !r.ok); poll(); });
  });

  $('showQr').addEventListener('click', function () {
    act('pair', {name: $('phoneName').value}).then(function (r) {
      // Our own server's QR picture, never user text: and only ever an SVG
      if (!r.qr || !/^\s*<svg[\s>]/.test(r.qr)) { toast(r.text || 'The QR code didn\u2019t come. Try again.', true); return; }
      $('qr').innerHTML = r.qr;
      $('qrBox').hidden = false;
      $('codeBox').hidden = true;
      poll();
    });
  });
  $('hideQr').addEventListener('click', function () {
    $('qr').textContent = '';
    $('qrBox').hidden = true;
  });
  $('useCode').addEventListener('click', function () {
    act('code').then(function (r) {
      if (!r.code) { toast(r.text || 'No code came. Try again.', true); return; }
      $('code').textContent = r.code.slice(0, 3) + ' ' + r.code.slice(3);
      $('codeAddress').textContent = r.address;
      $('codeBox').hidden = false;
      $('qrBox').hidden = true;
    });
  });

  $('mgOn').addEventListener('change', function () {
    act('mic_guard_on', {on: $('mgOn').checked}).then(poll);
  });

  function micStep(what, button, next) {
    if (busy) { return; }
    busy = true;
    $('mgQuiet').disabled = true;
    $('mgTalk').disabled = true;
    $('mgNote').className = 'note';
    $('mgNote').textContent = what === 'mic_quiet' ? 'Stay quiet…' : 'Talk the way you do on stream…';
    var bar = $('mgProgress');
    var fill = bar.firstElementChild;
    bar.hidden = false;
    var started = Date.now();
    var timer = setInterval(function () {
      fill.style.width = Math.min(100, (Date.now() - started) / 50) + '%';
    }, 100);
    act(what).then(function (r) {
      clearInterval(timer);
      bar.hidden = true;
      fill.style.width = '0';
      busy = false;
      $('mgNote').className = 'note ' + (r.ok ? 'good' : 'bad');
      $('mgNote').textContent = r.text;
      $('mgQuiet').disabled = false;
      $('mgTalk').disabled = !(r.ok && next);
      poll();
    });
  }
  $('mgQuiet').addEventListener('click', function () { micStep('mic_quiet', $('mgQuiet'), true); });
  $('mgTalk').addEventListener('click', function () { micStep('mic_talk', $('mgTalk'), false); });

  $('copyDock').addEventListener('click', function () {
    var text = $('dockUrl').textContent;
    var done = function () { toast('Copied. Paste it in OBS.', false); };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(text).then(done, function () { selectDock(); });
    } else {
      selectDock();
    }
  });
  function selectDock() {
    var range = document.createRange();
    range.selectNodeContents($('dockUrl'));
    var selection = window.getSelection();
    selection.removeAllRanges();
    selection.addRange(range);
    toast('Selected. Press Ctrl+C to copy.', false);
  }

  // Check connection

  var lastReport = '';
  // The same line icons as everywhere else, not text symbols
  var MARK = {ok: 'M5 12.5l4.5 4.5L19 7.5', bad: 'M7 7l10 10 M17 7L7 17', warn: 'M12 6v8 M12 18v.5', skip: 'M7 12h10'};
  function runCheck() {
    var list = $('checks');
    list.textContent = '';
    var waiting = document.createElement('li');
    waiting.textContent = 'Checking…';
    list.appendChild(waiting);
    act('check').then(function (r) {
      list.textContent = '';
      if (!r.checks) { toast(r.text || 'The check didn\u2019t run. Try again.', true); return; }
      lastReport = r.report;
      r.checks.forEach(function (c) {
        var li = document.createElement('li');
        li.className = c.state;
        var mark = document.createElement('span');
        mark.className = 'mark';
        var glyph = icon('app');
        glyph.firstChild.setAttribute('d', MARK[c.state] || MARK.skip);
        mark.appendChild(glyph);
        var text = document.createElement('div');
        var title = document.createElement('b');
        title.textContent = c.title;
        var detail = document.createElement('span');
        detail.textContent = c.detail;
        text.appendChild(title);
        text.appendChild(detail);
        if (c.fix) {
          var fix = document.createElement('p');
          fix.className = 'fix';
          fix.textContent = 'Fix: ' + c.fix;
          text.appendChild(fix);
        }
        li.appendChild(mark);
        li.appendChild(text);
        list.appendChild(li);
      });
    });
  }
  $('runCheck').addEventListener('click', runCheck);
  $('obsPasswordForm').addEventListener('submit', function (event) {
    event.preventDefault();
    var box = $('obsPassword');
    act('obs_password', {password: box.value}).then(function (r) {
      toast(r.text, !r.ok);
      if (r.ok) {
        box.value = '';
        setTimeout(runCheck, 4000); // the app tries it within a few seconds
      }
    });
  });
  $('copyReport').addEventListener('click', function () {
    var done = function () { toast('Copied. Paste it in your message.', false); };
    if (lastReport && navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(lastReport).then(done, function () { toast('Couldn\u2019t copy. Try again.', true); });
    } else {
      toast('Press Check again first.', true);
    }
  });
  window.addEventListener('hashchange', function () {
    if (location.hash === '#check') { runCheck(); }
  });
  if (location.hash === '#check') { runCheck(); }

  // Quitting, and what the window's close button does. In the app's own window
  // (appwindow.py) the close button asks first; the answer can be remembered.
  var CLOSE_STORE = 'deck.onClose';
  var stopped = false;

  function ownWindow() { return window.pywebview && window.pywebview.api; }

  function closeChoice() {
    var choice = 'ask';
    try { choice = localStorage.getItem(CLOSE_STORE) || 'ask'; } catch (e) { /* ask */ }
    return ['ask', 'keep', 'quit'].indexOf(choice) < 0 ? 'ask' : choice;
  }

  function setCloseChoice(choice) {
    try { localStorage.setItem(CLOSE_STORE, choice); } catch (e) { /* this time only */ }
    if (ownWindow()) { window.pywebview.api.set_close(choice); }
    drawCloseChoice();
  }

  function drawCloseChoice() {
    var choice = closeChoice();
    var buttons = $('closeChoice').querySelectorAll('button');
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].setAttribute('aria-checked', String(buttons[i].getAttribute('data-value') === choice));
    }
    $('closeHint').textContent = !ownWindow() ?
      'Closing this window keeps the deck running in the tray.' :
      ({ask: 'Closing this window asks whether to keep running.',
        keep: 'Closing this window keeps the deck running in the tray.',
        quit: 'Closing this window quits the app.'})[choice];
  }

  function quitApp() {
    act('quit').then(function (r) {
      if (!r.ok) { toast(r.text, true); return; }
      stopped = true;
      $('closeAsk').hidden = true;
      $('stopped').hidden = false;
      setTimeout(function () {
        if (ownWindow()) { window.pywebview.api.close(true); } else { window.close(); }
      }, 700);
    }).catch(function () { toast('The app didn\u2019t answer. Quit it from the tray.', true); });
  }

  function askQuit() {
    ask({title: 'Quit ' + (data ? data.app : 'the app') + '?', text: 'Your phone, Mic Guard and the Panic shortcut stop until you start it again. The stream carries on.', ok: 'Quit', warning: true}).then(function (yes) {
      if (yes) { quitApp(); }
    });
  }

  // Called by the app's own window when its close button is pressed and the answer is "ask".
  window.deckAskClose = function () {
    $('closeRemember').checked = false;
    $('closeAsk').hidden = false;
    $('closeKeep').focus();
  };
  $('closeCancel').addEventListener('click', function () { $('closeAsk').hidden = true; });
  $('closeKeep').addEventListener('click', function () {
    if ($('closeRemember').checked) { setCloseChoice('keep'); }
    $('closeAsk').hidden = true;
    if (ownWindow()) { window.pywebview.api.close(false); }
  });
  $('closeQuit').addEventListener('click', function () {
    if ($('closeRemember').checked) { setCloseChoice('quit'); }
    quitApp();
  });
  $('quitBtn').addEventListener('click', askQuit);
  $('quitBtn2').addEventListener('click', askQuit);
  var closeButtons = $('closeChoice').querySelectorAll('button');
  for (var c = 0; c < closeButtons.length; c++) {
    closeButtons[c].addEventListener('click', function (event) {
      setCloseChoice(event.currentTarget.getAttribute('data-value'));
    });
  }
  // In the background, the window rests in Windows' efficiency mode (the green leaf in
  // Task Manager). The deck itself always runs at full speed.
  function rest(on) {
    if (ownWindow() && window.pywebview.api.efficiency) { window.pywebview.api.efficiency(on); }
  }
  window.addEventListener('blur', function () { rest(true); });
  window.addEventListener('focus', function () { rest(false); });
  document.addEventListener('visibilitychange', function () { rest(document.hidden); });

  window.addEventListener('pywebviewready', function () {
    window.pywebview.api.set_close(closeChoice());
    $('closeChoiceCard').hidden = false;
    drawCloseChoice();
  });
  $('closeChoiceCard').hidden = !ownWindow();
  drawCloseChoice();

  window.addEventListener('hashchange', showPage);
  document.addEventListener('visibilitychange', poll);
  showPage();
  poll();
  setInterval(function () { if (!stopped) { poll(); } }, 1000);
  setInterval(function () {
    if (data && data.state.stream === 'live') { $('tallyText').textContent = streamWords(data.state); }
  }, 1000);
}());
