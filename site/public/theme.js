/* Light or dark (plan 4.20): the browser's own setting, or the visitor's choice, kept on
   this device only (localStorage, never sent anywhere). Loaded in the head so the page
   never flashes the wrong colours. Without this file the device's own setting holds. */
(function () {
  'use strict';
  var KEY = 'theme';
  var root = document.documentElement;
  var query = window.matchMedia ? window.matchMedia('(prefers-color-scheme: light)') : null;
  var chosen = function () {
    try { var c = localStorage.getItem(KEY); return c === 'light' || c === 'dark' ? c : 'system'; } catch (e) { return 'system'; }
  };
  var apply = function () {
    var c = chosen();
    var light = c === 'light' || (c === 'system' && query && query.matches);
    root.setAttribute('data-theme', light ? 'light' : 'dark');
    var buttons = document.querySelectorAll('.theme-switch button');
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].setAttribute('aria-pressed', buttons[i].getAttribute('data-choice') === c ? 'true' : 'false');
    }
    var looks = document.querySelectorAll('.look');
    for (var k = 0; k < looks.length; k++) looks[k].querySelector('.look-word').textContent = light ? 'Use the dark look' : 'Use the light look';
  };
  apply();
  if (query && query.addEventListener) query.addEventListener('change', apply);

  // Festive touches (plan 4.34): Christmas lights, snow and a hat from 1 December to
  // 6 January, by this device's date (the same dates as the apps, pc/core/src/season.rs).
  // Decorations only; without this file the page stays plain.
  var today = new Date();
  var month = today.getMonth() + 1, day = today.getDate();
  if ((month === 12 && day >= 1) || (month === 1 && day <= 6)) root.setAttribute('data-season', 'festive');

  var choose = function (choice) {
    try {
      if (choice === 'system') localStorage.removeItem(KEY); else localStorage.setItem(KEY, choice);
    } catch (e) { /* storage off: this page only */ root.setAttribute('data-theme', choice === 'light' ? 'light' : 'dark'); return; }
    apply();
  };

  // The button in the bar at the top turns light to dark and back; the switch in the footer
  // has all three choices, the one in use pressed
  document.addEventListener('DOMContentLoaded', function () {
    var looks = document.querySelectorAll('.look');
    for (var i = 0; i < looks.length; i++) {
      looks[i].hidden = false;
      looks[i].addEventListener('click', function () { choose(root.getAttribute('data-theme') === 'dark' ? 'light' : 'dark'); });
    }
    var foot = document.querySelector('.foot');
    if (foot) {
      var group = document.createElement('div');
      group.className = 'theme-switch';
      group.setAttribute('role', 'group');
      group.setAttribute('aria-label', 'Colours');
      [['system', 'System'], ['light', 'Light'], ['dark', 'Dark']].forEach(function (pair) {
        var b = document.createElement('button');
        b.type = 'button';
        b.setAttribute('data-choice', pair[0]);
        b.textContent = pair[1];
        b.addEventListener('click', function () { choose(pair[0]); });
        group.appendChild(b);
      });
      foot.appendChild(group);
    }
    apply();
  });
})();
