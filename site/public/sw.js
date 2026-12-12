/* Makes the website installable and readable offline. Always the network first, so a
   new build shows at once; the copy is only for when there's no connection. Downloads
   and the owner's private area are never stored. No tracking of any kind. */
'use strict';
var STORE = 'krez-site-v1';

self.addEventListener('install', function (event) {
  event.waitUntil(caches.open(STORE).then(function (cache) {
    return cache.addAll(['./', 'index.html', 'site.css', 'site.js', 'theme.js', 'design.css', 'logo.svg', 'icon-192.png']);
  }).then(function () { return self.skipWaiting(); }));
});

self.addEventListener('activate', function (event) {
  event.waitUntil(caches.keys().then(function (names) {
    return Promise.all(names.filter(function (n) { return n !== STORE; }).map(function (n) {
      return caches.delete(n);
    }));
  }).then(function () { return self.clients.claim(); }));
});

self.addEventListener('fetch', function (event) {
  var url = new URL(event.request.url);
  if (event.request.method !== 'GET' || url.origin !== location.origin ||
      url.pathname.indexOf('/downloads/') === 0 || url.pathname.indexOf('/s/') === 0) {
    return;
  }
  event.respondWith(fetch(event.request).then(function (response) {
    if (response.ok) {
      var copy = response.clone();
      caches.open(STORE).then(function (cache) { cache.put(event.request, copy); });
    }
    return response;
  }).catch(function () {
    return caches.match(event.request).then(function (hit) {
      return hit || caches.match('index.html');
    });
  }));
});
