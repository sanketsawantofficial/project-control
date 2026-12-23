// The watch deck's one screen: where things stand, Panic held on purpose, the mic and the
// first few keys of the phone's deck. Everything shown is what the phone sent, which is
// only what the PC confirmed; a tap here asks the phone, which runs it as its own tap.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.scrollBy
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.rotary.onRotaryScrollEvent
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.onLongClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.projectcontrol.deck.model.Tone
import dev.projectcontrol.deck.watch.WATCH_CROWN_STEP_PX
import dev.projectcontrol.deck.watch.WATCH_HELLO
import dev.projectcontrol.deck.watch.WATCH_LEVEL
import dev.projectcontrol.deck.watch.WATCH_MIC
import dev.projectcontrol.deck.watch.WATCH_PANIC
import dev.projectcontrol.deck.watch.WATCH_PANIC_HOLD_MS
import dev.projectcontrol.deck.watch.WATCH_PRESS
import dev.projectcontrol.deck.watch.WatchDeck
import dev.projectcontrol.deck.watch.WatchKey
import dev.projectcontrol.deck.watch.watchStatus
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

private val LIVE = Color(0xFFE5484D)
private val OK = Color(0xFF33C08A)

@Composable
fun WatchScreen(deck: WatchDeck, noPhone: Boolean, send: (String, ByteArray) -> Unit) {
    fun t(english: String) = translate(english, deck.language)
    if (noPhone || !deck.connected) {
        val again = if (!noPhone && deck.trying) null else t("Try again")
        NotReached(if (noPhone) "link" else "desktop", t(if (noPhone) "No phone in reach" else watchStatus(deck)), again) { send(WATCH_HELLO, ByteArray(0)) }
        return
    }
    val scroll = rememberScrollState()
    val scope = rememberCoroutineScope()
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }
    // A bar key tapped on the watch (final design, "The same bar key on every device"): the
    // crown steps it, one click a step, until it's tapped again; a key gone from the deck lets go
    var picked by remember { mutableStateOf<String?>(null) }
    if (picked != null && deck.keys.none { it.id == picked && it.bar }) picked = null
    var turned by remember { mutableStateOf(0f) }
    Box(Modifier.fillMaxSize().background(Color.Black), contentAlignment = Alignment.TopCenter) {
        Column(
            Modifier
                .fillMaxSize()
                // The crown or bezel scrolls, as every watch app does
                .onRotaryScrollEvent {
                    val bar = picked
                    if (bar == null) {
                        scope.launch { scroll.scrollBy(it.verticalScrollPixels) }
                    } else {
                        turned += it.verticalScrollPixels
                        while (turned >= WATCH_CROWN_STEP_PX) {
                            send(WATCH_LEVEL, "$bar|1".encodeToByteArray())
                            turned -= WATCH_CROWN_STEP_PX
                        }
                        while (turned <= -WATCH_CROWN_STEP_PX) {
                            send(WATCH_LEVEL, "$bar|-1".encodeToByteArray())
                            turned += WATCH_CROWN_STEP_PX
                        }
                    }
                    true
                }
                .focusRequester(focus)
                .focusable()
                .verticalScroll(scroll)
                // A round screen: room at the top and bottom so nothing sits in the corners
                .padding(horizontal = Space.x3, vertical = Space.x7),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(Space.x2),
        ) {
            val status = watchStatus(deck)
            Words(
                t(status),
                color = if (deck.live) LIVE else MidnightBase.text2,
                size = 14,
                bold = true,
                modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
            )
            deck.warning?.let { Warning(t(it)) }
            val mic: @Composable () -> Unit = {
                deck.micMuted?.let { muted ->
                    WatchButton(
                        label = t(if (muted) "Muted" else "Mic on"),
                        icon = if (muted) "micOff" else "mic",
                        tone = if (muted) LIVE else OK,
                        words = if (muted) t("Tap to unmute") else null,
                    ) { send(WATCH_MIC, ByteArray(0)) }
                }
            }
            // Warned about a muted mic: the button that answers it comes right under
            val micFirst = deck.warning != null && deck.micMuted == true
            if (micFirst) mic()
            if (deck.hasPanic) PanicButton(t("Panic"), t("Hold for Panic")) { send(WATCH_PANIC, ByteArray(0)) }
            if (!micFirst) mic()
            for (key in deck.keys) {
                if (key.bar) {
                    val on = picked == key.id
                    val level = key.level?.let { "$it%" }
                    val words = if (on) listOfNotNull(level, t("Turn the crown")).joinToString(" · ") else level ?: t("Tap, then turn the crown")
                    WatchButton(key.label, key.icon, if (on) OK else MidnightBase.text2, words) {
                        picked = if (on) null else key.id
                        turned = 0f
                    }
                } else {
                    KeyButton(key, deck) { send(WATCH_PRESS, key.id.encodeToByteArray()) }
                }
            }
            deck.note?.let { Words(t(it), color = MidnightBase.text2, size = 13) }
        }
    }
}

/** Nothing to press yet: what's missing in the middle of the round screen, where it has room,
 *  and a way to try at once (the watch also asks by itself every 20 seconds). */
@Composable
private fun NotReached(icon: String, words: String, again: String?, onAgain: () -> Unit) {
    Column(
        // The words keep to the widest part: 28 dp in from the sides
        Modifier.fillMaxSize().background(Color.Black).verticalScroll(rememberScrollState()).padding(horizontal = Space.x6, vertical = Space.x6),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(Space.x2, Alignment.CenterVertically),
    ) {
        Icon(icon, MidnightBase.text2, size = 28.dp)
        Words(words, MidnightBase.text, 15, Modifier.semantics { liveRegion = LiveRegionMode.Polite }, bold = true)
        if (again != null) Box(
            Modifier
                .heightIn(min = 48.dp)
                .background(MidnightBase.surface2, RoundedCornerShape(24.dp))
                .clickable(role = Role.Button, onClick = onAgain)
                .padding(horizontal = Space.x5),
            contentAlignment = Alignment.Center,
        ) {
            BasicText(again, style = TextStyle(color = MidnightBase.text, fontSize = Type.body, fontWeight = FontWeight.SemiBold))
        }
    }
}

@Composable
private fun Words(text: String, color: Color, size: Int, modifier: Modifier = Modifier, bold: Boolean = false) {
    BasicText(
        text,
        modifier.fillMaxWidth(),
        style = TextStyle(
            color = color,
            fontSize = size.sp,
            fontWeight = if (bold) FontWeight.SemiBold else FontWeight.Normal,
            textAlign = TextAlign.Center,
        ),
    )
}

@Composable
private fun Warning(text: String) {
    Box(
        Modifier
            .fillMaxWidth()
            .background(MidnightBase.surface2, RoundedCornerShape(14.dp))
            .border(1.dp, MidnightBase.liveLine, RoundedCornerShape(14.dp))
            .padding(Space.x2)
            .semantics { liveRegion = LiveRegionMode.Polite },
    ) {
        BasicText(
            text,
            style = TextStyle(color = MidnightBase.liveText, fontSize = Type.label, textAlign = TextAlign.Center),
            maxLines = 5,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

/** Panic runs only after a hold, so a sleeve brushing the screen never hides the stream. */
@Composable
private fun PanicButton(label: String, hint: String, panic: () -> Unit) {
    var holding by remember { mutableStateOf(false) }
    Column(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 64.dp)
            .background(if (holding) LIVE else LIVE.copy(alpha = 0.75f), RoundedCornerShape(32.dp))
            .pointerInput(Unit) {
                detectTapGestures(
                    onPress = {
                        holding = true
                        val letGo = withTimeoutOrNull(WATCH_PANIC_HOLD_MS) { tryAwaitRelease() }
                        holding = false
                        if (letGo == null) panic()
                    },
                )
            }
            // A screen reader's double tap and hold does the same
            .saysOnly("$label. $hint") {
                role = Role.Button
                onLongClick(label) {
                    panic()
                    true
                }
            }
            .padding(Space.x2),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Words(label, Color.White, 17, bold = true)
        Spacer(Modifier.height(2.dp))
        Words(hint, Color.White, 12)
    }
}

@Composable
private fun WatchButton(label: String, icon: String, tone: Color, words: String? = null, tap: () -> Unit) {
    Row(
        Modifier
            .fillMaxWidth()
            .heightIn(min = 52.dp)
            .background(MidnightBase.surface2, RoundedCornerShape(26.dp))
            .border(1.dp, tone.copy(alpha = 0.6f), RoundedCornerShape(26.dp))
            .clickable(role = Role.Button, onClick = tap)
            .padding(horizontal = Space.x3, vertical = Space.x2),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(Space.x2),
    ) {
        if (icon.isNotEmpty()) Icon(icon, tone, size = 22.dp)
        Column(Modifier.weight(1f)) {
            BasicText(
                label,
                style = TextStyle(color = MidnightBase.text, fontSize = Final.typeKey, fontWeight = FontWeight.SemiBold),
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            if (!words.isNullOrBlank()) {
                BasicText(
                    words,
                    style = TextStyle(color = tone, fontSize = Type.caption),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

@Composable
private fun KeyButton(key: WatchKey, deck: WatchDeck, tap: () -> Unit) {
    val tone = when (key.tone) {
        Tone.Live -> LIVE
        Tone.Ok -> OK
        Tone.Off -> MidnightBase.text3
        Tone.Neutral -> MidnightBase.text2
    }
    // A key's name is the person's own; the phone's words for it are the app's
    WatchButton(key.label, key.icon, tone, translate(key.words, deck.language), tap)
}
