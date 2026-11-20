/* Signs the phone's messages with the secret from pairing (HMAC-SHA256).

   A page opened over plain http:// on the home network gets no crypto.subtle from
   Chrome, so SHA-256 is written out here. Plain ES5 plus TextEncoder, for Chrome 95.
   The laptop checks the same signature in project_control/protocol.py.

   Use: PhoneSign.seal(secret, {v: 1, type: 'press', n: 41, c: challenge, key: 'main.4'})
   returns the text to send over the WebSocket. */
(function (root) {
  'use strict';

  var K = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2
  ];
  var START = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19
  ];

  function rotr(x, n) {
    return (x >>> n) | (x << (32 - n));
  }

  function sha256(bytes) {
    var len = bytes.length;
    var padded = new Uint8Array(((len + 9 + 63) >> 6) << 6);
    padded.set(bytes);
    padded[len] = 0x80;
    var end = padded.length;
    var bitsHigh = Math.floor(len / 0x20000000);
    var bitsLow = (len << 3) >>> 0;
    padded[end - 8] = bitsHigh >>> 24;
    padded[end - 7] = bitsHigh >>> 16;
    padded[end - 6] = bitsHigh >>> 8;
    padded[end - 5] = bitsHigh;
    padded[end - 4] = bitsLow >>> 24;
    padded[end - 3] = bitsLow >>> 16;
    padded[end - 2] = bitsLow >>> 8;
    padded[end - 1] = bitsLow;

    var h = START.slice();
    var w = new Array(64);
    for (var block = 0; block < end; block += 64) {
      var t;
      for (t = 0; t < 16; t++) {
        var i = block + t * 4;
        w[t] = (padded[i] << 24) | (padded[i + 1] << 16) | (padded[i + 2] << 8) | padded[i + 3];
      }
      for (t = 16; t < 64; t++) {
        var s0 = rotr(w[t - 15], 7) ^ rotr(w[t - 15], 18) ^ (w[t - 15] >>> 3);
        var s1 = rotr(w[t - 2], 17) ^ rotr(w[t - 2], 19) ^ (w[t - 2] >>> 10);
        w[t] = (w[t - 16] + s0 + w[t - 7] + s1) | 0;
      }
      var a = h[0], b = h[1], c = h[2], d = h[3], e = h[4], f = h[5], g = h[6], k = h[7];
      for (t = 0; t < 64; t++) {
        var t1 = (k + (rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25)) + ((e & f) ^ (~e & g)) + K[t] + w[t]) | 0;
        var t2 = ((rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22)) + ((a & b) ^ (a & c) ^ (b & c))) | 0;
        k = g;
        g = f;
        f = e;
        e = (d + t1) | 0;
        d = c;
        c = b;
        b = a;
        a = (t1 + t2) | 0;
      }
      h[0] = (h[0] + a) | 0;
      h[1] = (h[1] + b) | 0;
      h[2] = (h[2] + c) | 0;
      h[3] = (h[3] + d) | 0;
      h[4] = (h[4] + e) | 0;
      h[5] = (h[5] + f) | 0;
      h[6] = (h[6] + g) | 0;
      h[7] = (h[7] + k) | 0;
    }
    var out = new Uint8Array(32);
    for (var j = 0; j < 8; j++) {
      out[j * 4] = h[j] >>> 24;
      out[j * 4 + 1] = h[j] >>> 16;
      out[j * 4 + 2] = h[j] >>> 8;
      out[j * 4 + 3] = h[j];
    }
    return out;
  }

  function hmac(key, data) {
    if (key.length > 64) {
      key = sha256(key);
    }
    var inner = new Uint8Array(64 + data.length);
    var outer = new Uint8Array(64 + 32);
    for (var i = 0; i < 64; i++) {
      var byte = i < key.length ? key[i] : 0;
      inner[i] = byte ^ 0x36;
      outer[i] = byte ^ 0x5c;
    }
    inner.set(data, 64);
    outer.set(sha256(inner), 64);
    return sha256(outer);
  }

  function utf8(text) {
    return new TextEncoder().encode(text);
  }

  function toBase64Url(bytes) {
    var binary = '';
    for (var i = 0; i < bytes.length; i++) {
      binary += String.fromCharCode(bytes[i]);
    }
    return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
  }

  function fromBase64Url(text) {
    var plain = text.replace(/-/g, '+').replace(/_/g, '/');
    while (plain.length % 4) {
      plain += '=';
    }
    var binary = atob(plain);
    var bytes = new Uint8Array(binary.length);
    for (var i = 0; i < binary.length; i++) {
      bytes[i] = binary.charCodeAt(i);
    }
    return bytes;
  }

  // secret: the base64url text from pairing. Returns the signature as base64url.
  function sign(secret, text) {
    return toBase64Url(hmac(fromBase64Url(secret), utf8(text)));
  }

  // The message travels as text inside the envelope, so the laptop checks exactly
  // the characters that were signed, with no reordering of keys on either side.
  function seal(secret, message) {
    var text = JSON.stringify(message);
    return JSON.stringify({m: text, sig: sign(secret, text)});
  }

  var api = {
    seal: seal,
    sign: sign,
    sha256Hex: function (text) {
      var bytes = sha256(utf8(text));
      var hex = '';
      for (var i = 0; i < bytes.length; i++) {
        hex += (bytes[i] < 16 ? '0' : '') + bytes[i].toString(16);
      }
      return hex;
    }
  };
  root.PhoneSign = api;
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = api;
  }
}(this));
