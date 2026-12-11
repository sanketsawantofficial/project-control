// Show plan and timers (module 52): the parts of a show with their minutes, kept on this
// phone. While it runs: time left in the part, a buzz at one minute left and at zero,
// Over by … in red after that, and Next (which puts the next part's scene on air, once
// OBS says so). A reminder can buzz every few minutes (drink water, look at chat).
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull

/** One part of the show: its name, its minutes, and the scene it goes on air with, if any. */
data class Part(val name: String, val minutes: Int, val scene: String? = null)

/** The plan running now: which part, and when it started (ms on this phone's clock). */
data class PlanRun(val index: Int, val startedAt: Long)

/** What buzzes: one minute left, or the part's time is up. */
enum class Cue { OneMinute, TimeUp }

/** Reminder choices, in minutes; 0 is Off. */
val REMINDERS = listOf(0, 15, 30, 60)

/** Time left in the running part, in ms; below zero, how far over it is. */
fun partLeft(plan: List<Part>, run: PlanRun, now: Long): Long {
    val part = plan.getOrNull(run.index) ?: return 0
    return part.minutes * 60_000L - (now - run.startedAt)
}

/** The cue crossed between two looks at the time left, if any. */
fun cueBetween(leftBefore: Long, leftNow: Long): Cue? = when {
    leftBefore > 0 && leftNow <= 0 -> Cue.TimeUp
    leftBefore > 60_000 && leftNow <= 60_000 -> Cue.OneMinute
    else -> null
}

/** Whether the reminder is due between two looks: every `every` minutes since `since`. */
fun reminderBetween(since: Long, every: Int, before: Long, now: Long): Boolean {
    if (every <= 0) return false
    val period = every * 60_000L
    return (now - since) / period > (before - since) / period
}

/** "12:05" left, or "Over by 1:20". */
fun leftWords(left: Long): String {
    val seconds = kotlin.math.abs(left) / 1000 + if (left > 0 && left % 1000 != 0L) 1 else 0
    val clock = "${seconds / 60}:${(seconds % 60).toString().padStart(2, '0')}"
    return if (left > 0) clock else "Over by $clock"
}

fun encodePlan(plan: List<Part>): String = JsonArray(
    plan.map { part ->
        JsonObject(
            buildMap {
                put("name", JsonPrimitive(part.name))
                put("minutes", JsonPrimitive(part.minutes))
                part.scene?.let { put("scene", JsonPrimitive(it)) }
            },
        )
    },
).toString()

fun decodePlan(text: String?): List<Part> = runCatching {
    (kotlinx.serialization.json.Json.parseToJsonElement(text ?: return emptyList()) as JsonArray).mapNotNull { item ->
        val part = item as? JsonObject ?: return@mapNotNull null
        Part(
            (part["name"] as? JsonPrimitive)?.contentOrNull.orEmpty().take(40),
            ((part["minutes"] as? JsonPrimitive)?.intOrNull ?: 5).coerceIn(1, 240),
            (part["scene"] as? JsonPrimitive)?.contentOrNull,
        )
    }
}.getOrDefault(emptyList())

@Composable
fun PlanPage(
    plan: List<Part>,
    run: PlanRun?,
    now: Long,
    scenes: List<String>,
    reminder: Int,
    onPlan: (List<Part>) -> Unit,
    onStart: () -> Unit,
    onNext: () -> Unit,
    onStop: () -> Unit,
    onReminder: (Int) -> Unit,
    modifier: Modifier,
    /** The scene on air before Break, while on a break. */
    breakFrom: String? = null,
    onBreak: () -> Unit = {},
    onBack: () -> Unit = {},
) {
    Column(modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        val brb = breakScene(scenes)
        if (breakFrom != null) {
            Row(
                Modifier.fillMaxWidth().background(Midnight.surface2, RoundedCornerShape(Radius.m)).padding(12.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                BasicText(t("On a break") + (brb?.let { ": $it" } ?: ""), modifier = Modifier.weight(1f), style = TextStyle(color = Midnight.text, fontSize = Type.bodyL))
                PlanButton(t("I'm back"), true, Modifier, onBack)
            }
        } else if (brb != null) {
            PlanButton(t("Break") + " → " + brb, false, Modifier.fillMaxWidth(), onBreak)
        }
        if (run != null) {
            val part = plan.getOrNull(run.index)
            val left = partLeft(plan, run, now)
            Column(
                Modifier.fillMaxWidth().background(if (left > 0) Midnight.surface2 else Midnight.liveLine, RoundedCornerShape(Radius.m)).padding(16.dp),
                verticalArrangement = Arrangement.spacedBy(4.dp),
            ) {
                BasicText("${run.index + 1}/${plan.size}  " + (part?.name ?: ""), style = TextStyle(color = Midnight.text2, fontSize = Type.body))
                BasicText(
                    if (left > 0) leftWords(left) else t("Over by") + " " + leftWords(left).removePrefix("Over by "),
                    modifier = Modifier.semantics { contentDescription = leftWords(left) },
                    style = TextStyle(color = if (left > 0) Midnight.text else Midnight.liveText, fontSize = Type.display, fontWeight = FontWeight.Bold),
                )
                plan.getOrNull(run.index + 1)?.let { following ->
                    BasicText(t("Next") + ": " + following.name + (following.scene?.let { " → $it" } ?: ""), style = TextStyle(color = Midnight.text2, fontSize = Type.body))
                }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                PlanButton(if (run.index + 1 < plan.size) t("Next") else t("Done"), true, Modifier.weight(1f), onNext)
                PlanButton(t("Stop"), false, Modifier.weight(1f), onStop)
            }
        } else {
            plan.forEachIndexed { index, part -> PartRow(part, scenes, { changed -> onPlan(plan.toMutableList().also { it[index] = changed }) }) { onPlan(plan - part) } }
            val partWord = t("Part")
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                PlanButton(t("Add a part"), false, Modifier.weight(1f)) { onPlan(plan + Part(partWord + " ${plan.size + 1}", 10)) }
                if (plan.isNotEmpty()) PlanButton(t("Start the show"), true, Modifier.weight(1f), onStart)
            }
        }
        BasicText(t("Reminder: a buzz every few minutes"), style = TextStyle(color = Midnight.text2, fontSize = Type.label))
        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            REMINDERS.forEach { every ->
                PlanButton(if (every == 0) t("Off") else "$every min", every == reminder, Modifier) { onReminder(every) }
            }
        }
    }
}

@Composable
private fun PartRow(part: Part, scenes: List<String>, onChange: (Part) -> Unit, onRemove: () -> Unit) {
    Column(Modifier.fillMaxWidth().background(Midnight.surface1, RoundedCornerShape(Radius.m)).padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            BasicTextField(
                part.name,
                { onChange(part.copy(name = it.take(40))) },
                modifier = Modifier.weight(1f).background(Midnight.surface2, RoundedCornerShape(Radius.s)).padding(12.dp),
                singleLine = true,
                textStyle = TextStyle(color = Midnight.text, fontSize = Type.bodyL),
                cursorBrush = SolidColor(Midnight.accent),
            )
            PlanButton("−", false, Modifier) { onChange(part.copy(minutes = (part.minutes - 1).coerceAtLeast(1))) }
            BasicText("${part.minutes} min", style = TextStyle(color = Midnight.text, fontSize = Type.bodyL))
            PlanButton("+", false, Modifier) { onChange(part.copy(minutes = (part.minutes + 1).coerceAtMost(240))) }
            PlanButton("✕", false, Modifier.semantics { contentDescription = "Remove" }, onRemove)
        }
        if (scenes.isNotEmpty()) {
            Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                PlanButton(t("No scene"), part.scene == null, Modifier) { onChange(part.copy(scene = null)) }
                scenes.forEach { scene -> PlanButton(scene, scene == part.scene, Modifier) { onChange(part.copy(scene = scene)) } }
            }
        }
    }
}

@Composable
private fun PlanButton(words: String, main: Boolean, modifier: Modifier, onClick: () -> Unit) {
    BasicText(
        words,
        style = TextStyle(color = if (main) Midnight.bg else Midnight.text, fontSize = Type.bodyL, fontWeight = FontWeight.Medium),
        modifier = modifier
            .heightIn(min = 44.dp)
            .background(if (main) Midnight.accent else Midnight.surface3, RoundedCornerShape(Radius.s))
            .clickable(role = Role.Button, onClick = onClick)
            .padding(horizontal = 16.dp, vertical = 12.dp),
    )
}

/** The scene Break puts on air: the first OBS scene called BRB, Break or Be right back. */
fun breakScene(scenes: List<String>): String? {
    val words = Regex("""\b(brb|break|be right back)\b""", RegexOption.IGNORE_CASE)
    return scenes.firstOrNull { words.containsMatchIn(it) }
}
