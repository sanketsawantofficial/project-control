/* The phone page in other languages (Look › Language). English is written in the page
   itself; here are the same words in Hindi. Words on the page are swapped as they appear,
   so app.js stays in English. Chat, key names and scene names are the person's own words
   and are never changed. Plain ES5 for Chrome 95. */
(function () {
  'use strict';

  var WORDS = {
    hi: {
      // The bar and keys
      'Mic': 'माइक',
      'Mic on': 'माइक चालू',
      'Mic muted': 'माइक बंद',
      'No mic': 'माइक नहीं',
      'Undo': 'वापस',
      'Panic': 'पैनिक',
      'Showing': 'दिख रहा है',
      'On air': 'ऑन एयर',
      'On': 'चालू',
      'Off': 'बंद',
      'Muted': 'म्यूट',
      'Off air': 'ऑफ़ एयर',
      'In use': 'चल रहा है',
      'Hold': 'दबाए रखें',
      'Hold to use': 'दबाए रखें',
      'Hold to end': 'खत्म करने को दबाए रखें',
      'Keep holding…': 'दबाए रखें…',
      'Hold this key down to use it': 'इस्तेमाल के लिए यह बटन दबाए रखें',
      'Keep your finger on the key until the bar fills': 'पट्टी भरने तक उंगली बटन पर रखें',
      'Back': 'वापस',
      'Stop': 'रोकें',
      'All sounds': 'सभी आवाज़ें',
      'Silent': 'शांत',
      'Go live': 'लाइव जाएं',
      'Go live anyway': 'फिर भी लाइव जाएं',
      'Going live…': 'लाइव जा रहे हैं…',
      'Ending…': 'खत्म हो रहा है…',
      'Reconnecting stream…': 'स्ट्रीम फिर से जुड़ रही है…',
      'Vertical live': 'वर्टिकल लाइव',
      'Vertical off air': 'वर्टिकल ऑफ़ एयर',
      'No keys on this page yet. Add them in the app on your laptop.': 'इस पेज पर अभी कोई बटन नहीं। लैपटॉप के ऐप में जोड़ें।',
      // Pages
      'Sounds': 'आवाज़ें',
      'Chat': 'चैट',
      'Keys': 'बटन',
      'Everything': 'सब कुछ',
      'All': 'सब',
      'Pages': 'पेज',
      'Deck': 'डेक',
      'Your decks': 'आपके डेक',
      // Connection
      'Connecting…': 'जुड़ रहा है…',
      'Connected': 'जुड़ गया',
      'OBS is closed': 'OBS बंद है',
      'Lost the laptop': 'लैपटॉप से संपर्क टूटा',
      'Lost the laptop. Reconnecting…': 'लैपटॉप से संपर्क टूटा। फिर से जुड़ रहा है…',
      'Still trying…': 'कोशिश जारी है…',
      'Waiting for PC': 'PC का इंतज़ार',
      // The live strip and Levels
      'Live': 'लाइव',
      'Reconnecting': 'फिर से जुड़ रहा है',
      'Your stream': 'आपकी स्ट्रीम',
      'Your stream carries on': 'आपकी स्ट्रीम चलती रहेगी',
      'Keys wait until your PC answers': 'PC के जवाब तक बटन रुके हैं',
      'Rec': 'रिकॉर्डिंग',
      'Levels': 'आवाज़ के स्तर',
      'Desktop': 'डेस्कटॉप',
      'Mute mic': 'माइक म्यूट करें',
      'Unmute mic': 'माइक अनम्यूट करें',
      'Mute desktop audio': 'डेस्कटॉप आवाज़ म्यूट करें',
      'Unmute desktop audio': 'डेस्कटॉप आवाज़ अनम्यूट करें',
      'Mic volume': 'माइक वॉल्यूम',
      'Desktop volume': 'डेस्कटॉप वॉल्यूम',
      "Nothing was hidden: this phone can't reach your PC. On the laptop, press Ctrl+Alt+P.": 'कुछ नहीं छिपा: यह फ़ोन आपके PC तक नहीं पहुंच रहा। लैपटॉप पर Ctrl+Alt+P दबाएं।',
      "Didn't work": 'नहीं हुआ',
      'Switching…': 'बदल रहा है…',
      'Muting…': 'म्यूट हो रहा है…',
      'Unmuting…': 'अनम्यूट हो रहा है…',
      'Hiding…': 'छिप रहा है…',
      'Showing…': 'दिख रहा है…',
      'Starting…': 'शुरू हो रहा है…',
      'Stopping…': 'रुक रहा है…',
      'Saving…': 'सेव हो रहा है…',
      'Opening…': 'खुल रहा है…',
      'Playing…': 'चल रहा है…',
      "OBS didn't answer in time. Check OBS on your laptop.": 'OBS ने समय पर जवाब नहीं दिया। लैपटॉप पर OBS देखें।',
      "The laptop didn't answer in time.": 'लैपटॉप ने समय पर जवाब नहीं दिया।',
      'Not paired': 'जोड़ा नहीं गया',
      'Paired.': 'जुड़ गया।',
      'Pair this phone': 'यह फ़ोन जोड़ें',
      'Pair': 'जोड़ें',
      'Show QR code': 'QR कोड दिखाएं',
      'Use a 6-digit code': '6 अंकों का कोड इस्तेमाल करें',
      '6-digit code': '6 अंकों का कोड',
      'The code has 6 digits.': 'कोड में 6 अंक होते हैं।',
      "Scan it with this phone's camera. That's all.": 'इस फ़ोन के कैमरे से स्कैन करें। बस इतना ही।',
      'Wrong laptop? Change it': 'गलत लैपटॉप? बदलें',
      'Practice mode.': 'अभ्यास मोड।',
      // Mic Guard and the check
      'Unmute now': 'अभी अनम्यूट करें',
      'I meant it': 'जानबूझकर किया',
      'Before you go live': 'लाइव जाने से पहले',
      'All set. Nothing to fix.': 'सब तैयार। कुछ ठीक नहीं करना।',
      'Fix': 'ठीक करें',
      "Replay buffer is off, so clips won't save. Start it in OBS's Controls panel.": 'रीप्ले बफ़र बंद है, क्लिप सेव नहीं होंगी। OBS के Controls पैनल में चालू करें।',
      // Chat
      'Live chat': 'लाइव चैट',
      'Open in YouTube': 'YouTube में खोलें',
      'New messages ↓': 'नए संदेश ↓',
      'No messages yet. They show here as they come.': 'अभी कोई संदेश नहीं। आते ही यहां दिखेंगे।',
      'Connecting to Twitch…': 'Twitch से जुड़ रहा है…',
      'Twitch: reconnecting…': 'Twitch: फिर से जुड़ रहा है…',
      'Connecting to YouTube…': 'YouTube से जुड़ रहा है…',
      'YouTube: live': 'YouTube: लाइव',
      'YouTube: not live yet': 'YouTube: अभी लाइव नहीं',
      'YouTube: reconnecting…': 'YouTube: फिर से जुड़ रहा है…',
      'YouTube: stream ended': 'YouTube: स्ट्रीम खत्म',
      'Connecting to Kick…': 'Kick से जुड़ रहा है…',
      'Kick: live': 'Kick: लाइव',
      'Kick: reconnecting…': 'Kick: फिर से जुड़ रहा है…',
      "Kick: can't connect": 'Kick: जुड़ नहीं पा रहा',
      // Look
      'Look on this phone': 'इस फ़ोन पर रूप',
      'Your deck, your way': 'आपका डेक, आपके तरीके से',
      'Theme': 'थीम',
      'Dark': 'डार्क',
      'Light': 'लाइट',
      'Midnight': 'मिडनाइट',
      'Navy': 'नेवी',
      'Graphite': 'ग्रेफ़ाइट',
      'Sunset': 'सनसेट',
      'Forest': 'फ़ॉरेस्ट',
      'Key size': 'बटन का आकार',
      'Large': 'बड़ा',
      'Medium': 'मध्यम',
      'Small': 'छोटा',
      'List': 'सूची',
      'Text': 'अक्षर',
      'Normal': 'सामान्य',
      'Bigger': 'बड़े',
      'Panic side': 'पैनिक की तरफ़',
      'Left': 'बाएं',
      'Right': 'दाएं',
      'Bottom bar': 'नीचे की पट्टी',
      'Icons and words': 'चिह्न और शब्द',
      'Icons': 'चिह्न',
      'This phone shows': 'यह फ़ोन दिखाए',
      'Two phones? Give each a job: one shows chat, the other your keys. Mic, Undo and Panic stay on both.': 'दो फ़ोन? हर एक को एक काम दें: एक पर चैट, दूसरे पर बटन। माइक, वापस और पैनिक दोनों पर रहते हैं।',
      'Scene pictures on scene keys': 'सीन बटनों पर सीन की तस्वीर',
      'Pictures ask a little more of an older laptop and phone: off is lighter.': 'तस्वीरें पुराने लैपटॉप और फ़ोन पर थोड़ा ज़्यादा भार डालती हैं: बंद रखना हल्का है।',
      'Show': 'दिखाएं',
      'Hide': 'छिपाएं',
      'High contrast': 'हाई कॉन्ट्रास्ट',
      'Buzz on a tap': 'टैप पर कंपन',
      'Saved on this phone only. Mic Guard always buzzes.': 'सिर्फ़ इसी फ़ोन पर सेव। Mic Guard हमेशा कंपन करता है।',
      'Language': 'भाषा',
      'Done': 'हो गया',
      'Close': 'बंद करें',
      'Got it': 'समझ गया',
      'Not now': 'अभी नहीं',
      'How your deck works': 'आपका डेक कैसे काम करता है',
      'Add a deck or change its keys in the app on your laptop.': 'लैपटॉप के ऐप में डेक जोड़ें या उसके बटन बदलें।',
      'Open in the app': 'ऐप में खोलें',
      'Open in the app?': 'ऐप में खोलें?',
      'No app: use the browser': 'ऐप नहीं: ब्राउज़र में चलाएं',
      'Phone': 'फ़ोन',
      'Phones': 'फ़ोन'
    }
  };

  // Words with a changing part: the first part is swapped, the rest kept.
  var STARTS = {
    hi: [
      ['Live ', 'लाइव '],
      ['Change deck. Now: ', 'डेक बदलें। अभी: '],
      ['Step ', 'चरण '],
      ['Then: ', 'फिर: '],
      ['Twitch: ', 'Twitch: '],
      ['Out of ', 'बाहर: '],
      ['Hi, ', 'नमस्ते, '],
      ['Vertical live ', 'वर्टिकल लाइव '],
      ['Volume of ', 'वॉल्यूम: '],
      ['Mute ', 'म्यूट: '],
      ['Unmute ', 'अनम्यूट: ']
    ]
  };

  // Words after a number: "4 steps", "6 keys".
  var ENDS = {
    hi: [[' steps', ' चरण'], [' step', ' चरण'], [' keys', ' बटन'], [' key', ' बटन']]
  };

  var lang = 'en';
  var ATTRS = ['aria-label', 'placeholder', 'title'];
  var SKIP = /^(SCRIPT|STYLE|INPUT|TEXTAREA)$/;

  function inChat(node) {
    var el = node.nodeType === 1 ? node : node.parentNode;
    while (el && el !== document.body) {
      if (el.id === 'chatList' || el.classList && (el.classList.contains('label'))) {
        return true; // the person's own words: chat, key names, source names
      }
      el = el.parentNode;
    }
    return false;
  }

  function swap(text) {
    var words = WORDS[lang];
    if (!words) { return null; }
    var trimmed = text.replace(/^\s+|\s+$/g, '');
    if (!trimmed) { return null; }
    if (Object.prototype.hasOwnProperty.call(words, trimmed)) {
      return text.replace(trimmed, words[trimmed]);
    }
    var ends = ENDS[lang] || [];
    for (var e = 0; e < ends.length; e++) {
      var end = ends[e][0];
      if (/^\d+ /.test(trimmed) && trimmed.slice(-end.length) === end) {
        return text.replace(trimmed, trimmed.slice(0, -end.length) + ends[e][1]);
      }
    }
    var starts = STARTS[lang] || [];
    for (var i = 0; i < starts.length; i++) {
      if (trimmed.indexOf(starts[i][0]) === 0 && trimmed.length > starts[i][0].length) {
        return text.replace(starts[i][0], starts[i][1]);
      }
    }
    return null;
  }

  function doText(node) {
    if (node.__en === undefined) { node.__en = node.nodeValue; }
    if (lang === 'en') {
      if (node.nodeValue !== node.__en) { node.nodeValue = node.__en; }
      return;
    }
    var swapped = swap(node.__en);
    if (swapped !== null && node.nodeValue !== swapped) { node.nodeValue = swapped; }
  }

  function doAttrs(el) {
    for (var i = 0; i < ATTRS.length; i++) {
      var name = ATTRS[i];
      if (!el.hasAttribute(name)) { continue; }
      var keep = 'data-en-' + name;
      if (!el.hasAttribute(keep)) { el.setAttribute(keep, el.getAttribute(name)); }
      var english = el.getAttribute(keep);
      var swapped = lang === 'en' ? english : swap(english);
      var next = swapped === null ? english : swapped;
      if (el.getAttribute(name) !== next) { el.setAttribute(name, next); }
    }
  }

  function walk(root) {
    if (!root || inChat(root)) { return; }
    if (root.nodeType === 3) { doText(root); return; }
    if (root.nodeType !== 1 || SKIP.test(root.nodeName)) { return; }
    doAttrs(root);
    for (var child = root.firstChild; child; child = child.nextSibling) { walk(child); }
  }

  var busy = false;
  var watcher = new MutationObserver(function (changes) {
    if (busy || lang === 'en') { return; }
    busy = true;
    for (var i = 0; i < changes.length; i++) {
      var change = changes[i];
      if (change.type === 'characterData') {
        change.target.__en = change.target.nodeValue; // new English from app.js
        if (!inChat(change.target)) { doText(change.target); }
      } else if (change.type === 'attributes') {
        var el = change.target;
        if (!/^data-en-/.test(change.attributeName)) {
          el.removeAttribute('data-en-' + change.attributeName);
          if (!inChat(el)) { doAttrs(el); }
        }
      } else {
        for (var j = 0; j < change.addedNodes.length; j++) {
          var added = change.addedNodes[j];
          if (added.nodeType === 3) { added.__en = added.nodeValue; }
          walk(added);
        }
      }
    }
    watcher.takeRecords(); // the swaps just made are ours: not new English
    busy = false;
  });

  window.DECK_LANG = {
    names: {en: 'English', hi: 'हिन्दी'},
    use: function (code) {
      lang = WORDS[code] ? code : 'en';
      document.documentElement.setAttribute('lang', lang);
      busy = true;
      walk(document.body);
      busy = false;
      watcher.disconnect();
      if (lang !== 'en') {
        watcher.observe(document.body, {
          childList: true, subtree: true, characterData: true,
          attributes: true, attributeFilter: ATTRS
        });
      }
    }
  };
}());
