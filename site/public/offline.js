/* The website as an app: opens without a connection (sw.js), an Install button where the
   browser can do it, a line while offline, and never an old page or an old download link
   once there's a connection. No tracking. Everything works without this file too. */
(function () {
  'use strict';
  var root = document.currentScript.src.replace(/offline\.js.*$/, '');
  var meta = document.querySelector('meta[name="site-version"]');
  var mine = meta ? meta.getAttribute('content') : '';
  var worker = 'serviceWorker' in navigator && window.isSecureContext ? navigator.serviceWorker : null;
  var asApp = navigator.standalone === true ||
    !!(window.matchMedia && window.matchMedia('(display-mode: standalone)').matches);

  // Every page and picture, once the website is installed: a visit alone keeps only the
  // home page and what was opened
  var keepAll = function () {
    if (!worker) return;
    worker.ready.then(function (at) { if (at.active) at.active.postMessage({ keep: 'all' }); });
  };
  if (worker) {
    worker.register(root + 'sw.js').catch(function () { /* fine without */ });
    if (asApp) keepAll();
  }

  // Offline: one line at the foot of the window
  var line = null;
  var sayOffline = function (offline) {
    if (document.body.hasAttribute('data-offline-page')) return;
    if (!line) {
      if (!offline) return;
      line = document.createElement('p');
      line.className = 'offline-line';
      line.setAttribute('role', 'status');
      document.body.appendChild(line);
    }
    line.hidden = !offline;
    line.textContent = offline ? "You're offline. Saved pages still open; downloads need a connection." : '';
  };

  // A page from the saved copy, or one left open for days, may be older than the site: its
  // download links would go nowhere. Asked at the start, on coming back to the page and on
  // reconnecting; a newer version loads the page again, once for each version.
  var again = function (key, value) {
    try {
      if (sessionStorage.getItem(key) === value) return;
      sessionStorage.setItem(key, value);
    } catch (e) { return; } // no way to know it was tried: leave the page alone
    location.reload();
  };
  var asked = 0;
  var check = function () {
    asked = Date.now();
    fetch(root + 'version.json', { cache: 'no-store' }).then(function (answer) {
      sayOffline(false);
      return answer.ok ? answer.json() : {};
    }, function () { sayOffline(true); return {}; }).then(function (now) {
      if (!now.version) return;
      // The page for "not saved", with a connection again: the real one, tried once a minute
      if (document.body.hasAttribute('data-offline-page')) again('tried-at', String(Math.floor(asked / 60000)));
      else if (mine && now.version !== mine) again('loaded-for', now.version);
    }).catch(function () { /* not our answer, such as a Wi-Fi sign-in page */ });
  };
  if (worker && worker.controller) check();
  window.addEventListener('online', check);
  window.addEventListener('offline', function () { sayOffline(true); });
  window.addEventListener('pageshow', function (event) { if (event.persisted) check(); });
  document.addEventListener('visibilitychange', function () {
    if (!document.hidden && Date.now() - asked > 60000) check();
  });

  // Install: the browser says when it can (Chrome, Edge, Android). Safari on an iPhone or
  // iPad has no such message, so there the button shows the two taps.
  var foot = document.querySelector('.foot');
  if (!foot || asApp) return;
  var box = document.createElement('div');
  box.className = 'install-site';
  box.hidden = true;
  var button = document.createElement('button');
  button.type = 'button';
  button.textContent = 'Install this website';
  var words = document.createElement('p');
  words.setAttribute('role', 'status');
  words.textContent = 'The guide and docs then open offline.';
  box.appendChild(button);
  box.appendChild(words);
  foot.appendChild(box);

  var offer = null;
  window.addEventListener('beforeinstallprompt', function (event) {
    offer = event; // not stopped: the browser's own install button stays too
    button.hidden = false;
    box.hidden = false;
  });
  button.addEventListener('click', function () {
    if (!offer) {
      words.textContent = 'In Safari, tap Share, then Add to Home Screen.';
      return;
    }
    offer.prompt();
    offer = null;
    // An offer works once. Chrome sends a new one if the answer was no
    button.hidden = true;
    box.hidden = true;
  });
  window.addEventListener('appinstalled', function () {
    button.hidden = true;
    box.hidden = false;
    words.textContent = 'Installed. Saving the pages for offline…';
    if (worker) {
      worker.addEventListener('message', function (event) {
        if (event.data && event.data.kept === 'all') words.textContent = 'Installed. The whole site now opens offline.';
      });
    }
    keepAll();
  });
  var ua = navigator.userAgent;
  if (/iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && navigator.maxTouchPoints > 1)) box.hidden = false;
})();
