/* The page the laptop shows during the tap test: it only counts along. */
(function () {
  'use strict';

  var countEl = document.getElementById('count');

  function refresh() {
    var request = new XMLHttpRequest();
    request.open('GET', '/laptop/status');
    request.onload = function () {
      var status;
      try { status = JSON.parse(request.responseText); } catch (error) { return; }
      if (status.finished) {
        countEl.textContent = 'Done: ' + status.count + ' taps measured. The results are in the terminal window.';
      } else if (status.phones > 0) {
        countEl.textContent = 'Phone connected. ' + status.count + ' of ' + status.goal + ' taps measured.';
      } else {
        countEl.textContent = 'Waiting for the phone…';
      }
    };
    request.onerror = function () {
      countEl.textContent = 'The test has ended. You can close this page.';
    };
    request.send();
  }

  refresh();
  setInterval(refresh, 1000);
}());
