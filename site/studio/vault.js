/* The owner area: fetch the encrypted bundle, decrypt it with the passphrase in this
   browser (WebCrypto: PBKDF2-SHA256, then AES-256-GCM), and show its pages. The
   passphrase never leaves this page; "Remember" keeps only the derived key, on this
   device. */
(function () {
  'use strict';

  var STORE = 'studio-key:' + location.pathname;
  var pages = [];
  var sealed = null;

  function $(id) { return document.getElementById(id); }

  function bytes(b64) {
    var bin = atob(b64);
    var out = new Uint8Array(bin.length);
    for (var i = 0; i < bin.length; i++) { out[i] = bin.charCodeAt(i); }
    return out;
  }

  function b64(buffer) {
    var view = new Uint8Array(buffer);
    var bin = '';
    for (var i = 0; i < view.length; i++) { bin += String.fromCharCode(view[i]); }
    return btoa(bin);
  }

  function load() {
    if (sealed) { return Promise.resolve(sealed); }
    return fetch('vault.json', {cache: 'no-store'}).then(function (r) {
      if (!r.ok) { throw new Error('missing'); }
      return r.json();
    }).then(function (data) { sealed = data; return data; });
  }

  function keyFrom(passphrase, data) {
    var enc = new TextEncoder();
    return crypto.subtle.importKey('raw', enc.encode(passphrase), 'PBKDF2', false, ['deriveKey'])
      .then(function (base) {
        return crypto.subtle.deriveKey(
          {name: 'PBKDF2', hash: 'SHA-256', salt: bytes(data.salt), iterations: data.iterations},
          base, {name: 'AES-GCM', length: 256}, true, ['decrypt']);
      });
  }

  function open(key, data) {
    return crypto.subtle.decrypt({name: 'AES-GCM', iv: bytes(data.nonce)}, key, bytes(data.data))
      .then(function (plain) { return JSON.parse(new TextDecoder().decode(plain)); });
  }

  function show(bundle) {
    pages = bundle.pages;
    $('built').textContent = 'Built ' + bundle.built;
    $('lock').hidden = true;
    $('studio').hidden = false;
    buildNav('');
    go();
  }

  function buildNav(filter) {
    var nav = $('nav');
    nav.textContent = '';
    var lower = filter.toLowerCase();
    var group = '';
    pages.forEach(function (page) {
      if (lower && page.title.toLowerCase().indexOf(lower) < 0 &&
          page.html.toLowerCase().indexOf(lower) < 0) { return; }
      if (page.group !== group) {
        group = page.group;
        var head = document.createElement('p');
        head.className = 'group';
        head.textContent = group;
        nav.appendChild(head);
      }
      var link = document.createElement('a');
      link.href = '#' + page.id;
      link.textContent = page.title;
      link.setAttribute('data-id', page.id);
      nav.appendChild(link);
    });
  }

  function go() {
    var id = (location.hash || '#dashboard').slice(1);
    var page = pages.filter(function (p) { return p.id === id; })[0] || pages[0];
    $('doc').innerHTML = page.html; // our own build output, encrypted at build time
    var links = $('nav').querySelectorAll('a');
    for (var i = 0; i < links.length; i++) {
      links[i].classList.toggle('on', links[i].getAttribute('data-id') === page.id);
    }
    document.title = page.title + ' · Studio';
    $('doc').scrollTop = 0;
    window.scrollTo(0, 0);
  }

  $('lockForm').addEventListener('submit', function (event) {
    event.preventDefault();
    var pass = $('pass').value;
    $('openBtn').disabled = true;
    $('lockNote').textContent = 'Opening…';
    var keyHolder = null;
    load().then(function (data) {
      return keyFrom(pass, data).then(function (key) {
        keyHolder = key;
        return open(key, data);
      });
    }).then(function (bundle) {
      if ($('remember').checked && keyHolder) {
        crypto.subtle.exportKey('raw', keyHolder).then(function (raw) {
          try { localStorage.setItem(STORE, b64(raw)); } catch (e) {}
        });
      }
      $('pass').value = '';
      show(bundle);
    }).catch(function (error) {
      $('lockNote').textContent = error && error.message === 'missing' ?
        'Nothing here yet.' : 'That passphrase didn’t open it.';
    }).then(function () { $('openBtn').disabled = false; });
  });

  $('lockAgain').addEventListener('click', function () {
    try { localStorage.removeItem(STORE); } catch (e) {}
    pages = [];
    $('doc').textContent = '';
    $('studio').hidden = true;
    $('lock').hidden = false;
  });

  $('search').addEventListener('input', function () { buildNav($('search').value); });
  window.addEventListener('hashchange', function () { if (pages.length) { go(); } });

  // A key remembered on this device opens it without typing.
  var remembered = null;
  try { remembered = localStorage.getItem(STORE); } catch (e) {}
  if (remembered) {
    load().then(function (data) {
      return crypto.subtle.importKey('raw', bytes(remembered), 'AES-GCM', false, ['decrypt'])
        .then(function (key) { return open(key, data); });
    }).then(show).catch(function () {
      try { localStorage.removeItem(STORE); } catch (e) {}
    });
  }
}());
