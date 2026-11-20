/* The laptop app window. Asks the app what OBS confirmed once a second, while the
   window is open, and shows it. Labels and names are always set as text. */
(function () {
  'use strict';

  var token = (location.search.match(/[?&]t=([^&]+)/) || [])[1] || '';
  var data = null;
  var clockOffset = 0;
  var deckPage = 0;
  var busy = false;

  var ICONS = {
    scene: 'M3 5h18v12H3z M8 21h8 M12 17v4',
    mic: 'M12 3a3 3 0 0 0-3 3v6a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3z M5 11a7 7 0 0 0 14 0 M12 18v3',
    camera: 'M3 7h12v10H3z M15 10l6-3v10l-6-3',
    eye: 'M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z M9 12a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
    scissors: 'M3 6a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M8.6 7.6L20 18 M8.6 16.4L20 6',
    sound: 'M4 9h4l5-4v14l-5-4H4z M16 9a4 4 0 0 1 0 6',
    music: 'M9 18V5l12-2v13 M3 18a3 3 0 1 0 6 0a3 3 0 1 0-6 0 M15 16a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
    keyboard: 'M2 6h20v12H2z M7 14h10',
    app: 'M4 4h16v16H4z M4 9h16',
    globe: 'M3 12a9 9 0 1 0 18 0a9 9 0 1 0-18 0 M3 12h18',
    stream: 'M10 12a2 2 0 1 0 4 0a2 2 0 1 0-4 0 M7.8 7.8a6 6 0 0 0 0 8.4 M16.2 7.8a6 6 0 0 1 0 8.4',
    record: 'M5 12a7 7 0 1 0 14 0a7 7 0 1 0-14 0'
  };
  function $(id) { return document.getElementById(id); }

  function icon(name) {
    var ns = 'http://www.w3.org/2000/svg';
    var svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    var path = document.createElementNS(ns, 'path');
    path.setAttribute('d', ICONS[name] || ICONS.app);
    svg.appendChild(path);
    return svg;
  }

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
    }).then(function (r) { return r.json(); });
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

  function showPage() {
    var page = (location.hash || '#home').slice(1);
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
    var state = data.state;
    var connected = state.obs === 'connected';
    document.title = data.app;
    var practice = !!state.practice;
    $('practice').hidden = !practice;
    setConn(connected ? (practice ? 'bad' : 'ok') : 'bad',
      connected ? (practice ? 'Practice OBS (not real)' : 'Connected to OBS') : 'OBS is closed');

    // Alerts
    var alerts = data.alerts || [];
    var alert = $('alert');
    alert.hidden = alerts.length === 0;
    alert.textContent = alerts.map(function (a) { return a.text; }).join(' · ');
    alert.className = 'alert' + (alerts.length && alerts[0].kind !== 'mic_guard' ? ' calm' : '');

    // Home
    $('homeSub').textContent = connected ? 'Everything here is what OBS has confirmed.' : (state.text || 'Waiting for OBS.');
    $('tally').className = 'tally' + (state.live ? ' live' : '');
    $('tallyText').textContent = connected ? streamWords(state) : 'OBS is closed';
    $('scene').textContent = connected ? (state.scene || '—') : '—';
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
    renderDeck(state);

    // Mic Guard
    $('mgOn').checked = !!data.micGuard.on;
    $('mgOnText').textContent = data.micGuard.on ? 'On' : 'Off';
    $('mgMic').textContent = 'Watching: ' + (data.micGuard.mic || 'no mic found in OBS');
    $('mgLevel').textContent = data.micGuard.thresholdDb + ' dB';

    // In OBS, About
    $('dockUrl').textContent = data.dockUrl;
    $('aboutName').textContent = data.app;
    var build = data.build || {};
    $('aboutVersion').textContent = 'Version ' + data.version +
      (build.build && build.build !== 'dev' ? ' · build ' + build.build + (build.date ? ' · ' + build.date.slice(0, 10) : '') : ' · from the code');
  }

  function renderPhones() {
    var list = $('phoneList');
    var ids = data.phones.map(function (p) { return p.id; }).join(',');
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
        name.textContent = phone.name;
        var remove = document.createElement('button');
        remove.className = 'btn quiet';
        remove.type = 'button';
        remove.textContent = 'Remove';
        remove.addEventListener('click', function () {
          act('remove', {id: phone.id}).then(function (r) { toast(r.text, !r.ok); poll(); });
        });
        li.appendChild(name);
        li.appendChild(remove);
        list.appendChild(li);
      });
    }
    $('phoneAddress').textContent = 'Phone address: ' + data.phoneAddress;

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

  function renderDeck(state) {
    var pages = deckPages();
    if (deckPage >= pages.length) { deckPage = Math.max(0, pages.length - 1); }
    $('page-deck').classList.toggle('editing', !!draft);
    $('pageTools').hidden = !draft;
    $('panicAdd').hidden = !draft;
    $('editCancel').hidden = !draft;
    $('editToggle').textContent = draft ? 'Save' : 'Edit deck';

    var tabs = $('deckTabs');
    tabs.textContent = '';
    tabs.hidden = pages.length < 2 && !draft;
    pages.forEach(function (page, index) {
      var b = document.createElement('button');
      b.type = 'button';
      b.textContent = page.name;
      b.className = index === deckPage ? 'on' : '';
      b.addEventListener('click', function () { deckPage = index; selected = -1; closeDrawer(); render(); });
      tabs.appendChild(b);
    });

    var holder = $('deckKeys');
    holder.textContent = '';
    var keys = pages[deckPage] ? pages[deckPage].keys : [];
    keys.forEach(function (key, index) {
      var el = document.createElement('div');
      var target = key.action.name;
      el.className = 'key' + (!draft && target && key.action.do === 'scene' && target === state.scene ? ' on' : '') +
        (draft && index === selected ? ' selected' : '');
      var kindType = typeOf(key.action.do);
      el.appendChild(icon(ICONS[key.icon] ? key.icon : (kindType ? kindType.icon : 'app')));
      var label = document.createElement('b');
      label.textContent = key.label;
      var kind = document.createElement('span');
      kind.textContent = kindType ? kindType.label : key.action.do;
      el.appendChild(label);
      el.appendChild(kind);
      if (draft) {
        el.tabIndex = 0;
        el.addEventListener('click', function () { openKey(index); });
      }
      holder.appendChild(el);
    });
    if (draft) {
      var add = document.createElement('div');
      add.className = 'key add';
      add.tabIndex = 0;
      add.textContent = '+ Add key';
      add.addEventListener('click', addKey);
      holder.appendChild(add);
    }
    renderPanic();
  }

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
        var remove = document.createElement('button');
        remove.className = 'btn quiet';
        remove.type = 'button';
        remove.textContent = 'Remove';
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
    draft = {pages: clone(activeProfile().pages), panic: clone(data.settings.panic)};
    selected = -1;
    act('obs_lists').then(function (r) {
      lists = {scenes: r.scenes || [], sources: r.sources || []};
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
    act('save_deck', {pages: draft.pages, panic: draft.panic}).then(function (r) {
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
    return draft.pages[deckPage].keys[selected];
  }

  function openKey(index) {
    buildDoSelect();
    selected = index;
    var key = currentKey();
    $('drawer').hidden = false;
    document.body.classList.add('drawer-open');
    $('drawerTitle').textContent = 'Key ' + (index + 1);
    $('kLabel').value = key.label;
    $('kDo').value = key.action.do;
    renderFields(key.action);
    render();
    $('kLabel').focus();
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
      if (spec.kind === 'scene' || spec.kind === 'source') {
        input = document.createElement('select');
        var names = spec.kind === 'scene' ? lists.scenes : lists.sources;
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
  }

  function readDrawer() {
    if (!draft || selected < 0) { return; }
    var key = currentKey();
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
    key.action = action;
    key.icon = type ? type.icon : '';
    render();
  }

  function addKey() {
    var keys = draft.pages[deckPage].keys;
    var scene = lists.scenes[0] || 'Scene';
    keys.push({label: scene, icon: 'scene', action: {do: 'scene', name: scene}});
    openKey(keys.length - 1);
  }

  function moveKey(step) {
    var keys = draft.pages[deckPage].keys;
    var to = selected + step;
    if (to < 0 || to >= keys.length) { return; }
    var key = keys.splice(selected, 1)[0];
    keys.splice(to, 0, key);
    selected = to;
    render();
  }

  function closeDrawer() {
    $('drawer').hidden = true;
    document.body.classList.remove('drawer-open');
    selected = -1;
  }

  function fillPanicTargets() {
    var kind = $('panicKind').value;
    fillSelect($('panicTarget'), kind === 'scene' ? lists.scenes : lists.sources, '');
  }

  $('editToggle').addEventListener('click', function () {
    if (draft) { readDrawer(); save(); } else { startEditing(); }
  });
  $('editCancel').addEventListener('click', stopEditing);
  $('kLabel').addEventListener('change', readDrawer);
  $('kDo').addEventListener('change', function () { renderFields(null); readDrawer(); });
  $('kDone').addEventListener('click', function () { readDrawer(); closeDrawer(); render(); });
  $('kLeft').addEventListener('click', function () { moveKey(-1); });
  $('kRight').addEventListener('click', function () { moveKey(1); });
  $('kDelete').addEventListener('click', function () {
    draft.pages[deckPage].keys.splice(selected, 1);
    closeDrawer();
    render();
  });
  $('pageAdd').addEventListener('click', function () {
    draft.pages.push({name: 'Page ' + (draft.pages.length + 1), keys: []});
    deckPage = draft.pages.length - 1;
    closeDrawer();
    render();
  });
  $('pageRename').addEventListener('click', function () {
    var name = window.prompt('Page name', draft.pages[deckPage].name);
    if (name && name.trim()) { draft.pages[deckPage].name = name.trim().slice(0, 40); render(); }
  });
  $('pageDelete').addEventListener('click', function () {
    if (draft.pages.length < 2) { toast('A deck needs at least one page.', true); return; }
    if (window.confirm('Delete the page "' + draft.pages[deckPage].name + '" and its keys?')) {
      draft.pages.splice(deckPage, 1);
      deckPage = 0;
      closeDrawer();
      render();
    }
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

  // Messages

  var toastTimer = null;
  function toast(text, bad) {
    var el = $('toast');
    el.textContent = text;
    el.className = 'toast show' + (bad ? ' bad' : '');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(function () { el.className = 'toast'; }, bad ? 4000 : 2200);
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
      $('qr').innerHTML = r.qr; // our own server's QR picture, never user text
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
  var MARK = {ok: '\u2714', bad: '\u2718', warn: '!', skip: '\u2013'};
  function runCheck() {
    var list = $('checks');
    list.textContent = '';
    var waiting = document.createElement('li');
    waiting.textContent = 'Checking…';
    list.appendChild(waiting);
    act('check').then(function (r) {
      lastReport = r.report;
      list.textContent = '';
      r.checks.forEach(function (c) {
        var li = document.createElement('li');
        li.className = c.state;
        var mark = document.createElement('span');
        mark.className = 'mark';
        mark.textContent = MARK[c.state];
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

  window.addEventListener('hashchange', showPage);
  document.addEventListener('visibilitychange', poll);
  showPage();
  poll();
  setInterval(poll, 1000);
  setInterval(function () {
    if (data && data.state.stream === 'live') { $('tallyText').textContent = streamWords(data.state); }
  }, 1000);
}());
