/* The phone's deck. Plain ES5 for Chrome 95 and older.

   It holds no settings and does no work: it signs and sends taps, and shows only what
   the laptop says OBS confirmed. Every label is set with textContent, never as HTML. */
(function () {
  'use strict';

  var VERSION = 1;
  var STORE = 'deck.pairing';
  var PAGE_STORE = 'deck.page'; // the page last shown, per deck, on this phone only
  var HOLD_MS = 1500; // keys that must be held: End stream, Leave call (matches app.css)
  var SLOW_MS = 1200; // after this, a waiting key says "Still trying…"
  var SHEET_MS = 230; // the deck sheet's slide (matches app.css)
  var REDUCED = !!(window.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches);

  // Outline icons, drawn for this app in a 24-unit box (docs/brand.md: 1.8 px lines).
  var ICONS = window.DECK_ICONS || {};
  function icon(name) {
    var ns = 'http://www.w3.org/2000/svg';
    var svg = document.createElementNS(ns, 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('class', 'icon');
    svg.setAttribute('aria-hidden', 'true');
    var path = document.createElementNS(ns, 'path');
    path.setAttribute('d', ICONS[name] || ICONS.app);
    svg.appendChild(path);
    return svg;
  }

  function setBar(id, iconName, words) {
    var button = $(id);
    button.textContent = '';
    button.appendChild(icon(iconName));
    var label = document.createElement('span');
    label.className = 'bar-label';
    label.textContent = words;
    button.appendChild(label);
  }

  var socket = null;
  var challenge = '';
  var n = 0;
  var joined = false;
  var deck = null;
  var state = {obs: 'closed'};
  var page = 0;
  var folder = null; // the open folder: {address: 'page.index', key, from: the deck page}
  var pending = {}; // n -> {el, timer}: taps of things that aren't keys
  // Keys: what a key says while its tap is out, and when (keys.js, build guide 5).
  var keyWaits = window.KeyWaits.create({draw: drawWait, noAnswer: noAnswer});
  var clockOffset = 0; // laptop clock minus phone clock, in seconds
  var openedAt = Math.round(performance.now());
  var openedSent = false;
  var retry = null;

  function $(id) {
    return document.getElementById(id);
  }

  // Size classes (build guide 8). Chrome 95 has no container queries, so the page names
  // its size on <html data-size> and the CSS takes columns and key heights from it.
  // Small: a narrow or short phone. Side: on its side. Then phone, large, tablets.
  var size = '';
  function sizeClass() {
    var w = window.innerWidth;
    var h = window.innerHeight;
    if (h <= 480 && w > h) { return 'side'; }
    if (w <= 360 || (h <= 700 && w < 600)) { return 'small'; }
    if (w <= 430) { return 'phone'; }
    if (w <= 599) { return 'large'; }
    return w <= 899 ? 'tablet-s' : 'tablet';
  }

  function setSize() {
    var now = sizeClass();
    if (now === size) { return; }
    size = now;
    document.documentElement.setAttribute('data-size', size);
    placeLevels();
  }
  setSize();
  window.addEventListener('resize', setSize);

  // This phone's own name, so the laptop lists "ASUS_X00TD", not a second "Phone". The
  // Android app knows it; a browser tells it in its user agent (Chrome now often hides it).
  function deviceModel() {
    try {
      if (window.AppBridge && window.AppBridge.deviceModel) {
        return String(window.AppBridge.deviceModel()).slice(0, 40);
      }
    } catch (e) {}
    return '';
  }

  function deviceName() {
    try {
      if (window.AppBridge && window.AppBridge.deviceName) {
        return String(window.AppBridge.deviceName()).slice(0, 40);
      }
    } catch (e) {}
    var agent = navigator.userAgent;
    var android = /Android[^;)]*;\s*([^;)]+?)(?:\s+Build\/[^;)]*)?\)/.exec(agent);
    if (android && android[1] !== 'K' && !/^wv$/i.test(android[1])) {
      return android[1].trim().slice(0, 40);
    }
    if (/iPhone/.test(agent)) {
      return 'iPhone';
    }
    if (/iPad/.test(agent)) {
      return 'iPad';
    }
    return /Android/.test(agent) ? 'Android phone' : '';
  }

  // Pairing details: from the QR code's "#" part once, then from this phone's storage.

  function readPairing() {
    var hash = location.hash.replace(/^#/, '');
    if (hash) {
      var found = {};
      hash.split('&').forEach(function (part) {
        var bits = part.split('=');
        found[bits[0]] = decodeURIComponent(bits[1] || '');
      });
      if (found.p && found.s) {
        savePairing(found.p, found.s);
      }
      history.replaceState(null, '', location.pathname); // the secret leaves the address bar
    }
    try {
      return JSON.parse(localStorage.getItem(STORE) || 'null');
    } catch (e) {
      return null;
    }
  }

  function savePairing(phone, secret) {
    try {
      localStorage.setItem(STORE, JSON.stringify({phone: phone, secret: secret}));
    } catch (e) {
      /* private mode: pairing lasts until the page closes */
    }
    memoryPairing = {phone: phone, secret: secret};
  }

  function forgetPairing() {
    try {
      localStorage.removeItem(STORE);
    } catch (e) {}
    memoryPairing = null;
  }

  var memoryPairing = null;
  var pairing = null;

  // The live link

  function connect() {
    clearTimeout(retry);
    pairing = readPairing() || memoryPairing;
    socket = new WebSocket('ws://' + location.host + '/live');
    joined = false;
    heard();
    socket.onmessage = function (event) {
      heard();
      var message;
      try {
        message = JSON.parse(event.data);
      } catch (e) {
        return;
      }
      try {
        receive(message);
      } catch (e2) {
        // One message the page can't use never stops the deck: the next one still works
        if (window.console) { console.error(e2); }
      }
    };
    socket.onclose = function () {
      clearTimeout(silence);
      document.body.classList.add('offline');
      joined = false;
      closeSheet();
      var unanswered = keyWaits.lost();
      failPending('Lost the laptop');
      if (unanswered) {
        toast('Lost the laptop', true); // those taps may or may not have happened
      }
      drawNoLink();
      if (deck && !$('deck').hidden) {
        drawStrip(); // the strip says it: Reconnecting, your stream carries on
      } else {
        showBanner('Lost the laptop. Reconnecting…', true);
      }
      retry = setTimeout(connect, 2000);
    };
  }

  // The laptop says "still here" every 10 seconds. 25 seconds of silence means the Wi-Fi
  // dropped without the link closing: close it, which shows the banner and reconnects.
  var silence = 0;
  function heard() {
    clearTimeout(silence);
    silence = setTimeout(function () {
      if (socket && socket.readyState <= 1) {
        socket.close();
      }
    }, 25000);
  }

  function send(message) {
    if (!socket || socket.readyState !== 1 || !pairing) {
      return 0;
    }
    n += 1;
    message.v = VERSION;
    message.n = n;
    message.c = challenge;
    socket.send(PhoneSign.seal(pairing.secret, message));
    return n;
  }

  function receive(message) {
    switch (message.type) {
      case 'tick':
        break;
      case 'hello':
        challenge = message.challenge;
        n = 0;
        if (message.app) {
          document.title = message.app;
        }
        hideBanner();
        document.body.classList.remove('offline');
        if (pairing) {
          send({type: 'join', phone: pairing.phone, device: deviceName(), model: deviceModel()});
        } else {
          showPair('');
        }
        break;
      case 'deck':
        if (!joined) {
          setTimeout(screenTip, 4000);
        }
        joined = true;
        if (!deck || deck.profile !== message.profile) {
          folder = null;
          page = savedPage(message.profile); // another deck: back to where you were in it
        }
        deck = message;
        showDeck();
        if (!openedSent) {
          openedSent = true;
          send({type: 'opened', ms: openedAt});
          askPictures();
          if (!tipsSeen()) {
            showTips();
          }
        }
        break;
      case 'state':
        state = message;
        if (typeof message.now === 'number') {
          clockOffset = message.now - Date.now() / 1000;
        }
        render();
        break;
      case 'ack':
        settle(message);
        break;
      case 'progress':
        progress(message);
        break;
      case 'toast':
        toast(message.text, null, 'info'); // something the laptop did by itself
        break;
      case 'chat':
        applyChat(message);
        break;
      case 'preview':
        applyPicture(message);
        break;
      case 'alert':
        showAlert(message);
        break;
      case 'alert_clear':
        clearAlert(message.kind);
        break;
      case 'pair_wait':
        $('pairNote').textContent = message.text;
        break;
      case 'paired':
        savePairing(message.phone, message.secret);
        pairing = memoryPairing;
        $('pairNote').textContent = 'Paired.';
        send({type: 'join', phone: pairing.phone, device: deviceName(), model: deviceModel()});
        break;
      case 'refused':
        refused(message);
        break;
    }
  }

  function refused(message) {
    if (message.kind === 'unknown_phone' || message.kind === 'bad_signature') {
      forgetPairing();
      pairing = null;
      showPair(message.text);
    } else if (message.kind === 'code') {
      $('pairNote').textContent = message.text;
    } else if (message.kind === 'version') {
      showBanner(message.text, true);
    } else if (message.n && pending[message.n]) {
      settle({n: message.n, ok: false, toast: message.text});
    } else {
      toast(message.text, true);
    }
  }

  // Screens

  // The loading shapes go once the laptop has answered one way or another.
  function loaded() {
    $('loading').hidden = true;
  }

  function showPair(note) {
    loaded();
    closeSheet();
    $('pair').hidden = false;
    $('deck').hidden = true;
    $('bar').hidden = true;
    $('deckChip').hidden = true;
    $('deckOnly').hidden = true;
    $('lookBtn').hidden = true;
    $('levelsBtn').hidden = true;
    $('strip').hidden = true;
    $('levels').hidden = true;
    $('chat').hidden = true;
    $('pairNote').textContent = note || '';
    document.body.classList.remove('on-air');
  }

  function showDeck() {
    loaded();
    $('pair').hidden = true;
    $('deck').hidden = false;
    var many = !!(deck.profiles && deck.profiles.length > 1);
    $('deckChip').hidden = !many; // more than one deck: the name opens the list
    $('deckOnly').hidden = many;
    $('lookBtn').hidden = false;
    $('deckName').textContent = deck.profile || '';
    $('deckOnly').textContent = deck.profile || '';
    $('deckChip').setAttribute('aria-label', 'Change deck. Now: ' + (deck.profile || ''));
    drawMe();
    if (folder) {
      // The deck changed: stay in the folder if it's still there, as a folder.
      var still = keyAt(folder.address);
      if (still && still.pages) {
        folder.key = still;
      } else {
        page = folder.from;
        folder = null;
      }
    }
    if (page >= pageCount()) {
      page = 0;
    }
    buildPages();
    buildTrack();
    buildBar();
    goTo(page, false);
    render();
  }

  // Keys the deck pins to the bottom bar, after Mic: up to two, set on the laptop.
  function buildBar() {
    var old = $('bar').querySelectorAll('.key');
    for (var i = 0; i < old.length; i++) {
      old[i].parentNode.removeChild(old[i]);
    }
    var after = $('mic');
    (deck.bar || []).slice(0, 2).forEach(function (key, index) {
      var button = makeKey(key, 'b.' + index);
      button.className += ' pin';
      after.parentNode.insertBefore(button, after.nextSibling);
      after = button;
    });
    document.body.classList.toggle('pins', !!(deck.bar && deck.bar.length));
  }

  // The pages being shown: the deck's, or the open folder's.
  function pages() {
    return folder ? folder.key.pages : deck.pages;
  }

  // This phone's job (Look): everything, or only keys, chat or sounds, so two phones can
  // share the work (one reads chat, one holds the keys). A job with nothing to show (no
  // chat set up, no sounds) falls back to everything.
  function job() {
    if (look.job === 'chat' && !(chat.twitch || chat.youtube || chat.kick)) { return 'all'; }
    if (look.job === 'sounds' && !(deck && deck.sounds && deck.sounds.length)) { return 'all'; }
    return look.job || 'all';
  }

  function doing(what) {
    var mine = job();
    return mine === 'all' || mine === what;
  }

  // The deck's own pages, unless this phone has another job; a folder always shows.
  function shownPages() {
    return folder || doing('keys') ? pages() : [];
  }

  // Live chat is one more page to swipe to, after the deck's own (never inside a folder).
  function chatHere() {
    return !folder && doing('chat') && !!(chat.twitch || chat.youtube || chat.kick);
  }

  // The sound board: one more page, before Chat, when the laptop has sounds.
  function soundsHere() {
    return !folder && doing('sounds') && !!(deck && deck.sounds && deck.sounds.length);
  }

  // Every page to swipe through, in order: the deck's own pages, Sounds and Chat, placed
  // and hidden as the deck says (laptop: Deck › Pages on the phone). A phone whose job is
  // only Chat or only Sounds shows that page even if the deck hides it.
  function tabsList() {
    var list = [];
    var own = shownPages();
    var have = {sounds: soundsHere(), chat: chatHere()};
    var tabs = (!folder && deck && deck.tabs) || {};
    var order = tabs.order || [];
    var hide = job() === 'all' ? (tabs.hide || []) : [];
    var next = 0;
    var placed = {};
    function addPage() {
      if (next < own.length) {
        list.push({kind: 'page', page: own[next], index: next});
        next += 1;
      }
    }
    function addExtra(name) {
      if (!placed[name] && have[name] && hide.indexOf(name) < 0) {
        list.push({kind: name});
      }
      placed[name] = true;
    }
    order.forEach(function (token) {
      if (token === 'page') { addPage(); } else { addExtra(token); }
    });
    while (next < own.length) { addPage(); }
    addExtra('sounds');
    addExtra('chat');
    return list;
  }

  function tabIndex(kind) {
    var list = tabsList();
    for (var i = 0; i < list.length; i++) {
      if (list[i].kind === kind) { return i; }
    }
    return -1;
  }

  function chatIndex() {
    return tabIndex('chat');
  }

  function pageCount() {
    return tabsList().length;
  }

  function keyAt(address) {
    var bits = address.split('.');
    var p = deck.pages[Number(bits[0])];
    return p ? p.keys[Number(bits[1])] : null;
  }

  // Pages: one segmented bar of names at the top, and a swipe between them.

  function buildPages() {
    var nav = $('pages');
    var tabs = tabsList();
    nav.textContent = '';
    var count = tabs.length;
    nav.hidden = count < 2 && !folder; // inside a folder its name always shows
    tabs.forEach(function (tab, index) {
      var button = document.createElement('button');
      button.type = 'button';
      button.textContent = tab.kind === 'page' ? tab.page.name : (tab.kind === 'sounds' ? 'Sounds' : 'Chat');
      if (tab.kind === 'chat') {
        button.className = 'chat-tab';
        var badge = document.createElement('span');
        badge.id = 'chatBadge';
        badge.className = 'badge';
        badge.hidden = true;
        button.appendChild(badge);
      }
      button.addEventListener('click', function () {
        goTo(index, true);
        savePage();
      });
      nav.appendChild(button);
    });
  }

  function buildTrack() {
    var track = $('track');
    var chatPanel = $('chat');
    if (chatPanel.parentNode !== document.body) {
      chatPanel.hidden = true;
      document.body.appendChild(chatPanel); // kept while the pages are rebuilt
    }
    track.textContent = '';
    tabsList().forEach(function (tab) {
      if (tab.kind === 'sounds') {
        track.appendChild(soundsSection());
        return;
      }
      if (tab.kind === 'chat') {
        var chatPage = document.createElement('section');
        chatPage.className = 'page chat-page';
        chatPage.setAttribute('aria-label', 'Chat');
        chatPage.appendChild(chatPanel);
        chatPanel.hidden = false;
        track.appendChild(chatPage);
        return;
      }
      var p = tab.page;
      var pageIndex = tab.index;
      var section = document.createElement('section');
      section.className = 'page';
      section.setAttribute('aria-label', p.name);
      var grid = document.createElement('div');
      grid.className = 'keys';
      // A page with few keys makes them bigger instead of leaving the screen empty
      var count = p.keys.length + (folder ? 1 : 0);
      if (count && count <= 4) {
        grid.className = 'keys roomy two';
      } else if (count && count <= 6) {
        grid.className = 'keys roomy';
      }
      if (folder) {
        grid.appendChild(backKey()); // first on every page of a folder
      } else if (!p.keys.length) {
        var empty = document.createElement('p');
        empty.className = 'empty';
        empty.textContent = 'No keys on this page yet. Add them in the app on your laptop.';
        section.appendChild(empty);
      }
      p.keys.forEach(function (key, index) {
        var address = (folder ? folder.address + '.' : '') + pageIndex + '.' + index;
        grid.appendChild(makeKey(key, address));
      });
      section.appendChild(grid);
      track.appendChild(section);
    });
  }

  function soundsSection() {
    var soundPage = document.createElement('section');
    soundPage.className = 'page sounds-page';
    soundPage.setAttribute('aria-label', 'Sounds');
    var soundGrid = document.createElement('div');
    soundGrid.className = 'keys';
    deck.sounds.forEach(function (sound) {
      soundGrid.appendChild(soundKey(sound));
    });
    soundGrid.appendChild(soundStopKey());
    soundPage.appendChild(soundGrid);
    return soundPage;
  }

  // Folders: a key that opens its own pages, one level deep. Opening one sends nothing.

  function openFolder(address, key) {
    folder = {address: address, key: key, from: page};
    page = 0;
    try {
      history.pushState({deckFolder: true}, ''); // the phone's own Back closes it
    } catch (e) {}
    buildPages();
    buildTrack();
    goTo(0, false);
    render();
  }

  function closeFolder() {
    if (!folder) {
      return;
    }
    page = folder.from;
    folder = null;
    buildPages();
    buildTrack();
    goTo(page, false);
    render();
  }

  // The Back key, the browser's Back, or the Android app's Back button
  function leaveFolder() {
    if (history.state && history.state.deckFolder) {
      history.back(); // popstate closes it, so history stays tidy
    } else {
      closeFolder();
    }
  }

  window.addEventListener('popstate', function () {
    closeFolder();
  });

  // Asked by the Android app when its Back button is pressed: true if a folder closed.
  window.deckBack = function () {
    if (folder) {
      leaveFolder();
      return true;
    }
    return false;
  };

  // Every key is built the same way: at the top its icon and, on the right, a mark (a
  // folder's arrow); at the foot its name, then its state in words.
  function keyParts(className, iconName, words, mark) {
    var button = document.createElement('button');
    button.type = 'button';
    button.className = className;
    var top = document.createElement('span');
    top.className = 'key-top';
    top.appendChild(icon(ICONS[iconName] ? iconName : 'app'));
    if (mark) {
      var sign = icon(mark);
      sign.setAttribute('class', 'icon key-mark');
      top.appendChild(sign);
    }
    var foot = document.createElement('span');
    foot.className = 'key-foot';
    var label = document.createElement('span');
    label.className = 'label';
    label.textContent = words;
    var line = document.createElement('span');
    line.className = 'state';
    foot.appendChild(label);
    foot.appendChild(line);
    button.appendChild(top);
    button.appendChild(foot);
    return button;
  }

  function backKey() {
    var button = keyParts('key back', 'previous', 'Back');
    button.querySelector('.state').textContent = 'Out of ' + folder.key.label;
    button.addEventListener('click', leaveFolder);
    return button;
  }

  function makeKey(key, address) {
    var button = keyParts('key' + (key.hold ? ' hold' : '') + (key.pages ? ' folder' : ''),
      key.icon, key.label, key.pages ? 'next' : '');
    button.setAttribute('data-key', address);
    if (key.color) {
      button.setAttribute('data-color', key.color); // one of the names app.css knows
    }
    var line = button.querySelector('.state');
    if (key.scene) { // a scene key: room for its picture, when pictures are on
      var picture = document.createElement('img');
      picture.className = 'key-pic';
      picture.alt = '';
      picture.setAttribute('data-scene', key.scene);
      picture.hidden = true;
      var fade = document.createElement('span');
      fade.className = 'key-fade';
      fade.hidden = true;
      button.insertBefore(fade, button.firstChild);
      button.insertBefore(picture, button.firstChild);
      drawPicture(picture);
    }
    button.keyInfo = key;
    button.deckId = deck.id; // a key from an older deck is refused, never pressed by mistake
    line.textContent = idleWords(key);
    if (key.pages) {
      button.addEventListener('click', function () {
        openFolder(address, key);
      });
    } else if (key.hold) {
      holdToPress(button);
    } else {
      button.addEventListener('click', function () {
        press(button);
      });
    }
    return button;
  }

  // Scene pictures: off unless chosen in Look (an old laptop and phone stay light). While
  // on, this phone asks the laptop for them now and every 30 s while its screen is on; the
  // laptop stops making them when no phone has asked for a while.
  var pictures = {};
  var PICTURE = /^data:image\/(jpeg|png);base64,[A-Za-z0-9+\/=]+$/;

  function picturesOn() { return look.pictures === 'on'; }

  function drawPicture(img) {
    var src = picturesOn() ? pictures[img.getAttribute('data-scene')] : '';
    if (src) {
      if (img.getAttribute('src') !== src) { img.setAttribute('src', src); }
      img.hidden = false;
    } else {
      img.hidden = true;
      img.removeAttribute('src');
    }
    // On a key, the picture fills it: a fade keeps the name clear, the state a chip
    var key = img.parentNode;
    if (key && key.classList && key.classList.contains('key')) {
      key.classList.toggle('has-pic', !!src);
      var fade = key.querySelector('.key-fade');
      if (fade) { fade.hidden = !src; }
    }
  }

  function drawPictures() {
    var all = document.querySelectorAll('.key-pic');
    for (var i = 0; i < all.length; i++) { drawPicture(all[i]); }
  }

  function askPictures() {
    if (joined && picturesOn() && !document.hidden) { sendQuiet({type: 'previews', on: true}); }
  }

  function applyPicture(message) {
    if (typeof message.scene !== 'string' || !PICTURE.test(message.image || '')) { return; }
    pictures[message.scene] = message.image;
    if (picturesOn()) {
      drawPictures();
      drawStrip();
    }
  }
  setInterval(askPictures, 30000);
  document.addEventListener('visibilitychange', askPictures);

  // A sound: plays on stream (into OBS), as the laptop decides. Its line says so.
  var quiet = {}; // message numbers whose answer needs no buzz or word

  function sendQuiet(message) {
    var sent = send(message);
    if (sent) { quiet[sent] = true; }
    return sent;
  }

  function soundKey(sound) {
    var button = keyParts('key sound-key', 'sound', sound.name);
    button.doing = {kind: 'sound'}; // its word while it waits: "Playing…"
    button.addEventListener('click', function () {
      var sent = send({type: 'sound', id: sound.id});
      if (sent) {
        wait(sent, button);
      }
    });
    return button;
  }

  function soundStopKey() {
    var button = keyParts('key sound-key stop', 'stop', 'Stop');
    button.doing = {kind: 'sound.stop'};
    button.querySelector('.state').textContent = 'All sounds';
    button.addEventListener('click', function () {
      var sent = send({type: 'sound_stop'});
      if (sent) {
        wait(sent, button);
      }
    });
    return button;
  }

  function goTo(index, smooth) {
    var track = $('track');
    page = index;
    var left = index * track.clientWidth;
    if (track.scrollTo) {
      track.scrollTo({left: left, behavior: smooth && !REDUCED ? 'smooth' : 'auto'});
    } else {
      track.scrollLeft = left;
    }
    markPage();
  }

  function markPage() {
    var nav = $('pages');
    var tabs = nav.children;
    for (var i = 0; i < tabs.length; i++) {
      if (i === page) {
        tabs[i].setAttribute('aria-current', 'page');
        // Keep the current tab in view when there are more than fit.
        nav.scrollLeft = tabs[i].offsetLeft - (nav.clientWidth - tabs[i].offsetWidth) / 2;
      } else {
        tabs[i].removeAttribute('aria-current');
      }
    }
    var onChat = page === chatIndex();
    if (onChat !== chatOpen) {
      chatOpen = onChat;
      if (onChat) {
        unread = 0;
        stickToEnd(false);
      }
      drawChat();
    }
    if (deck && joined) {
      drawLevels(); // Levels go with the keys, not over Chat or Sounds
    }
  }

  // A swipe ends on a page (CSS scroll snap); the tabs follow it.
  var scrollFrame = 0;
  $('track').addEventListener('scroll', function () {
    if (scrollFrame || !deck) {
      return;
    }
    scrollFrame = requestAnimationFrame(function () {
      scrollFrame = 0;
      var track = $('track');
      var index = Math.round(track.scrollLeft / (track.clientWidth || 1));
      if (index !== page && index >= 0 && index < pageCount()) {
        page = index;
        markPage();
        savePage();
      }
    });
  });
  window.addEventListener('resize', function () {
    if (deck && !$('deck').hidden) {
      goTo(page, false);
    }
  });

  function savedPage(profile) {
    try {
      var all = JSON.parse(localStorage.getItem(PAGE_STORE) || '{}');
      return typeof all[profile] === 'number' ? all[profile] : 0;
    } catch (e) {
      return 0;
    }
  }

  function savePage() {
    if (folder) {
      return; // the page remembered is the deck's own, not a folder's
    }
    try {
      var all = JSON.parse(localStorage.getItem(PAGE_STORE) || '{}');
      all[deck.profile] = page;
      localStorage.setItem(PAGE_STORE, JSON.stringify(all));
    } catch (e) {
      /* private mode: the page is remembered until the page closes */
    }
  }

  // Keys that must be held (End stream, Leave call): a slip of the thumb does nothing.

  function holdWords(key) {
    return key.kind === 'stream.stop' ? 'Hold to end' : 'Hold to use';
  }

  // What a key's line says when nothing is happening to it
  function idleWords(key) {
    if (key.hold) {
      return holdWords(key);
    }
    if (key.pages) {
      var count = 0;
      key.pages.forEach(function (p) {
        count += p.keys.length;
      });
      return count === 1 ? '1 key' : count + ' keys';
    }
    return key.steps ? key.steps + ' steps' : '';
  }

  function holdToPress(button) {
    var timer = null;
    var line = button.querySelector('.state');
    function begin(event) {
      if (button.disabled || timer || (event && event.button > 0)) {
        return;
      }
      button.classList.add('holding');
      line.textContent = 'Keep holding…';
      timer = setTimeout(function () {
        timer = null;
        button.classList.remove('holding');
        if (button.disabled) {
          return; // the link dropped mid-hold: the key already says so
        }
        line.textContent = idleWords(button.keyInfo);
        press(button);
      }, HOLD_MS);
    }
    function end(early) {
      if (!timer) {
        return;
      }
      clearTimeout(timer);
      timer = null;
      button.classList.remove('holding');
      line.textContent = idleWords(button.keyInfo);
      if (early) {
        toast('Keep your finger on the key until the bar fills', null, 'info');
      }
    }
    if (window.PointerEvent) {
      // A swipe to the next page cancels the pointer, so it never counts as a hold.
      button.addEventListener('pointerdown', begin);
      button.addEventListener('pointerup', function () {
        end(true);
      });
      button.addEventListener('pointercancel', function () {
        end(false);
      });
      button.addEventListener('pointerleave', function () {
        end(false);
      });
    } else {
      button.addEventListener('touchstart', begin);
      button.addEventListener('touchend', function (event) {
        event.preventDefault(); // no copy of the tap as a mouse click
        end(true);
      });
      button.addEventListener('touchmove', function () {
        end(false);
      });
      button.addEventListener('touchcancel', function () {
        end(false);
      });
      button.addEventListener('mousedown', begin);
      button.addEventListener('mouseup', function () {
        end(true);
      });
      button.addEventListener('mouseleave', function () {
        end(false);
      });
    }
    button.addEventListener('contextmenu', function (event) {
      event.preventDefault(); // a long press is ours, not the browser's menu
    });
    button.addEventListener('click', function (event) {
      if (event.detail === 0) {
        toast('Hold this key down to use it', null, 'info'); // Enter or Space can't hold
      }
    });
  }

  function press(button) {
    var sent = send({type: 'press', key: button.getAttribute('data-key'), deck: button.deckId});
    if (sent) {
      wait(sent, button);
    }
  }

  // A key's tap: its own words say what's happening (keys.js). Anything else (the bar,
  // the check's buttons, a deck from the list) dims while it waits, and a slow answer
  // gets a "Still trying…" message.
  function wait(sent, el) {
    if (el && el.classList.contains('key')) {
      keyWaits.start(sent, el, el.keyInfo || el.doing, state);
      return;
    }
    if (el) {
      el.classList.add('busy');
    }
    pending[sent] = {
      el: el,
      timer: setTimeout(function () {
        toast('Still trying…', null, 'info');
      }, SLOW_MS)
    };
  }

  // A key with several steps says which one is running; a wait isn't "slow".
  function progress(message) {
    keyWaits.step(message.n, message.step, message.of, message.wait);
  }

  function settle(ack) {
    if (quiet[ack.n]) { // a slider's step: only a problem is worth a word
      delete quiet[ack.n];
      if (!ack.ok && ack.toast) { toast(ack.toast, true); }
      return;
    }
    var ok = ack.ok || !!ack.check; // held back for the check isn't a failure
    var waiting = pending[ack.n];
    if (!keyWaits.answer(ack.n, ok) && waiting) {
      clearTimeout(waiting.timer);
      if (waiting.el) {
        flash(waiting.el, ok);
      }
      delete pending[ack.n];
    }
    if (ack.check) {
      showCheck(ack.check); // the sheet says it better than a message
    } else if (ack.toast) {
      toast(ack.toast, !ack.ok);
    }
    if (ack.ok && look.buzz === 'on') {
      buzz([15]);
    }
    render();
  }

  // A short glow on what answered: the toast says what happened in words.
  function flash(el, ok) {
    el.classList.remove('busy');
    glow(el, ok ? 'done' : 'failed');
  }

  function glow(el, mark) {
    el.classList.add(mark);
    setTimeout(function () {
      el.classList.remove(mark);
    }, 450);
  }

  // A key while its tap is out, as keys.js says: 'pending', 'step' and 'failed' show
  // their words; 'done' and 'rest' draw the key again from what OBS confirmed.
  function drawWait(el, look, words) {
    var line = el.querySelector('.state');
    if (look === 'pending' || look === 'step' || look === 'failed') {
      if (!el.hasAttribute('data-state')) {
        el.restWords = line ? line.textContent : ''; // a sound key's own line, for later
      }
      el.classList.remove('on', 'air', 'muted', 'done');
      el.setAttribute('data-state', look);
      if (line) {
        line.textContent = words;
      }
      return;
    }
    if (el.getAttribute('data-state') === 'nolink') {
      return; // the link dropped meanwhile: the key waits for the PC
    }
    el.removeAttribute('data-state');
    if (el.keyInfo) {
      drawKey(el, state.obs === 'connected');
    } else if (line) {
      line.textContent = el.restWords || '';
    }
    if (look === 'done') {
      glow(el, 'done');
    }
  }

  // No answer in time: say why, in words (the key already says "Didn't work").
  function noAnswer(el, key) {
    toast(key && key.needsObs === false ? 'The laptop didn\'t answer in time.' :
      'OBS didn\'t answer in time. Check OBS on your laptop.', true);
  }

  // The link to the PC dropped: every key that needs the PC says so, dashed, until the
  // PC sends the deck and what OBS confirmed again (a fresh deck replaces these keys).
  // Folders still open: they need no PC.
  function drawNoLink() {
    var keys = document.querySelectorAll('#track .key, #bar .key');
    for (var i = 0; i < keys.length; i++) {
      var el = keys[i];
      if (el.classList.contains('folder') || el.classList.contains('back')) {
        continue;
      }
      el.classList.remove('on', 'air', 'muted', 'done', 'holding');
      el.setAttribute('data-state', 'nolink');
      el.disabled = true;
      var line = el.querySelector('.state');
      if (line) {
        line.textContent = 'Waiting for PC';
      }
    }
    // The bar's Mic can't say on or muted without the PC: no guess, no tap
    var mic = $('mic');
    mic.disabled = true;
    mic.classList.remove('muted');
    setBar('mic', 'mic', 'Mic');
  }

  function failPending(text) {
    Object.keys(pending).forEach(function (key) {
      settle({n: Number(key), ok: false, toast: text});
    });
  }

  // Your decks: one per use (Streaming, Meetings, Work…). Switching is shared by every
  // phone, because the laptop holds which deck is in use. Decks are made on the laptop.

  function openSheet() {
    if (!deck || !deck.profiles) {
      return;
    }
    var list = $('sheetList');
    list.textContent = '';
    deck.profiles.forEach(function (name) {
      var current = name === deck.profile;
      var button = document.createElement('button');
      button.type = 'button';
      button.appendChild(icon(current ? 'check' : 'grid'));
      var label = document.createElement('span');
      label.className = 'sheet-name';
      label.textContent = name;
      button.appendChild(label);
      if (current) {
        button.setAttribute('aria-current', 'true');
        var tag = document.createElement('span');
        tag.className = 'sheet-tag';
        tag.textContent = 'In use';
        button.appendChild(tag);
      }
      button.addEventListener('click', function () {
        closeSheet();
        if (!current) {
          var sent = send({type: 'profile', name: name});
          if (sent) {
            wait(sent, null);
          }
        }
      });
      list.appendChild(button);
    });
    slideIn($('sheet'));
    $('deckChip').setAttribute('aria-expanded', 'true');
    var first = list.querySelector('[aria-current]') || list.querySelector('button');
    if (first) {
      first.focus();
    }
  }

  function slideIn(sheet) {
    sheet.hidden = false;
    void sheet.offsetWidth; // start the slide from below
    sheet.classList.add('open');
  }

  function slideOut(sheet) {
    if (sheet.hidden) {
      return;
    }
    sheet.classList.remove('open');
    setTimeout(function () {
      if (!sheet.classList.contains('open')) {
        sheet.hidden = true;
      }
    }, REDUCED ? 0 : SHEET_MS);
  }

  function closeSheet() {
    $('deckChip').setAttribute('aria-expanded', 'false');
    slideOut($('sheet'));
    slideOut($('look'));
    slideOut($('check'));
    slideOut($('levelsSheet'));
    if (!$('tips').hidden) {
      slideOut($('tips'));
      try {
        localStorage.setItem(TIPS_STORE, '1'); // shown once on this phone
      } catch (e) {}
    }
  }

  // How your deck works: a few lines, once per phone, the first time a deck shows.
  var TIPS_STORE = 'deck.tipsSeen';

  function tipsSeen() {
    try {
      return localStorage.getItem(TIPS_STORE) === '1';
    } catch (e) {
      return true;
    }
  }

  function showTips() {
    var list = $('tipsList');
    list.textContent = '';
    var tips = [];
    if (deck.pages.length > 1) {
      tips.push(['next', 'Swipe', ' left and right for more pages.']);
    }
    if (deck.profiles && deck.profiles.length > 1) {
      tips.push(['grid', 'Tap the deck\u2019s name', ' at the top to switch decks.']);
    }
    tips.push(['stream', 'Hold', ' keys like End stream until the bar fills.']);
    if (deck.usesObs !== false) {
      tips.push(['shield', 'Panic', ' hides everything at once; Undo brings it back.']);
    }
    tips.push(['sliders', 'The sliders button', ' changes key size, text and more.']);
    tips.forEach(function (tip) {
      var li = document.createElement('li');
      li.appendChild(icon(tip[0]));
      var words = document.createElement('span');
      var bold = document.createElement('b');
      bold.textContent = tip[1];
      words.appendChild(bold);
      words.appendChild(document.createTextNode(tip[2]));
      li.appendChild(words);
      list.appendChild(li);
    });
    slideIn($('tips'));
  }

  // Before you go live: what the laptop held the stream back for, with one-tap fixes.
  // Going live anyway is always the streamer's call.

  function showCheck(problems) {
    var list = $('checkList');
    list.textContent = '';
    problems.forEach(function (problem) {
      var li = document.createElement('li');
      li.appendChild(icon('shield'));
      var words = document.createElement('span');
      words.textContent = problem.words;
      li.appendChild(words);
      if (problem.fix) {
        var fix = document.createElement('button');
        fix.type = 'button';
        fix.className = 'btn btn-s btn-primary';
        fix.textContent = problem.fixWords || 'Fix';
        fix.addEventListener('click', function () {
          var sent = send({type: 'fix', what: problem.fix});
          if (sent) {
            wait(sent, fix);
          }
        });
        li.appendChild(fix);
      }
      list.appendChild(li);
    });
    $('checkAll').hidden = problems.length > 0;
    $('goLive').textContent = problems.length ? 'Go live anyway' : 'Go live';
    if ($('check').hidden) {
      slideIn($('check'));
    }
  }

  $('goLive').addEventListener('click', function () {
    var sent = send({type: 'golive'});
    if (sent) {
      wait(sent, $('goLive'));
    }
    slideOut($('check'));
  });

  // Look on this phone: key size, text, which hand, contrast, buzz. Kept on the phone.

  var LOOK_STORE = 'deck.look';
  var LOOK_DEFAULT = {size: 'm', text: 'normal', hand: 'right', contrast: 'off', buzz: 'on', full: 'off', theme: 'dark', barText: 'words', pictures: 'off', job: 'all', lang: 'en'};
  var look = readLook();

  function readLook() {
    var saved = {};
    try {
      saved = JSON.parse(localStorage.getItem(LOOK_STORE) || '{}') || {};
    } catch (e) {}
    var chosen = {};
    Object.keys(LOOK_DEFAULT).forEach(function (name) {
      chosen[name] = typeof saved[name] === 'string' ? saved[name] : LOOK_DEFAULT[name];
    });
    return chosen;
  }

  function applyLook() {
    var body = document.body.classList;
    body.toggle('size-s', look.size === 's');
    body.toggle('size-l', look.size === 'l');
    body.toggle('size-list', look.size === 'list');
    body.toggle('text-big', look.text === 'big');
    body.toggle('hand-left', look.hand === 'left');
    body.toggle('contrast', look.contrast === 'on');
    body.toggle('bar-icons', look.barText === 'icons');
    body.toggle('bar-hidden', look.barText === 'hidden'); // this phone only: Panic goes too
    // Full screen is the Android app's to give: in a browser the switch shows, greyed out
    var app = !!(window.AppBridge && window.AppBridge.setFullScreen);
    var fullSwitch = document.querySelector('[data-switch="full"]');
    if (fullSwitch) {
      fullSwitch.disabled = !app;
      $('fullHint').textContent = app ?
        'Hides the phone\u2019s clock and buttons; swipe from the edge to see them' :
        'In the Android app only';
    }
    if (app) {
      try { window.AppBridge.setFullScreen(look.full === 'on'); } catch (e) { /* older app */ }
    }
    ['graphite', 'light', 'midnight', 'sunset', 'forest', 'coast'].forEach(function (name) {
      body.toggle('theme-' + name, look.theme === name);
    });
    if (window.DECK_LANG) { window.DECK_LANG.use(look.lang); }
    var tint = {graphite: '#0E0E0F', light: '#F2F2F7', midnight: '#080D1F', sunset: '#14081F', forest: '#0A120D', coast: '#071A22'}[look.theme] || '#0A0912';
    var meta = document.querySelector('meta[name="theme-color"]');
    if (meta) { meta.setAttribute('content', tint); }
    var groups = document.querySelectorAll('[data-look]');
    for (var g = 0; g < groups.length; g++) {
      var name = groups[g].getAttribute('data-look');
      var options = groups[g].querySelectorAll('button');
      for (var o = 0; o < options.length; o++) {
        var on = options[o].getAttribute('data-value') === look[name];
        options[o].setAttribute('aria-checked', on ? 'true' : 'false');
      }
    }
    var switches = document.querySelectorAll('[data-switch]');
    for (var w = 0; w < switches.length; w++) {
      switches[w].setAttribute('aria-checked', look[switches[w].getAttribute('data-switch')] === 'on' ? 'true' : 'false');
      switchWord(switches[w]);
    }
  }

  function chooseLook(name, value) {
    look[name] = value;
    try {
      localStorage.setItem(LOOK_STORE, JSON.stringify(look));
    } catch (e) {
      /* private mode: the look lasts until the page closes */
    }
    applyLook();
    if (name === 'pictures') {
      if (value === 'on') { askPictures(); } else { sendQuiet({type: 'previews', on: false}); }
      drawPictures();
    }
    if (name === 'job' && deck) { // other pages: start at the first
      folder = null;
      page = 0;
    }
    if (name === 'job' && deck) { // a page more or less
      buildPages();
      buildTrack();
      page = Math.min(page, pageCount() - 1);
      render();
    }
    goTo(page, false); // a new key size can change the page width
  }

  (function () {
    // A switch flips its setting between on and off at once
    var switches = document.querySelectorAll('[data-switch]');
    for (var w = 0; w < switches.length; w++) {
      switches[w].addEventListener('click', function (event) {
        var name = event.currentTarget.getAttribute('data-switch');
        chooseLook(name, look[name] === 'on' ? 'off' : 'on');
      });
    }
    var groups = document.querySelectorAll('[data-look]');
    for (var g = 0; g < groups.length; g++) {
      (function (group) {
        var options = group.querySelectorAll('button');
        for (var o = 0; o < options.length; o++) {
          options[o].addEventListener('click', function (event) {
            chooseLook(group.getAttribute('data-look'), event.currentTarget.getAttribute('data-value'));
          });
        }
      }(groups[g]));
    }
  }());

  // Live chat, the last page to swipe to. The laptop reads Twitch and YouTube chat with
  // no account and sends each message as plain text; both show in one list. Stays at the
  // newest message unless the person scrolled up to read.
  var chat = {twitch: '', youtube: '', kick: '', status: 'off', youtubeStatus: 'off', kickStatus: 'off'};
  var chatOpen = false;
  var unread = 0;
  var MAX_CHAT = 200;

  function applyChat(message) {
    var before = chatIndex() >= 0;
    if ('twitch' in message) {
      chat.twitch = message.twitch;
      chat.youtube = message.youtube;
      chat.kick = message.kick || '';
    }
    if (message.status) { chat.status = message.status; }
    if (message.youtubeStatus) { chat.youtubeStatus = message.youtubeStatus; }
    if (message.kickStatus) { chat.kickStatus = message.kickStatus; }
    if (message.messages) {
      $('chatList').textContent = '';
      message.messages.forEach(addChatLine);
      unread = 0;
      stickToEnd(false);
    }
    var fresh = message.new || [];
    if (fresh.length) {
      // A raid comes as bundles: many lines at once go in still, and the list jumps.
      var burst = fresh.length > 5;
      var atEnd = nearEnd();
      $('chatList').classList.toggle('burst', burst);
      fresh.slice(-MAX_CHAT).forEach(addChatLine);
      if (!chatOpen) {
        unread += fresh.length;
      } else if (atEnd) {
        stickToEnd(!burst);
      } else {
        $('chatNew').hidden = false;
      }
    }
    if (deck && before !== (chatIndex() >= 0)) { // chat came or went: one page more or less
      buildPages();
      buildTrack();
      goTo(Math.min(page, pageCount() - 1), false);
      render();
    }
    drawChat();
  }

  function addChatLine(line) {
    var list = $('chatList');
    var item = document.createElement('li');
    var from = line.platform === 'youtube' || line.platform === 'kick' ? line.platform : 'twitch';
    item.className = 'from-' + from;
    var tag = document.createElement('span');
    tag.className = 'chat-from ' + from;
    tag.textContent = {youtube: 'YT', kick: 'KK', twitch: 'TW'}[from];
    tag.title = {youtube: 'YouTube', kick: 'Kick', twitch: 'Twitch'}[from];
    var name = document.createElement('b');
    name.textContent = line.name;
    if (/^#[0-9A-Fa-f]{6}$/.test(line.color || '')) { name.style.color = line.color; }
    var words = document.createElement('span');
    words.textContent = ' ' + line.text; // plain text, never HTML
    item.appendChild(tag);
    item.appendChild(name);
    item.appendChild(words);
    list.appendChild(item);
    while (list.children.length > MAX_CHAT) { list.removeChild(list.firstChild); }
  }

  function nearEnd() {
    var list = $('chatList');
    return list.scrollHeight - list.scrollTop - list.clientHeight < 48;
  }

  function stickToEnd(smooth) {
    var list = $('chatList');
    if (smooth && !REDUCED && list.scrollTo) {
      list.scrollTo({top: list.scrollHeight, behavior: 'smooth'});
    } else {
      list.style.scrollBehavior = 'auto'; // a jump, not the CSS glide
      list.scrollTop = list.scrollHeight;
      list.style.scrollBehavior = '';
    }
    $('chatNew').hidden = true;
  }

  var TWITCH_SAYS = {connecting: 'Connecting to Twitch…', reconnecting: 'Twitch: reconnecting…'};
  var KICK_SAYS = {connecting: 'Connecting to Kick…', live: 'Kick: live', reconnecting: 'Kick: reconnecting…', blocked: "Kick: can't connect"};
  var YOUTUBE_SAYS = {
    waiting: 'YouTube: not live yet', connecting: 'Connecting to YouTube…',
    live: 'YouTube: live', reconnecting: 'YouTube: reconnecting…', ended: 'YouTube: stream ended',
    disabled: 'YouTube: chat is turned off for this stream'
  };

  function drawChat() {
    var both = (chat.twitch ? 1 : 0) + (chat.youtube ? 1 : 0) + (chat.kick ? 1 : 0) > 1;
    $('chatList').classList.toggle('both', both);
    var empty = !$('chatList').children.length;
    $('chatEmpty').hidden = !empty;
    $('chatEmpty').textContent = chat.youtube && !chat.twitch && !chat.kick && chat.youtubeStatus === 'waiting' ?
      "Your YouTube chat shows here once you're live, main or vertical. It can take a minute for YouTube to list a new stream." :
      'No messages yet. They show here as they come.';
    $('chatYoutube').hidden = !chat.youtube;
    var says = [];
    if (chat.twitch) { says.push(TWITCH_SAYS[chat.status] || 'Twitch: ' + chat.twitch); }
    if (chat.youtube && YOUTUBE_SAYS[chat.youtubeStatus]) { says.push(YOUTUBE_SAYS[chat.youtubeStatus]); }
    if (chat.kick && KICK_SAYS[chat.kickStatus]) { says.push(KICK_SAYS[chat.kickStatus]); }
    $('chatStatus').textContent = says.join(' · ');  // wraps to two lines on a narrow phone
    var badge = $('chatBadge');
    if (badge) {
      badge.hidden = chatOpen || !unread;
      badge.textContent = unread > 99 ? '99+' : String(unread);
    }
  }

  $('chatNew').addEventListener('click', function () { stickToEnd(true); });
  $('chatList').addEventListener('scroll', function () {
    if (nearEnd()) { $('chatNew').hidden = true; }
  });
  $('chatYoutube').addEventListener('click', function () {
    if (!chat.youtube) { return; }
    if (window.AppBridge && window.AppBridge.openLink) {
      window.AppBridge.openLink(chat.youtube); // the app opens YouTube or the browser
    } else {
      window.open(chat.youtube, '_blank', 'noopener');
    }
  });

  // The person: their name and colour, set on the laptop. The round button shows their
  // initial, and the sheet says hello.
  var ME_COLORS = {blue: '#0B63CE', green: '#30D158', purple: '#BF5AF2', orange: '#FF9F0A', pink: '#FF7AB8', teal: '#40C8E0'};

  function drawMe() {
    var me = deck && deck.me ? deck.me : {};
    var name = me.name || '';
    var words = name.trim().split(/\s+/).filter(Boolean);
    var letters = words.length ? (words[0].charAt(0) + (words[1] ? words[1].charAt(0) : '')).toUpperCase() : '';
    var button = $('lookBtn');
    button.classList.toggle('me-btn', !!name);
    var shown = button.querySelector('.me-letters');
    if (name) {
      if (!shown) {
        shown = document.createElement('span');
        shown.className = 'me-letters';
        button.appendChild(shown);
      }
      shown.textContent = letters;
      button.style.background = ME_COLORS[me.color] || '#3A3A3C';
      button.setAttribute('aria-label', 'You and this phone');
    } else {
      if (shown) { button.removeChild(shown); }
      button.style.background = '';
      button.setAttribute('aria-label', 'Look on this phone');
    }
    $('meHead').hidden = !name;
    if (name) {
      $('meAvatar').textContent = letters;
      $('meAvatar').style.background = ME_COLORS[me.color] || '#3A3A3C';
      $('meHello').textContent = 'Hi, ' + words[0];
    }
  }

  $('lookBtn').appendChild(icon('sliders'));
  $('lookBtn').addEventListener('click', function () {
    slideIn($('look'));
    var first = $('look').querySelector('[aria-checked="true"]');
    if (first) {
      first.focus();
    }
  });
  applyLook();

  $('deckChip').appendChild(icon('down'));
  $('deckChip').addEventListener('click', openSheet);
  $('stripPh').appendChild(icon('scene'));
  $('levelsBtn').appendChild(icon('levels'));
  $('levelsBtn').addEventListener('click', function () {
    slideIn($('levelsSheet'));
  });
  var closers = document.querySelectorAll('[data-close]');
  for (var c = 0; c < closers.length; c++) {
    closers[c].addEventListener('click', closeSheet);
  }
  document.addEventListener('keydown', function (event) {
    if (event.key === 'Escape') {
      closeSheet();
    }
  });

  // Drawing what OBS confirmed

  function render() {
    if (!joined || !deck) {
      return;
    }
    var connected = state.obs === 'connected';
    // A deck with no OBS key (Meetings, Work…) never talks about OBS, unless OBS is open.
    var usesObs = deck.usesObs !== false;
    hideBanner(); // the strip says what OBS is doing, or that it's closed
    drawStrip();
    drawVertical(connected);
    $('rec').hidden = !(connected && state.recording);
    // The safety net: streaming with the replay buffer off means "Clip" saves nothing.
    $('replayWarn').hidden = !(connected && state.live && state.replay === false);
    $('practice').hidden = !state.practice;

    // The bottom bar: as the deck says (its editor), or else on decks that use OBS or pin
    // keys. A deck for Discord or work gets the whole screen for its keys.
    var bar = deck.showBar === true ? true : deck.showBar === false ? false :
      (usesObs || !!(deck.bar && deck.bar.length));
    if (look.barText === 'hidden') { bar = false; } // Look on this phone: hidden here
    $('bar').hidden = !bar;
    document.body.classList.toggle('no-bar', !bar);

    var buttons = document.querySelectorAll('#track .key, #bar .key');
    for (var i = 0; i < buttons.length; i++) {
      drawKey(buttons[i], connected);
    }

    var mic = $('mic');
    mic.disabled = !connected || state.mic === 'none';
    mic.classList.toggle('muted', state.mic === 'muted');
    setBar('mic', state.mic === 'muted' ? 'micOff' : 'mic',
      state.mic === 'muted' ? 'Mic muted' : (state.mic === 'on' ? 'Mic on' : 'No mic'));
    $('undo').disabled = !state.canUndo;
    $('panic').disabled = !connected || !deck.panic;
    drawLevels();
  }

  // The live strip (build guide 4): in one look, live or not, which scene, mic on or off.
  // Only what OBS confirmed; the clock runs on the laptop's time. "nolink": the PC is out
  // of reach. A deck with no OBS key has no strip while OBS is closed: its keys get the room.
  var stripSaid = '';
  function stripLook() {
    if (!deck) { return ''; }
    if (!joined) { return 'nolink'; }
    if (state.obs === 'connected') { return state.live ? 'on' : 'off'; }
    return deck.usesObs !== false ? 'closed' : '';
  }

  function drawStrip() {
    var strip = $('strip');
    var now = stripLook();
    strip.hidden = !now || $('deck').hidden;
    document.body.classList.toggle('on-air', now === 'on');
    if (!now) {
      return;
    }
    strip.setAttribute('data-live', now);
    var connected = now === 'on' || now === 'off';
    var pill = {on: 'Live', nolink: 'Reconnecting', closed: 'OBS is closed'}[now] || streamWords();
    $('tally').textContent = pill;
    var big = $('stripBig');
    if (now === 'on') {
      big.textContent = clock(Date.now() / 1000 + clockOffset - (state.liveSince || 0));
    } else if (now === 'off') {
      big.textContent = state.scene || '';
    } else {
      big.textContent = now === 'nolink' ? 'Your stream carries on' : (state.text || 'OBS is closed');
    }
    if (now !== 'nolink') {
      $('scene').textContent = connected ? state.scene || '' : '';
    } else {
      $('scene').textContent = 'Waiting for PC';
    }
    var img = $('stripImg');
    var src = connected && picturesOn() ? pictures[state.scene] : '';
    if (src) {
      if (img.getAttribute('src') !== src) { img.setAttribute('src', src); }
      img.hidden = false;
    } else if (now !== 'nolink') { // with no link the last picture stays, greyed
      img.hidden = true;
      img.removeAttribute('src');
    }
    $('stripPh').hidden = !img.hidden;
    if (now === 'nolink') { // nothing here is confirmed any more
      $('vtally').hidden = true;
      $('rec').hidden = true;
      drawLevels();
    }
    var sub = $('stripSub');
    sub.textContent = '';
    sub.className = 'strip-sub';
    var micWords = '';
    if (connected && state.mic !== 'none') {
      micWords = state.mic === 'muted' ? 'Mic muted' : 'Mic on';
      sub.className = 'strip-sub ' + (state.mic === 'muted' ? 'muted' : 'on');
      sub.appendChild(icon(state.mic === 'muted' ? 'micOff' : 'mic'));
      var words = document.createElement('span');
      words.textContent = micWords;
      sub.appendChild(words);
    } else if (now === 'nolink') {
      sub.textContent = 'Keys wait until your PC answers';
    }
    // For a screen reader, said politely, and only when something other than the clock
    // changed. Each part is whole, so it can be said in another language too.
    var parts = now === 'nolink' ? ['Reconnecting', 'Your stream carries on', 'Keys wait until your PC answers'] :
      [pill === 'Live' ? 'Live' : pill, connected ? state.scene || '' : big.textContent, micWords];
    var said = parts.join('|');
    if (said !== stripSaid) {
      stripSaid = said;
      var say = $('stripSay');
      say.textContent = '';
      parts.forEach(function (part) {
        if (!part) { return; }
        var piece = document.createElement('span');
        piece.textContent = part;
        say.appendChild(piece);
        say.appendChild(document.createTextNode('. '));
      });
    }
  }

  // Levels: the mic and desktop audio, as OBS confirmed them (state.levels). A slider
  // follows the finger while it moves, then OBS's answer; the laptop only ever changes
  // these two sources. On a small phone they live in a sheet behind the Levels button.
  var LEVEL_NAMES = {mic: 'Mic', desktop: 'Desktop'};
  var levelRows = {};

  function placeLevels() {
    var levels = $('levels');
    if (size === 'small') {
      if (levels.parentNode !== $('levelsHere')) { $('levelsHere').appendChild(levels); }
    } else if (levels.parentNode !== $('bar').parentNode) {
      $('bar').parentNode.insertBefore(levels, $('bar'));
      slideOut($('levelsSheet'));
    }
    if (deck) { drawLevels(); }
  }

  function setIcon(button, name) {
    var old = button.querySelector('.icon');
    if (old && old.getAttribute('data-icon') === name) { return; }
    var fresh = icon(name);
    fresh.setAttribute('data-icon', name);
    if (old) { button.replaceChild(fresh, old); } else { button.appendChild(fresh); }
  }

  function drawLevels() {
    var connected = joined && state.obs === 'connected';
    var list = tabsList();
    var onKeys = !list.length || !list[page] || list[page].kind === 'page';
    var rows = connected && doing('keys') && deck.usesObs !== false ? (state.levels || []) : [];
    var seen = {};
    rows.forEach(function (row) {
      if (!LEVEL_NAMES[row.which] || seen[row.which]) { return; }
      seen[row.which] = true;
      drawLevel(levelRows[row.which] || makeLevel(row.which), row);
    });
    Object.keys(levelRows).forEach(function (which) {
      if (!seen[which]) {
        levelRows[which].row.parentNode.removeChild(levelRows[which].row);
        delete levelRows[which];
      }
    });
    var any = Object.keys(levelRows).length > 0;
    $('levels').hidden = !any || (size !== 'small' && !onKeys);
    $('levelsBtn').hidden = !(any && size === 'small');
  }

  function drawLevel(it, row) {
    it.muted = !!row.muted;
    it.row.classList.toggle('muted', it.muted);
    it.word.textContent = it.muted ? 'Muted' : 'On';
    var mic = it.which === 'mic';
    setIcon(it.mute, mic ? (it.muted ? 'micOff' : 'mic') : (it.muted ? 'soundOff' : 'sound'));
    var name = mic ? (it.muted ? 'Unmute mic' : 'Mute mic') :
      (it.muted ? 'Unmute desktop audio' : 'Mute desktop audio');
    if (it.name !== name) { // set only when it changes: another language swaps it too
      it.name = name;
      it.mute.setAttribute('aria-label', name);
    }
    var volume = Math.max(0, Math.min(100, Number(row.volume) || 0));
    if (!it.dragging && Date.now() > it.calm) { // never pull a slider from under a finger
      it.slider.value = String(volume);
      it.value.textContent = volume + '%';
    }
  }

  function makeLevel(which) {
    var row = document.createElement('div');
    row.className = 'level';
    var mute = document.createElement('button');
    mute.type = 'button';
    mute.className = 'level-mute';
    var name = document.createElement('span');
    name.className = 'level-name';
    var title = document.createElement('b');
    title.textContent = LEVEL_NAMES[which];
    var word = document.createElement('span');
    word.className = 'level-state';
    name.appendChild(title);
    name.appendChild(word);
    var slider = document.createElement('input');
    slider.type = 'range';
    slider.min = '0';
    slider.max = '100';
    slider.step = '1';
    slider.setAttribute('aria-label', which === 'mic' ? 'Mic volume' : 'Desktop volume');
    var value = document.createElement('span');
    value.className = 'level-value';
    value.setAttribute('aria-hidden', 'true');
    row.appendChild(mute);
    row.appendChild(name);
    row.appendChild(slider);
    row.appendChild(value);
    var it = {which: which, row: row, mute: mute, word: word, slider: slider, value: value,
      muted: false, dragging: false, calm: 0, last: 0, timer: 0};
    mute.addEventListener('click', function () {
      // The mic's own button does what the bar's Mic does (Mic Guard knows it)
      var sent = which === 'mic' ? send({type: 'mic'}) :
        send({type: 'level', which: which, mute: !it.muted});
      if (sent) { wait(sent, mute); }
    });
    slider.addEventListener('input', function () {
      it.dragging = true;
      value.textContent = slider.value + '%';
      clearTimeout(it.timer);
      var since = Date.now() - it.last;
      if (since >= 150) { // at most about 7 a second while the finger moves
        sendVolume(it);
      } else {
        it.timer = setTimeout(function () { sendVolume(it); }, 150 - since);
      }
    });
    slider.addEventListener('change', function () {
      clearTimeout(it.timer);
      sendVolume(it);
      it.dragging = false;
      it.calm = Date.now() + 800; // OBS's answers to the last moves are still coming
    });
    $('levels').appendChild(row);
    levelRows[which] = it;
    return it;
  }

  function sendVolume(it) {
    it.last = Date.now();
    sendQuiet({type: 'level', which: it.which, volume: Number(it.slider.value)});
  }

  // The vertical stream (Aitum Vertical plugin), as the plugin reports it
  function drawVertical(connected) {
    var v = connected && deck.vertical ? state.vertical : null;
    var line = $('vtally');
    line.hidden = !v;
    if (v) {
      line.className = 'vtally' + (v.live ? ' live' : '');
      line.textContent = verticalWords(v);
    }
  }

  function verticalWords(v) {
    var words = v.live && v.liveSince ?
      'Vertical live ' + clock(Date.now() / 1000 + clockOffset - v.liveSince) :
      (v.live ? 'Vertical live' : 'Vertical off air');
    return words + (v.recording ? ' · Rec' : '');
  }

  function streamWords() {
    if (state.stream === 'live' && state.liveSince) {
      return 'Live ' + clock(Date.now() / 1000 + clockOffset - state.liveSince);
    }
    return {
      starting: 'Going live…',
      stopping: 'Ending…',
      reconnecting: 'Reconnecting stream…'
    }[state.stream] || 'Off air';
  }

  function clock(seconds) {
    seconds = Math.max(0, Math.floor(seconds));
    var h = Math.floor(seconds / 3600);
    var m = Math.floor(seconds / 60) % 60;
    var s = seconds % 60;
    return (h ? h + ':' : '') + (m < 10 && h ? '0' : '') + m + ':' + (s < 10 ? '0' : '') + s;
  }

  function drawKey(button, connected) {
    var key = button.keyInfo;
    if (!key) {
      return; // the Back key of a folder
    }
    var line = button.querySelector('.state');
    var needsObs = key.needsObs !== false; // from the laptop's action registry
    button.disabled = needsObs && !connected;
    button.classList.remove('on', 'air', 'muted');
    if (button.classList.contains('holding') || keyWaits.showing(button)) {
      return; // its line says what is happening now
    }
    if (key.second) {
      // Two-way: the key shows the job its next tap does, as the laptop counts turns.
      var onSecond = (state.second || []).indexOf(button.getAttribute('data-key')) >= 0;
      var next = onSecond ? key.second : key;
      button.querySelector('.label').textContent = next.label;
      var shown = button.querySelector('.key-top .icon');
      var want = ICONS[next.icon] ? next.icon : 'app';
      if (shown && shown.getAttribute('data-icon') !== want) {
        var fresh = icon(want);
        fresh.setAttribute('data-icon', want);
        shown.parentNode.replaceChild(fresh, shown);
      }
      line.textContent = 'Then: ' + (onSecond ? key.label : key.second.label);
      return;
    }
    line.textContent = keyWords(key, button, connected, needsObs);
  }

  // A hold key says how to use it and a key with steps how many; others show what OBS
  // confirmed (lighting up while they're on).
  function keyWords(key, button, connected, needsObs) {
    if (key.hold || key.steps || key.pages) {
      return idleWords(key);
    }
    // The scene viewers see: On air (red) while that stream is live, Showing (green) off air
    if (connected && key.scene && key.scene === state.scene) {
      button.classList.add(state.live ? 'air' : 'on');
      return state.live ? 'On air' : 'Showing';
    }
    if (connected && key.vscene && state.vertical && key.vscene === state.vertical.scene) {
      button.classList.add(state.vertical.live ? 'air' : 'on');
      return state.vertical.live ? 'On air' : 'Showing';
    }
    if (connected && key.source && key.source === state.micName) {
      button.classList.add(state.mic === 'muted' ? 'muted' : 'on');
      return state.mic === 'muted' ? 'Muted' : 'On';
    }
    return !connected && needsObs ? 'OBS is closed' : '';
  }

  // Every switch says On or Off in words beside it (never colour alone). The word is
  // hidden from screen readers: the switch itself says whether it's on.
  function switchWord(button) {
    var word = button.previousElementSibling;
    if (word && word.classList.contains('toggle-word')) {
      var on = button.getAttribute('aria-checked') === 'true';
      word.textContent = on ? 'On' : 'Off';
      word.classList.toggle('on', on);
    }
  }

  // Messages to the streamer

  // The Android app offers a bridge that buzzes even where the browser can't.
  function buzz(pattern) {
    if (window.AppBridge && window.AppBridge.vibrate) {
      window.AppBridge.vibrate(pattern.join(','));
    } else if (navigator.vibrate) {
      navigator.vibrate(pattern);
    }
  }

  var toastTimer = null;
  // In a plain browser the screen can sleep mid-stream (Chrome keeps it awake only on https
  // pages; the laptop serves http). The Android app keeps it on: say so, once.
  function screenTip() {
    if (window.AppBridge || !/Android/i.test(navigator.userAgent)) {
      return;
    }
    try {
      if (localStorage.getItem('deck.screenTip')) {
        return;
      }
      localStorage.setItem('deck.screenTip', '1');
    } catch (e) {
      return;
    }
    toast('Tip: the Android app keeps this screen on while you stream.', null, 'info');
  }

  // What happened, by type, with its icon (docs/design/system.md › Feedback):
  // toast(text, true) an error, toast(text, false) a success, toast(text, null, 'info').
  var TOAST_ICONS = {success: 'M5 12.5l4.5 4.5L19 7.5', error: 'M7 7l10 10 M17 7L7 17',
    warning: 'M12 6v8 M12 18v.5', info: 'M12 11v6 M12 7v.5'};
  function toast(text, bad, kind) {
    if (!text) {
      return;
    }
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
    clearTimeout(toastTimer);
    toastTimer = setTimeout(function () {
      el.className = 'toast ' + kind;
    }, kind === 'error' ? 4500 : 2200);
  }

  function showBanner(text, bad) {
    var el = $('banner');
    el.textContent = text;
    el.className = 'banner' + (bad ? ' bad' : '');
    el.hidden = false;
  }

  function hideBanner() {
    $('banner').hidden = true;
  }

  var alertKind = '';
  function showAlert(message) {
    if (message.kind === 'mic_guard') {
      alertKind = message.kind;
      $('alertText').textContent = message.text;
      $('alert').hidden = false;
      buzz([400, 200, 400, 200, 400]);
    } else {
      $('notice').textContent = message.text;
      $('notice').hidden = false;
      buzz([200]);
    }
  }

  function clearAlert(kind) {
    if (kind === 'mic_guard' && alertKind === kind) {
      $('alert').hidden = true;
      alertKind = '';
    } else if (kind !== 'mic_guard') {
      $('notice').hidden = true;
    }
  }

  // The fixed bar and the alert's buttons

  $('mic').addEventListener('click', function () {
    var sent = send({type: 'mic'});
    if (sent) {
      wait(sent, $('mic'));
    }
  });
  $('panic').addEventListener('click', function () {
    var sent = send({type: 'panic'});
    if (sent) {
      wait(sent, $('panic'));
    } else { // no link: say so at once, and the way that still works
      toast('Nothing was hidden: this phone can\'t reach your PC. On the laptop, press Ctrl+Alt+P.', true);
    }
  });
  $('undo').addEventListener('click', function () {
    var sent = send({type: 'undo'});
    if (sent) {
      wait(sent, $('undo'));
    }
  });
  $('unmuteNow').addEventListener('click', function () {
    send({type: 'mic_guard', answer: 'unmute'});
  });
  $('meantIt').addEventListener('click', function () {
    send({type: 'mic_guard', answer: 'meant_it'});
    $('alert').hidden = true;
  });

  $('codeForm').addEventListener('submit', function (event) {
    event.preventDefault();
    var code = $('code').value.replace(/\D/g, '');
    if (code.length !== 6) {
      $('pairNote').textContent = 'The code has 6 digits.';
      return;
    }
    if (socket && socket.readyState === 1) {
      socket.send(JSON.stringify({v: VERSION, type: 'pair', code: code, name: deviceName() || 'Phone'}));
    }
  });

  // The live clock ticks on the phone; nothing is sent every second.
  setInterval(function () {
    if (joined && state.live && !$('strip').hidden) {
      $('stripBig').textContent = clock(Date.now() / 1000 + clockOffset - (state.liveSince || 0));
    }
    if (joined && state.vertical && state.vertical.live && !$('vtally').hidden) {
      $('vtally').textContent = verticalWords(state.vertical);
    }
  }, 1000);

  if (window.AppBridge && window.AppBridge.changeLaptop) {
    $('changeLaptop').hidden = false;
    $('changeLaptop').addEventListener('click', function () {
      window.AppBridge.changeLaptop();
    });
  }

  // Scanned with the phone's own camera, this page opens in the browser. On Android, offer
  // the app: Chrome opens it if it's installed, and comes back here (?web=1) if not.
  var APP_PACKAGE = 'dev.projectcontrol.deck';

  function offerApp() {
    var hash = location.hash.replace(/^#/, '');
    var fromQr = /(^|&)p=/.test(hash) && /(^|&)s=/.test(hash);
    if (!fromQr || window.AppBridge || !/Android/i.test(navigator.userAgent) ||
        /(^|[?&])web=1/.test(location.search)) {
      return false;
    }
    var browser = location.protocol + '//' + location.host + '/?web=1#' + hash;
    var app = 'intent://' + location.host + '/#Intent;scheme=deckpair;package=' + APP_PACKAGE +
      ';S.pairing=' + encodeURIComponent(hash) +
      ';S.browser_fallback_url=' + encodeURIComponent(browser) + ';end';
    $('openApp').href = app;
    $('useBrowser').href = browser;
    $('useBrowser').addEventListener('click', function (event) {
      event.preventDefault();
      location.replace(browser);
    });
    loaded();
    $('appOffer').hidden = false;
    $('tally').textContent = 'Opening…';
    return true;
  }

  setBar('undo', 'undo', 'Undo');
  setBar('panic', 'shield', 'Panic');
  // A QR link opened in a tab that already shows this page only changes the "#" part, which
  // doesn't load the page again: read the new pairing and start afresh.
  window.addEventListener('hashchange', function () {
    if (/(^|&)p=/.test(location.hash.replace(/^#/, ''))) {
      location.reload();
    }
  });

  if (!offerApp()) {
    connect();
  }
}());
