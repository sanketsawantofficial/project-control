/* The panel inside OBS (Docks › Custom Browser Docks). Laptop only.
   Shows what OBS confirmed, with Panic and Undo. Asks the app once a second;
   everything stays on this laptop. */
(function () {
  'use strict';

  var token = (location.search.match(/[?&]t=([^&]+)/) || [])[1] || '';

  function $(id) {
    return document.getElementById(id);
  }

  function show(state) {
    var tally = $('dockTally');
    if (state.obs !== 'connected') {
      tally.className = 'tally off';
      tally.textContent = 'OBS link: ' + (state.text || 'closed');
      $('dockScene').textContent = '';
      $('dockMic').textContent = '';
    } else {
      tally.className = 'tally' + (state.live ? ' live' : ' off');
      tally.textContent = (state.practice ? 'PRACTICE · ' : '') + (state.live ? 'Live' : 'Off air');
      $('dockScene').textContent = 'Showing: ' + (state.scene || '');
      $('dockMic').textContent = state.mic === 'muted' ? 'Mic muted' :
        (state.mic === 'on' ? 'Mic on' : 'No mic found');
      $('dockMic').className = state.mic === 'muted' ? 'bad' : '';
    }
    var alerts = state.alerts || [];
    $('dockAlert').hidden = alerts.length === 0;
    $('dockAlert').textContent = alerts.map(function (a) { return a.text; }).join(' · ');
    $('dockUndo').disabled = !state.canUndo;
    $('dockNote').textContent = 'Phones connected: ' + state.phones;
  }

  function poll() {
    fetch('/dock/state?t=' + token, {cache: 'no-store'})
      .then(function (r) { return r.ok ? r.json() : Promise.reject(r.status); })
      .then(show)
      .catch(function () {
        $('dockTally').className = 'tally off';
        $('dockTally').textContent = 'The app isn’t running';
      });
  }

  function act(what) {
    fetch('/dock/do', {
      method: 'POST',
      headers: {'Content-Type': 'application/json'},
      body: JSON.stringify({t: token, what: what})
    })
      .then(function (r) { return r.json(); })
      .then(function (answer) {
        $('dockNote').textContent = answer.text;
        poll();
      })
      .catch(function () {
        $('dockNote').textContent = 'The app didn’t answer.';
      });
  }

  $('dockPanic').addEventListener('click', function () { act('panic'); });
  $('dockUndo').addEventListener('click', function () { act('undo'); });
  poll();
  setInterval(poll, 1000);
}());
