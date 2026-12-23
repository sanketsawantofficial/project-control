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
    var buttons = document.querySelectorAll('.colour-switch button');
    for (var i = 0; i < buttons.length; i++) {
      buttons[i].setAttribute('aria-pressed', buttons[i].getAttribute('data-choice') === c ? 'true' : 'false');
    }
    var looks = document.querySelectorAll('.look');
    for (var k = 0; k < looks.length; k++) looks[k].querySelector('.look-word').textContent = light ? 'Use the dark look' : 'Use the light look';
  };
  apply();
  if (query && query.addEventListener) query.addEventListener('change', apply);

  // Movement: the device's own setting (Windows: Animation effects), or the visitor's choice,
  // kept like the colours. Many turn it off for speed, not because it hurts, so the home page
  // offers it back. The home page draws itself anew when it changes (home.js).
  var MOTION = 'motion';
  var less = window.matchMedia ? window.matchMedia('(prefers-reduced-motion: reduce)') : null;
  var picked = null; // storage off: for this page only
  var moving = function () {
    try { picked = localStorage.getItem(MOTION) || picked; } catch (e) { /* storage off */ }
    var on = picked === 'play' || (picked !== 'still' && !(less && less.matches));
    var before = root.getAttribute('data-motion');
    root.setAttribute('data-motion', on ? 'play' : 'still');
    var buttons = document.querySelectorAll('.motion-switch button');
    for (var i = 0; i < buttons.length; i++) buttons[i].setAttribute('aria-pressed', (buttons[i].getAttribute('data-choice') === 'play') === on ? 'true' : 'false');
    if (before && before !== (on ? 'play' : 'still')) document.dispatchEvent(new Event('motionchange'));
  };
  moving();
  if (less && less.addEventListener) less.addEventListener('change', moving);
  window.setMotion = function (choice) {
    picked = choice;
    try { localStorage.setItem(MOTION, choice); } catch (e) { /* storage off */ }
    moving();
  };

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
    var switcher = function (name, label, pairs, press) {
      var group = document.createElement('div');
      group.className = 'theme-switch ' + name;
      group.setAttribute('role', 'group');
      group.setAttribute('aria-label', label);
      pairs.forEach(function (pair) {
        var b = document.createElement('button');
        b.type = 'button';
        b.setAttribute('data-choice', pair[0]);
        b.textContent = pair[1];
        b.addEventListener('click', function () { press(pair[0]); });
        group.appendChild(b);
      });
      foot.appendChild(group);
    };
    if (foot) {
      switcher('colour-switch', 'Colours', [['system', 'System'], ['light', 'Light'], ['dark', 'Dark']], choose);
      switcher('motion-switch', 'Movement', [['play', 'Movement on'], ['still', 'Movement off']], window.setMotion);
    }
    apply();
    moving();
  });
})();
