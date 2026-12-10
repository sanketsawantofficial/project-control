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
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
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
        LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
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
        if (pinned != null) {
            Row(
                Modifier.padding(top = 8.dp).fillMaxWidth().background(Midnight.surface2, RoundedCornerShape(Radius.s)).padding(start = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(Modifier.weight(1f)) {
                    BasicText(t("Pinned"), style = TextStyle(color = Midnight.text3, fontSize = Type.caption))
                    Line(pinned)
                }
                Pill(t("Unpin"), false) { onPin(null) }
            }
        }
        val hold = held
        if (hold != null) {
            Row(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                BasicText(hold.name, modifier = Modifier.weight(1f), maxLines = 1, style = TextStyle(color = Midnight.text2, fontSize = Type.label))
                Pill(t("Pin"), false) { onPin(hold); held = null }
                Pill(t("Hide"), false) { onHide(hold); held = null; justHid = true }
                Pill(t("Mark"), false) { onMark(); held = null }
                Pill(t("Cancel"), false) { held = null }
            }
        } else if (justHid && hidden.isNotEmpty()) {
            Row(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                BasicText(t("Hidden on this phone"), modifier = Modifier.weight(1f), style = TextStyle(color = Midnight.text2, fontSize = Type.label))
                Pill(t("Undo"), false) { onUndoHide(); justHid = false }
            }
        }
        LazyColumn(Modifier.weight(1f).padding(top = 8.dp), state = list, verticalArrangement = Arrangement.spacedBy(6.dp)) {
            if (shown.isEmpty()) {
                item {
                    BasicText(
                        t(if (lines.isEmpty()) "Waiting for chat…" else "Nothing here yet"),
                        style = TextStyle(color = Midnight.text2, fontSize = Type.body),
                    )
                }
            }
            items(shown.size) { index ->
                val line = shown[index]
                Row(
                    Modifier
                        .fillMaxWidth()
                        .semantics { onLongClick(label = "Pin or hide") { held = line; true } }
                        .pointerInput(line) { detectTapGestures(onLongPress = { held = line }) },
                ) { Line(line) }
            }
        }
    }
}

@Composable
private fun Line(line: ChatLine) {
    val nameColor = line.color.takeIf { it.length == 7 }?.let { Color(("FF" + it.drop(1)).toLong(16)) } ?: Midnight.link
    Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        BasicText(chatTag(line.platform), style = TextStyle(color = Midnight.text2, fontSize = Type.caption))
        if (line.paid) BasicText("$", style = TextStyle(color = Midnight.okText, fontSize = Type.label, fontWeight = FontWeight.Bold))
        BasicText(line.name, style = TextStyle(color = nameColor, fontSize = Type.bodyL, fontWeight = FontWeight.SemiBold))
        BasicText(line.text, style = TextStyle(color = Midnight.text, fontSize = Type.bodyL))
    }
}

@Composable
private fun Pill(words: String, chosen: Boolean, onClick: () -> Unit) {
    BasicText(
        words,
        style = TextStyle(color = if (chosen) Midnight.bg else Midnight.text, fontSize = Type.body, fontWeight = FontWeight.Medium),
        modifier = Modifier
            .background(if (chosen) Midnight.accent else Midnight.surface3, RoundedCornerShape(20.dp))
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 12.dp),
    )
}
