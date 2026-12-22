/* Makes the website open without a connection. Always the network first, so a new version
   shows at once; the saved copy is only for when there's no connection. Downloads and the
   version check are never stored. No tracking of any kind.
   scripts/offline.mjs fills in the three lines below when the site is built: the build's own
   number, so every release starts a fresh copy and removes the old one, the few files every
   visitor keeps, and the rest, kept once the website is installed as an app. */
'use strict';
var BUILD = 'dev';
var FIRST = ['/index.html', '/offline.html'];
var REST = [];

var STORE = 'site-' + BUILD;
var ALL = '/kept-whole'; // a mark in the copy, not a page: this device keeps every file

/* Fresh from the server, past the browser's own cache. A page that was redirected is made
   plain again: browsers refuse a redirected answer when a page is opened. */
function save(cache, path) {
  return fetch(new Request(path, { cache: 'reload' })).then(function (answer) {
    if (answer.status !== 200) { throw new Error(path + ': ' + answer.status); }
    if (!answer.redirected) { return cache.put(path, answer); }
    return answer.blob().then(function (body) {
      return cache.put(path, new Response(body, { headers: answer.headers }));
    });
  });
}

function saveMissing(cache, paths) {
  return Promise.all(paths.map(function (path) {
    return cache.match(path).then(function (hit) { return hit ? undefined : save(cache, path); });
  }));
}

function keptWhole() {
  return caches.match(ALL).then(function (mark) { return !!mark; });
}

/* An installed website gets the whole new copy before the old one goes; if the connection
   drops half-way the old copy stays, and the browser tries again on a later visit. */
self.addEventListener('install', function (event) {
  event.waitUntil(Promise.all([caches.open(STORE), keptWhole()]).then(function (both) {
    var cache = both[0], whole = both[1];
    return saveMissing(cache, whole ? FIRST.concat(REST) : FIRST).then(function () {
      return whole ? cache.put(ALL, new Response('')) : undefined;
    });
  }).then(function () { return self.skipWaiting(); }));
});

self.addEventListener('activate', function (event) {
  event.waitUntil(caches.keys().then(function (names) {
    return Promise.all(names.filter(function (name) { return name !== STORE; }).map(function (name) {
      return caches.delete(name);
    }));
  }).then(function () { return self.clients.claim(); }));
});

/* The installed website asks for every page and picture (offline.js) */
self.addEventListener('message', function (event) {
  if (!event.data || event.data.keep !== 'all') { return; }
  event.waitUntil(caches.open(STORE).then(function (cache) {
    return cache.put(ALL, new Response('')).then(function () { return saveMissing(cache, REST); });
  }).then(function () {
    if (event.source) { event.source.postMessage({ kept: 'all' }); }
  }, function () { /* the connection went: the next start asks again */ }));
});

/* The same page has more than one address: /, /index.html, /guide and /guide.html */
function addresses(path) {
  if (/\/$/.test(path)) { return [path + 'index.html']; }
  if (/\.[a-z0-9]+$/i.test(path)) { return [path]; }
  return [path + '.html', path + '/index.html'];
}

function savedCopy(request, path) {
  return caches.open(STORE).then(function (cache) {
    var tries = addresses(path);
    if (request.mode === 'navigate') { tries.push('/offline.html'); }
    return tries.reduce(function (found, next) {
      return found.then(function (hit) { return hit || cache.match(next); });
    }, Promise.resolve(undefined));
  }).then(function (hit) { return hit || Response.error(); });
}

self.addEventListener('fetch', function (event) {
  var url = new URL(event.request.url);
  if (event.request.method !== 'GET' || url.origin !== self.location.origin ||
      url.pathname.indexOf('/downloads/') === 0 || url.pathname === '/version.json') {
    return;
  }
  event.respondWith(fetch(event.request).then(function (answer) {
    if (answer.status === 200 && !answer.redirected) {
      var copy = answer.clone();
      event.waitUntil(caches.open(STORE).then(function (cache) {
        return cache.put(addresses(url.pathname)[0], copy);
      }).catch(function () { /* no room on this device: the page still opens */ }));
    }
    return answer;
  }, function () { return savedCopy(event.request, url.pathname); }));
});
