// The Chat page (module 43): filters with counts, a pinned line, hide with Undo, Quiet.
// Chat is plain text, never HTML. Pins and hidden lines stay on this phone and clear
// when the stream ends.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.onLongClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.projectcontrol.deck.chat.ChatLine

enum class ChatFilter(val words: String) { All("All"), Questions("Questions"), Paid("Paid"), Mentions("Mentions") }

/** The short tag before each line: YT, TW or KK. */
fun chatTag(platform: String): String = when (platform) { "youtube" -> "YT"; "kick" -> "KK"; else -> "TW" }

/** The names that count as a mention: the deck's Twitch and Kick channels and YouTube @handle. */
fun mentionNames(twitch: String?, youtube: String?, kick: String?): List<String> {
    val handle = youtube?.let { dev.projectcontrol.deck.chat.youtubeTarget(it) as? dev.projectcontrol.deck.chat.YouTubeTarget.Channel }
        ?.livePage?.substringAfter("/@")?.substringBefore('/')
    return listOfNotNull(twitch, kick, handle).filter { it.isNotBlank() }.distinct()
}

fun chatMatches(line: ChatLine, filter: ChatFilter, names: List<String>): Boolean = when (filter) {
    ChatFilter.All -> true
    ChatFilter.Questions -> '?' in line.text
    ChatFilter.Paid -> line.paid
    ChatFilter.Mentions -> names.any { name ->
        Regex("@" + Regex.escape(name) + "(?![A-Za-z0-9_.])", RegexOption.IGNORE_CASE).containsMatchIn(line.text)
    }
}

/** The lines a filter shows, without the hidden ones. */
fun shownChat(lines: List<ChatLine>, filter: ChatFilter, names: List<String>, hidden: List<ChatLine>): List<ChatLine> =
    lines.filter { it !in hidden && chatMatches(it, filter, names) }

/** Minutes without a new message before Chat says it's quiet. */
const val CHAT_QUIET_MINUTES = 5

/** "No new messages for 5 minutes", then by the minute up to an hour, then "for over an hour". */
@Composable
fun quietWords(minutes: Int): String =
    if (minutes >= 60) t("No new messages for over an hour") else t("No new messages for {n} minutes").replace("{n}", minutes.toString())

/** The chat sources that have stopped working, in plain words (plan 5.25); empty when all read fine. */
val LocalChatTrouble = androidx.compose.runtime.compositionLocalOf<List<String>> { emptyList() }

@Composable
fun ChatPage(
    lines: List<ChatLine>,
    names: List<String>,
    pinned: ChatLine?,
    hidden: List<ChatLine>,
    onPin: (ChatLine?) -> Unit,
    onHide: (ChatLine) -> Unit,
    onUndoHide: () -> Unit,
    modifier: Modifier,
    onMark: () -> Unit = {},
    /** The giveaway open on the PC (plan 7.8), and a held press that draws a winner. */
    giveaway: dev.projectcontrol.deck.model.GiveawayNow? = null,
    onDraw: () -> Unit = {},
) {
    var filter by remember { mutableStateOf(ChatFilter.All) }
    var quiet by remember { mutableStateOf(false) }
    var held by remember { mutableStateOf<ChatLine?>(null) }
    var justHid by remember { mutableStateOf(false) }
    val shown = shownChat(lines, filter, names, hidden)
    // Quiet stops the jump to the newest line; the count says how many arrived since
    var seen by remember { mutableIntStateOf(lines.size) }
    if (!quiet) seen = lines.size
    val list = rememberLazyListState()
    LaunchedEffect(shown.size, quiet) { if (!quiet && shown.isNotEmpty()) list.scrollToItem(shown.size - 1) }
    LaunchedEffect(justHid) {
        if (justHid) {
            kotlinx.coroutines.delay(5000)
            justHid = false
        }
    }
    Column(modifier) {
        LazyRow(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
            items(ChatFilter.entries.size) { index ->
                val each = ChatFilter.entries[index]
                val count = if (each == ChatFilter.All) null else lines.count { it !in hidden && chatMatches(it, each, names) }
                Pill(t(each.words) + if (count != null) " $count" else "", each == filter) { filter = each }
            }
            item {
                val waiting = (lines.size - seen).coerceAtLeast(0)
                Pill(if (quiet && waiting > 0) t("Quiet") + " · $waiting " + t("new") else t("Quiet"), quiet) { quiet = !quiet }
            }
        }
        if (giveaway != null) GiveawayStrip(giveaway, onDraw)
        if (pinned != null) {
            Row(
                Modifier.padding(top = Space.x2).fillMaxWidth().background(Midnight.surface2, Shapes.s).padding(start = Space.x3),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(Modifier.weight(1f)) {
                    BasicText(t("Pinned"), style = TextRole.caption)
                    Line(pinned)
                }
                Pill(t("Unpin"), false) { onPin(null) }
            }
        }
        val hold = held
        if (hold != null) {
            Row(Modifier.padding(top = Space.x2), horizontalArrangement = Arrangement.spacedBy(Space.x2), verticalAlignment = Alignment.CenterVertically) {
                BasicText(hold.name, modifier = Modifier.weight(1f), maxLines = 1, style = TextRole.label)
                Pill(t("Pin"), false) { onPin(hold); held = null }
                Pill(t("Hide"), false) { onHide(hold); held = null; justHid = true }
                Pill(t("Mark"), false) { onMark(); held = null }
                Pill(t("Cancel"), false) { held = null }
            }
        } else if (justHid && hidden.isNotEmpty()) {
            Row(Modifier.padding(top = Space.x2), horizontalArrangement = Arrangement.spacedBy(Space.x2), verticalAlignment = Alignment.CenterVertically) {
                BasicText(t("Hidden on this phone"), modifier = Modifier.weight(1f), style = TextRole.label)
                Pill(t("Undo"), false) { onUndoHide(); justHid = false }
            }
        }
        // A source that stopped working says so in plain words (plan 5.25), never a silent wait
        LocalChatTrouble.current.forEach { words ->
            Row(
                Modifier.padding(top = Space.x2).fillMaxWidth().background(Midnight.surface2, Shapes.s).padding(Space.x3),
                horizontalArrangement = Arrangement.spacedBy(Space.x2),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon("alert", Midnight.warnText, 18.dp)
                BasicText(t(words), modifier = Modifier.weight(1f), style = TextRole.label)
            }
        }
        // Chat gone quiet (final design): after 5 minutes with no new message, a quiet line
        // says so, so a still list never reads as a broken one
        var quietMinutes by remember { mutableIntStateOf(0) }
        LaunchedEffect(lines.size) {
            quietMinutes = 0
            while (true) {
                kotlinx.coroutines.delay(60_000)
                quietMinutes++
            }
        }
        val pinOrHide = t("Pin or hide")
        LazyColumn(Modifier.weight(1f).padding(top = Space.x3), state = list, verticalArrangement = Arrangement.spacedBy(Space.x3)) {
            if (shown.isEmpty()) {
                item {
                    BasicText(
                        t(if (lines.isEmpty()) "Waiting for chat…" else "Nothing here yet"),
                        style = TextRole.muted,
                    )
                }
                // No chat yet: how to start, in two lines (plan 6.83)
                if (lines.isEmpty()) {
                    item { BasicText(t("Chat comes from Twitch, YouTube or Kick: connect them in the PC app's Settings."), style = TextRole.muted) }
                    item { BasicText(t("Hold a message to pin it at the top or hide it on this phone."), style = TextRole.muted) }
                }
            }
            items(shown.size) { index ->
                val line = shown[index]
                // One node per message, so TalkBack reads the words with the hold (plan 8.29)
                Row(
                    Modifier
                        .fillMaxWidth()
                        .semantics(mergeDescendants = true) { onLongClick(label = pinOrHide) { held = line; true } }
                        .pointerInput(line) { detectTapGestures(onLongPress = { held = line }) },
                ) { Line(line) }
            }
            if (lines.isNotEmpty() && quietMinutes >= CHAT_QUIET_MINUTES) {
                item { BasicText(quietWords(quietMinutes), style = TextRole.muted, modifier = Modifier.semantics { liveRegion = androidx.compose.ui.semantics.LiveRegionMode.Polite }) }
            }
        }
    }
}

@Composable
private fun GiveawayStrip(giveaway: dev.projectcontrol.deck.model.GiveawayNow, onDraw: () -> Unit) {
    // A tap only says how; a draw can't be taken back, so it takes a held press
    var how by remember { mutableStateOf(false) }
    Row(
        Modifier.padding(top = Space.x2).fillMaxWidth().background(Midnight.surface2, Shapes.s).padding(start = Space.x3),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f).padding(vertical = Space.x2)) {
            BasicText(dev.projectcontrol.deck.model.giveawayLine(giveaway), style = TextRole.label)
            val winner = dev.projectcontrol.deck.model.giveawayWinner(giveaway)
            if (winner.isNotEmpty()) BasicText(winner, style = TextRole.caption)
            if (how) BasicText(t("Hold to draw a winner"), style = TextRole.caption)
        }
        if (giveaway.canDraw) {
            val words = t(if (giveaway.winner.isEmpty()) "Draw" else "Draw again")
            val drawLabel = t("Draw a winner")
            BasicText(
                words,
                style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.body, fontWeight = FontWeight.Medium),
                modifier = Modifier
                    .background(Midnight.surface3, RoundedCornerShape(20.dp))
                    .semantics(mergeDescendants = true) {
                        role = Role.Button
                        onLongClick(label = drawLabel) { onDraw(); true }
                    }
                    .pointerInput(giveaway.count) {
                        detectTapGestures(onTap = { how = true }, onLongPress = { how = false; onDraw() })
                    }
                    .padding(horizontal = Space.x4, vertical = Space.x3),
            )
        }
    }
}

@Composable
private fun Line(line: ChatLine) {
    val nameColor = line.color.takeIf { it.length == 7 }?.let { Color(("FF" + it.drop(1)).toLong(16)) } ?: Midnight.link
    // The site as a small tag, then the name and the message as one paragraph that wraps
    // under itself, with room between lines (plan 5.7)
    Row(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
        BasicText(
            chatTag(line.platform),
            modifier = Modifier.padding(top = Space.x1).background(Midnight.surface2, RoundedCornerShape(4.dp)).padding(horizontal = Space.x1, vertical = 1.dp),
            style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text2, fontSize = Type.caption),
        )
        BasicText(
            androidx.compose.ui.text.buildAnnotatedString {
                if (line.paid) withStyle(androidx.compose.ui.text.SpanStyle(color = Midnight.okText, fontWeight = FontWeight.Bold)) { append("$ ") }
                withStyle(androidx.compose.ui.text.SpanStyle(color = nameColor, fontWeight = FontWeight.SemiBold)) { append(line.name) }
                append("  ")
                append(line.text)
            },
            modifier = Modifier.weight(1f),
            style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.bodyL, lineHeight = 22.sp),
        )
    }
}

@Composable
private fun Pill(words: String, chosen: Boolean, onClick: () -> Unit) {
    BasicText(
        words,
        style = TextStyle(fontFamily = AppFonts.sans, color = if (chosen) Midnight.onChosen else Midnight.text, fontSize = Type.body, fontWeight = FontWeight.Medium),
        modifier = Modifier
            .background(if (chosen) Midnight.chosenFill else Midnight.surface3, RoundedCornerShape(20.dp))
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = Space.x4, vertical = Space.x3),
    )
}
