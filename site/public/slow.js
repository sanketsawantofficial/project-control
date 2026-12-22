// The home page's first script: a slow or data-saving connection gets the light version by
// itself, unless "Full site" was chosen there (it links to #full). A file, not a script in
// the page: the site's security header (netlify.toml) blocks those.
(function () {
  try {
    if (location.hash === '#full') { localStorage.setItem('kc-full', '1'); }
    var net = navigator.connection;
    var slow = net && (net.saveData || /(^|-)2g$/.test(net.effectiveType || ''));
    if (slow && !localStorage.getItem('kc-full') && location.hash !== '#full') { location.replace('lite.html'); }
  } catch (e) {}
})();
