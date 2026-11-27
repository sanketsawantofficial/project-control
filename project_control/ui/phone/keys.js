/* How a key shows a tap while the PC answers (docs/design/build-guide.md, section 5).
   Plain ES5 for Chrome 95.

     tap sent             waiting: the key's words stay as they are
     150 ms, no answer    pending: "Switching…", or what the key does ("Unmuting…")
     2 s more, no answer  failed: "Didn't work", and the page says why
     3 s later            back to what OBS last confirmed
     the answer           the wait ends: the key's words come from what OBS confirmed
                          (a `state` message), never from the tap itself
     a key with steps     "Step 2 of 4" as the laptop runs them

   The page draws; this file only decides when. It never says a key is on, on air or
   muted: only the laptop's `state` message does. The clock can be passed in, so the
   tests run it in Node with a fake one (tests/test_keys_js.py).

   Use: var waits = KeyWaits.create({draw: function (el, look, words) {…}});
        waits.start(n, el, key, state)   a tap went out as message n
        waits.step(n, 2, 4, 0)           the laptop is running step 2 of 4
        waits.answer(n, ok)              the laptop answered (false: not a key's tap)
        waits.lost()                     the link to the PC is gone
   draw's look is 'pending', 'step' or 'failed' (show the words), 'done' (answered:
   draw the key from what OBS confirmed, with a short glow) or 'rest' (the same, no glow). */
(function (root) {
  'use strict';

  var PENDING_MS = 150; // waiting -> pending
  var FAIL_MS = 2000; // pending -> failed
  var BACK_MS = 3000; // failed -> what OBS last confirmed

  // What a key says while the PC hasn't answered: what it is doing, never "Done".
  var DOING = {
    'scene': 'Switching…',
    'vertical.scene': 'Switching…',
    'mute': 'Muting…',
    'unmute': 'Unmuting…',
    'mic.all.mute': 'Muting…',
    'mic.all.unmute': 'Unmuting…',
    'hide': 'Hiding…',
    'show': 'Showing…',
    'stream.start': 'Going live…',
    'vertical.stream.start': 'Going live…',
    'stream.stop': 'Ending…',
    'vertical.stream.stop': 'Ending…',
    'record.start': 'Starting…',
    'record.stop': 'Stopping…',
    'replay.save': 'Saving…',
    'vertical.clip': 'Saving…',
    'chapter.add': 'Saving…',
    'app': 'Opening…',
    'website': 'Opening…',
    'folder': 'Opening…',
    'file': 'Opening…',
    'sound': 'Playing…',
    'sound.stop': 'Stopping…'
  };

  function doingWords(key, state) {
    if (!key) {
      return 'Switching…';
    }
    if (key.kind === 'mute.toggle' && state && key.source && key.source === state.micName &&
        (state.mic === 'muted' || state.mic === 'on')) {
      return state.mic === 'muted' ? 'Unmuting…' : 'Muting…'; // OBS said which it is now
    }
    return DOING[key.kind] || 'Switching…';
  }

  function create(options) {
    var draw = options.draw;
    var noAnswer = options.noAnswer || function () {};
    var later = options.later || function (fn, ms) { return setTimeout(fn, ms); };
    var cancel = options.cancel || function (id) { clearTimeout(id); };
    var waits = {}; // message number -> {el, key, look, words, timer}

    function stop(wait) {
      if (wait.timer !== null) {
        cancel(wait.timer);
        wait.timer = null;
      }
    }

    function after(n, wait, ms, next) {
      stop(wait);
      wait.timer = later(function () {
        wait.timer = null;
        if (waits[n] === wait) {
          next(n, wait);
        }
      }, ms);
    }

    function show(wait, look, words) {
      wait.look = look;
      draw(wait.el, look, words);
    }

    function pending(n, wait) {
      show(wait, 'pending', wait.words);
      after(n, wait, FAIL_MS, timedOut);
    }

    function timedOut(n, wait) {
      failed(n, wait);
      noAnswer(wait.el, wait.key);
    }

    function failed(n, wait) {
      show(wait, 'failed', 'Didn\'t work');
      after(n, wait, BACK_MS, function () {
        end(n, wait, 'rest');
      });
    }

    function end(n, wait, look) {
      stop(wait);
      delete waits[n];
      draw(wait.el, look, '');
    }

    // A second tap on a key that still waits takes over: the first one's timers stop.
    // Returns true if the key was already showing words (so it goes on showing them).
    function forget(el) {
      var showing = false;
      Object.keys(waits).forEach(function (n) {
        if (waits[n].el === el) {
          showing = showing || waits[n].look !== 'waiting';
          stop(waits[n]);
          delete waits[n];
        }
      });
      return showing;
    }

    return {
      start: function (n, el, key, state) {
        var again = forget(el);
        var wait = {el: el, key: key, look: 'waiting', words: doingWords(key, state), timer: null};
        waits[n] = wait;
        if (again) {
          pending(n, wait); // it already said what it's doing: no flicker back
        } else {
          after(n, wait, PENDING_MS, pending);
        }
      },

      // A key with steps: which one is running. A step that waits (seconds) isn't late.
      step: function (n, number, of, seconds) {
        var wait = waits[n];
        if (!wait) {
          return false;
        }
        show(wait, 'step', 'Step ' + number + ' of ' + of + (seconds ? ' · waiting' : ''));
        after(n, wait, (seconds || 0) * 1000 + PENDING_MS + FAIL_MS, timedOut);
        return true;
      },

      // The laptop's answer. ok: the key shows what OBS confirmed. Not ok: "Didn't work"
      // for 3 s, while the page says why. A late "ok" after "Didn't work" is believed.
      answer: function (n, ok) {
        var wait = waits[n];
        if (!wait) {
          return false;
        }
        if (ok) {
          end(n, wait, 'done');
        } else if (wait.look !== 'failed') {
          failed(n, wait);
        }
        return true;
      },

      // The link to the PC is gone: nothing will answer these taps. The page draws every
      // key as waiting for the PC; returns how many taps were left without an answer.
      lost: function () {
        var count = 0;
        Object.keys(waits).forEach(function (n) {
          stop(waits[n]);
          delete waits[n];
          count += 1;
        });
        return count;
      },

      // What a key shows now: '' when nothing is waiting on it, or while its words still
      // stand ('waiting'); else 'pending', 'step' or 'failed', whose words the page keeps.
      showing: function (el) {
        var found = '';
        Object.keys(waits).forEach(function (n) {
          if (waits[n].el === el && waits[n].look !== 'waiting') {
            found = waits[n].look;
          }
        });
        return found;
      }
    };
  }

  var api = {
    PENDING_MS: PENDING_MS,
    FAIL_MS: FAIL_MS,
    BACK_MS: BACK_MS,
    doingWords: doingWords,
    create: create
  };
  root.KeyWaits = api;
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = api;
  }
}(this));
