/* Small touches, no tracking: the visitor's device first, "updated N minutes ago",
   and the laptop app tabs. Everything works without this file too. */
(function () {
  'use strict';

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
      shots[i].className = 'shot' + (i === index ? ' on' : '');
    }
  }
  for (var t = 0; t < tabs.length; t++) {
    tabs[t].addEventListener('click', (function (index) {
      return function () { show(index); };
    }(t)));
  }
}());
