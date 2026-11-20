/* Puts the download for the visitor's own device first. Nothing else; no tracking. */
(function () {
  if (/Android/i.test(navigator.userAgent)) {
    document.documentElement.className += ' on-android';
  }
}());
