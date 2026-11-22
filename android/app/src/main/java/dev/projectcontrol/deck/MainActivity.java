package dev.projectcontrol.deck;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.text.InputType;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.webkit.JavascriptInterface;
import android.webkit.ValueCallback;
import android.webkit.WebResourceError;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;

import java.net.HttpURLConnection;
import java.net.URL;

import com.google.zxing.integration.android.IntentIntegrator;
import com.google.zxing.integration.android.IntentResult;

/**
 * The whole Android app: one screen that shows the phone page the laptop serves.
 *
 * All the deck's screens live in that page, so this app rarely needs an update. What a web
 * page can't do, the app adds: the screen stays on, full screen, and a buzz for Mic Guard
 * through the small "AppBridge" object (docs/architecture.md, "Phone app").
 */
public class MainActivity extends Activity {
    private static final String PREFS = "deck";
    private static final String FULL_SCREEN = "fullScreen";
    private static final String KEY_LAPTOP = "laptop";
    private static final int INK = Color.rgb(0x0E, 0x0E, 0x0F);
    private static final int GRAPHITE = Color.rgb(0x1C, 0x1C, 0x1E);
    private static final int SNOW = Color.rgb(0xF2, 0xF2, 0xF7);
    private static final int FOG = Color.rgb(0xA1, 0xA1, 0xA6);
    private static final int BLUE = Color.rgb(0x0B, 0x63, 0xCE);
    private static final int RED = Color.rgb(0xFF, 0x45, 0x3A);

    private WebView web;
    private String laptop = "";
    private final Handler handler = new Handler(Looper.getMainLooper());
    private int attempt = 0; // a newer attempt to reach the laptop cancels older ones
    private boolean pageLoaded = false;
    private static final int PROBE_MS = 2500; // how long one look for the laptop may take
    private static final int RETRY_MS = 4000; // looks again by itself while waiting
    private static final int PAGE_MS = 10000; // a deck page that hasn't loaded by then

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        laptop = prefs().getString(KEY_LAPTOP, "");
        if (openFromLink(getIntent())) {
            return;
        }
        if (laptop.isEmpty()) {
            showConnect("", "");
        } else {
            showDeck(laptop);
        }
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        setIntent(intent);
        openFromLink(intent);
    }

    /**
     * "Open in the app" from the phone page: deckpair://192.168.1.23:8765/ with the pairing
     * as an extra. Only a laptop on the home network is accepted.
     */
    private boolean openFromLink(Intent intent) {
        Uri data = intent == null ? null : intent.getData();
        if (data == null || !"deckpair".equals(data.getScheme())) {
            return false;
        }
        String host = data.getHost();
        if (!homeNetwork(host)) {
            showConnect("", "That link isn't from a laptop on your home Wi-Fi.");
            return true;
        }
        String port = data.getPort() > 0 ? ":" + data.getPort() : "";
        String pairing = intent.getStringExtra("pairing");
        connectTo("http://" + host + port + "/"
                + (pairing != null && pairing.startsWith("p=") ? "#" + pairing : ""));
        return true;
    }

    /** Private addresses only: the laptop app listens on the home network, never beyond. */
    static boolean homeNetwork(String host) {
        if (host == null) {
            return false;
        }
        String[] parts = host.split("\\.");
        if (parts.length != 4) {
            return false;
        }
        int[] n = new int[4];
        try {
            for (int i = 0; i < 4; i++) {
                n[i] = Integer.parseInt(parts[i]);
                if (n[i] < 0 || n[i] > 255) {
                    return false;
                }
            }
        } catch (NumberFormatException e) {
            return false;
        }
        return n[0] == 10 || n[0] == 127
                || (n[0] == 172 && n[1] >= 16 && n[1] <= 31)
                || (n[0] == 192 && n[1] == 168);
    }

    private void connectTo(String address) {
        laptop = laptopOf(address);
        prefs().edit().putString(KEY_LAPTOP, laptop).apply();
        if (web != null) {
            web.destroy();
            web = null;
        }
        showDeck(address);
    }

    // Scanning the laptop's QR code

    private void scan() {
        IntentIntegrator scanner = new IntentIntegrator(this);
        scanner.setDesiredBarcodeFormats(IntentIntegrator.QR_CODE);
        scanner.setPrompt("Point at the QR code on the laptop app's Phones page");
        scanner.setBeepEnabled(false);
        scanner.setOrientationLocked(false);
        scanner.initiateScan();
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        IntentResult found = IntentIntegrator.parseActivityResult(request, result, data);
        if (found == null) {
            super.onActivityResult(request, result, data);
            return;
        }
        if (found.getContents() == null) {
            return; // the person went back
        }
        String address = addressFrom(found.getContents());
        Uri uri = Uri.parse(address);
        if (address.isEmpty() || address.indexOf("#p=") < 0 || !homeNetwork(uri.getHost())) {
            showConnect("", "That QR code isn't from the laptop app. Use the one on its Phones page.");
            return;
        }
        connectTo(address);
    }

    private SharedPreferences prefs() {
        return getSharedPreferences(PREFS, Context.MODE_PRIVATE);
    }

    /** "192.168.1.23:8765" or a full link from the QR code becomes a full address, or "". */
    static String addressFrom(String typed) {
        String text = typed == null ? "" : typed.trim();
        if (text.isEmpty()) {
            return "";
        }
        if (!text.startsWith("http://") && !text.startsWith("https://")) {
            text = "http://" + text;
        }
        Uri uri = Uri.parse(text);
        if (uri.getHost() == null || uri.getHost().isEmpty()) {
            return "";
        }
        return text;
    }

    /** The laptop's own address, without the pairing part after "#". */
    static String laptopOf(String address) {
        Uri uri = Uri.parse(address);
        String port = uri.getPort() > 0 ? ":" + uri.getPort() : "";
        return uri.getScheme() + "://" + uri.getHost() + port + "/";
    }

    // The first screen: where is the laptop?

    private void showConnect(String prefill, String problem) {
        attempt++; // stop looking for the old laptop
        if (web != null) {
            web.destroy();
            web = null;
        }
        LinearLayout column = new LinearLayout(this);
        column.setOrientation(LinearLayout.VERTICAL);
        column.setBackgroundColor(INK);
        int pad = dp(24);
        column.setPadding(pad, pad, pad, pad);
        column.setGravity(Gravity.CENTER_VERTICAL);

        column.addView(text("Connect to your laptop", 26, SNOW, true));
        column.addView(text(
                "On the laptop, open the app's Phones page and press Show QR code. "
                        + "Then scan it here.",
                16, FOG, false));

        Button scanButton = new Button(this);
        scanButton.setText("Scan QR code");
        scanButton.setAllCaps(false);
        scanButton.setTextColor(Color.WHITE);
        scanButton.setBackgroundColor(BLUE);
        scanButton.setTextSize(TypedValue.COMPLEX_UNIT_SP, 20);
        scanButton.setMinHeight(dp(64));
        scanButton.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                scan();
            }
        });
        column.addView(scanButton, spaced(dp(16)));

        column.addView(text(
                "Or type the address the Phones page shows, like 192.168.1.23:8765.",
                16, FOG, false));

        final EditText input = new EditText(this);
        input.setSingleLine(true);
        input.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI);
        input.setImeOptions(EditorInfo.IME_ACTION_GO);
        input.setHint("192.168.1.23:8765");
        input.setText(prefill);
        input.setTextColor(SNOW);
        input.setHintTextColor(FOG);
        input.setBackgroundColor(GRAPHITE);
        input.setPadding(dp(12), dp(12), dp(12), dp(12));
        input.setTextSize(TypedValue.COMPLEX_UNIT_SP, 20);
        column.addView(input, spaced(dp(16)));

        final TextView note = text(problem, 16, RED, false);
        column.addView(note);

        Button connect = new Button(this);
        connect.setText("Connect");
        connect.setAllCaps(false);
        connect.setTextColor(SNOW);
        connect.setBackgroundColor(GRAPHITE);
        connect.setTextSize(TypedValue.COMPLEX_UNIT_SP, 18);
        connect.setMinHeight(dp(56));
        column.addView(connect, spaced(dp(16)));

        View.OnClickListener go = new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                String address = addressFrom(input.getText().toString());
                if (address.isEmpty()) {
                    note.setText("That doesn't look like an address. Check it on the laptop.");
                    return;
                }
                laptop = laptopOf(address);
                prefs().edit().putString(KEY_LAPTOP, laptop).apply();
                showDeck(address);
            }
        };
        connect.setOnClickListener(go);
        input.setOnEditorActionListener((view, action, event) -> {
            go.onClick(view);
            return true;
        });
        setContentView(column);
    }

    private TextView text(String words, int sp, int colour, boolean bold) {
        TextView view = new TextView(this);
        view.setText(words);
        view.setTextSize(TypedValue.COMPLEX_UNIT_SP, sp);
        view.setTextColor(colour);
        if (bold) {
            view.setTypeface(view.getTypeface(), android.graphics.Typeface.BOLD);
        }
        view.setPadding(0, dp(8), 0, dp(8));
        return view;
    }

    private LinearLayout.LayoutParams spaced(int top) {
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        params.topMargin = top;
        return params;
    }

    private int dp(int value) {
        return (int) TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, value, getResources().getDisplayMetrics());
    }

    // The deck: the laptop's own page

    /**
     * Before the deck: a quick look for the laptop app, with a clear screen meanwhile.
     * Without it, a laptop that is off or asleep left a black screen for a long time.
     */
    private void showDeck(final String address) {
        final int mine = ++attempt;
        showWaiting(address, false);
        new Thread(new Runnable() {
            @Override
            public void run() {
                final boolean there = laptopAnswers(laptopOf(address));
                runOnUiThread(new Runnable() {
                    @Override
                    public void run() {
                        if (mine != attempt) {
                            return; // the person moved on meanwhile
                        }
                        if (there) {
                            openDeck(address);
                        } else {
                            showWaiting(address, true);
                            handler.postDelayed(new Runnable() {
                                @Override
                                public void run() {
                                    if (mine == attempt) {
                                        showDeck(address);
                                    }
                                }
                            }, RETRY_MS);
                        }
                    }
                });
            }
        }).start();
    }

    /** Whether the laptop app answers at all, within a moment. */
    static boolean laptopAnswers(String base) {
        HttpURLConnection connection = null;
        try {
            connection = (HttpURLConnection) new URL(base).openConnection();
            connection.setConnectTimeout(PROBE_MS);
            connection.setReadTimeout(PROBE_MS);
            connection.setInstanceFollowRedirects(false);
            int code = connection.getResponseCode();
            return code > 0 && code < 500;
        } catch (Exception e) {
            return false;
        } finally {
            if (connection != null) {
                connection.disconnect();
            }
        }
    }

    /** "Connecting…", or "Can't reach your laptop" with what to do, never a black screen. */
    private void showWaiting(final String address, boolean problem) {
        if (web != null) {
            web.destroy();
            web = null;
        }
        String shown = laptopOf(address).replace("http://", "").replace("/", "");
        LinearLayout column = new LinearLayout(this);
        column.setOrientation(LinearLayout.VERTICAL);
        column.setBackgroundColor(INK);
        int pad = dp(24);
        column.setPadding(pad, pad, pad, pad);
        column.setGravity(Gravity.CENTER_VERTICAL);
        if (!problem) {
            column.addView(text("Connecting to your laptop…", 24, SNOW, true));
            column.addView(text(shown, 16, FOG, false));
            setContentView(column);
            return;
        }
        column.addView(text("Can't reach your laptop", 26, SNOW, true));
        column.addView(text(
                "Start the app on your laptop, and keep this phone on the same Wi-Fi. "
                        + "This screen connects by itself as soon as it's there.",
                16, FOG, false));
        column.addView(text("Looking for " + shown + "…", 14, FOG, false));

        Button again = new Button(this);
        again.setText("Try again now");
        again.setAllCaps(false);
        again.setTextColor(Color.WHITE);
        again.setBackgroundColor(BLUE);
        again.setTextSize(TypedValue.COMPLEX_UNIT_SP, 20);
        again.setMinHeight(dp(64));
        again.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                showDeck(address);
            }
        });
        column.addView(again, spaced(dp(16)));

        Button other = new Button(this);
        other.setText("Scan a new QR code");
        other.setAllCaps(false);
        other.setTextColor(SNOW);
        other.setBackgroundColor(GRAPHITE);
        other.setTextSize(TypedValue.COMPLEX_UNIT_SP, 18);
        other.setMinHeight(dp(56));
        other.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                attempt++;
                scan();
            }
        });
        column.addView(other, spaced(dp(12)));

        Button change = new Button(this);
        change.setText("Type the laptop's address");
        change.setAllCaps(false);
        change.setTextColor(SNOW);
        change.setBackgroundColor(INK);
        change.setTextSize(TypedValue.COMPLEX_UNIT_SP, 16);
        change.setMinHeight(dp(48));
        change.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                attempt++;
                showConnect(laptop.replace("http://", "").replace("/", ""), "");
            }
        });
        column.addView(change, spaced(dp(8)));
        setContentView(column);
    }

    private void openDeck(final String address) {
        final int mine = attempt;
        pageLoaded = false;
        web = new WebView(this);
        web.setBackgroundColor(INK);
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true); // keeps the pairing between launches
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        web.addJavascriptInterface(new Bridge(), "AppBridge");
        web.setWebViewClient(new LaptopOnly());
        setContentView(web);
        fullScreen();
        web.loadUrl(address);
        handler.postDelayed(new Runnable() {
            @Override
            public void run() {
                if (mine == attempt && !pageLoaded && web != null) {
                    showDeck(address); // never a black screen: back to "Can't reach"
                }
            }
        }, PAGE_MS);
    }

    /** Stays on the laptop's pages; anything else is refused. */
    private class LaptopOnly extends WebViewClient {
        private boolean allowed(Uri uri) {
            return laptop.equals(laptopOf(uri.toString()));
        }

        @Override
        @SuppressWarnings("deprecation")
        public boolean shouldOverrideUrlLoading(WebView view, String url) {
            return !allowed(Uri.parse(url));
        }

        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            return !allowed(request.getUrl());
        }

        @Override
        public void onPageFinished(WebView view, String url) {
            pageLoaded = true;
        }

        @Override
        @SuppressWarnings("deprecation")
        public void onReceivedError(WebView view, int code, String description, String url) {
            if (Build.VERSION.SDK_INT < 23) {
                cantReach();
            }
        }

        @Override
        public void onReceivedError(
                WebView view, WebResourceRequest request, WebResourceError error) {
            if (Build.VERSION.SDK_INT >= 23 && request.isForMainFrame()) {
                cantReach();
            }
        }
    }

    private void cantReach() {
        pageLoaded = true; // answered, with an error: the waiting screen takes over
        showWaiting(laptop, true);
        final int mine = attempt;
        handler.postDelayed(new Runnable() {
            @Override
            public void run() {
                if (mine == attempt) {
                    showDeck(laptop);
                }
            }
        }, RETRY_MS);
    }

    /**
     * The phone's own status bar (clock, battery) and navigation buttons. Shown unless the
     * person picks Full screen in Look on this phone (owner, 22 November 2026): hiding them
     * by default left an empty space and hid the clock.
     */
    @SuppressWarnings("deprecation")
    private void fullScreen() {
        if (web == null) {
            return;
        }
        if (Build.VERSION.SDK_INT >= 21) {
            getWindow().setStatusBarColor(INK);
            getWindow().setNavigationBarColor(INK);
        }
        if (prefs().getBoolean(FULL_SCREEN, false)) {
            web.setSystemUiVisibility(View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                    | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY);
        } else {
            web.setSystemUiVisibility(View.SYSTEM_UI_FLAG_VISIBLE);
        }
    }

    /** What the page may ask of the app. Kept to the minimum. */
    private class Bridge {
        @JavascriptInterface
        public void vibrate(String pattern) {
            Vibrator vibrator = (Vibrator) getSystemService(Context.VIBRATOR_SERVICE);
            if (vibrator == null || pattern == null) {
                return;
            }
            String[] parts = pattern.split(",");
            long[] timings = new long[parts.length + 1]; // starts with a 0 ms wait
            try {
                for (int i = 0; i < parts.length; i++) {
                    timings[i + 1] = Math.max(0, Math.min(5000, Long.parseLong(parts[i].trim())));
                }
            } catch (NumberFormatException ignored) {
                return;
            }
            if (Build.VERSION.SDK_INT >= 26) {
                vibrator.vibrate(VibrationEffect.createWaveform(timings, -1));
            } else {
                vibrator.vibrate(timings, -1);
            }
        }

        /**
         * The name the person gave this phone (Settings › About phone, Android 7.1 and
         * newer, no permission needed), else its model.
         */
        @JavascriptInterface
        public String deviceName() {
            try {
                String own = android.provider.Settings.Global.getString(
                        getContentResolver(), "device_name");
                if (own != null && !own.trim().isEmpty()) {
                    return own.trim();
                }
            } catch (Exception ignored) {
                // an old Android: the model below
            }
            return deviceModel();
        }

        /** This phone's model, like "Asus ASUS_X00TD". */
        @JavascriptInterface
        public String deviceModel() {
            String maker = Build.MANUFACTURER == null ? "" : Build.MANUFACTURER.trim();
            String model = Build.MODEL == null ? "" : Build.MODEL.trim();
            if (!maker.isEmpty()) {
                maker = maker.substring(0, 1).toUpperCase() + maker.substring(1);
            }
            if (model.toLowerCase().startsWith(maker.toLowerCase())) {
                return model;
            }
            return (maker + " " + model).trim();
        }

        /** YouTube's own chat page, in the YouTube app or the browser. YouTube links only. */
        @JavascriptInterface
        public void openLink(String url) {
            Uri uri = Uri.parse(url == null ? "" : url);
            String host = uri.getHost() == null ? "" : uri.getHost().toLowerCase();
            boolean youtube = host.equals("www.youtube.com") || host.equals("youtube.com")
                    || host.equals("m.youtube.com") || host.equals("youtu.be");
            if (!"https".equals(uri.getScheme()) || !youtube) {
                return;
            }
            try {
                startActivity(new Intent(Intent.ACTION_VIEW, uri));
            } catch (Exception ignored) {
                // no app can open it: nothing to do
            }
        }

        /** Look › Full screen: hide the phone's status bar and buttons, or show them. */
        @JavascriptInterface
        public void setFullScreen(final boolean on) {
            prefs().edit().putBoolean(FULL_SCREEN, on).apply();
            runOnUiThread(new Runnable() {
                @Override
                public void run() {
                    fullScreen();
                }
            });
        }

        @JavascriptInterface
        public boolean isFullScreen() {
            return prefs().getBoolean(FULL_SCREEN, false);
        }

        @JavascriptInterface
        public void changeLaptop() {
            runOnUiThread(new Runnable() {
                @Override
                public void run() {
                    showConnect(laptop.replace("http://", "").replace("/", ""), "");
                }
            });
        }
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            fullScreen();
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (web != null) {
            web.onResume();
        }
    }

    @Override
    protected void onPause() {
        if (web != null) {
            web.onPause();
        }
        super.onPause();
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        // An open folder on the deck closes first. Otherwise Back never closes the deck by
        // accident mid-stream; it just goes to the background.
        if (web == null) {
            moveTaskToBack(true);
            return;
        }
        web.evaluateJavascript(
                "(window.deckBack && window.deckBack()) ? 'closed' : ''",
                new ValueCallback<String>() {
                    @Override
                    public void onReceiveValue(String value) {
                        if (!"\"closed\"".equals(value)) {
                            moveTaskToBack(true);
                        }
                    }
                });
    }
}
