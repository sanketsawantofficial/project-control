// Report a problem (plan 10.5): the same questions as the PC app and GitHub's form. The
// report goes only where the person picks in Android's share sheet; nothing is sent by itself.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

const val REPORT_DID = "What did you do?"
const val REPORT_HAPPENED = "What happened?"

/** The report as text. `log`: this phone's own log, or null to leave it out. */
fun problemReport(did: String, happened: String, app: String, version: String, phone: String, log: String?): String = buildString {
    fun said(words: String) = words.trim().ifEmpty { "(left empty)" }
    append("$REPORT_DID\n${said(did)}\n\n$REPORT_HAPPENED\n${said(happened)}\n\n")
    append("Where?\nThe phone app\n\nVersion\n$app $version on $phone\n")
    if (log != null) append("\nError report\n${log.trim()}\n")
}

@Composable
internal fun ReportProblem(onReport: (String, String, Boolean) -> Unit) {
    var open by rememberSaveable { mutableStateOf(false) }
    var did by rememberSaveable { mutableStateOf("") }
    var happened by rememberSaveable { mutableStateOf("") }
    var withLog by rememberSaveable { mutableStateOf(true) }
    Row(Modifier.padding(top = Space.x2)) { Chip("Report a problem", open) { open = !open } }
    if (!open) return
    Column(Modifier.padding(top = Space.x3), verticalArrangement = Arrangement.spacedBy(Space.x3)) {
        BasicText(t("Nothing is sent by itself: you pick where the report goes. Leave out passwords and stream keys."), style = TextRole.muted)
        ReportBox(REPORT_DID, did) { did = it }
        ReportBox(REPORT_HAPPENED, happened) { happened = it }
        SwitchRow("Add this phone's log", withLog, "What the app noted: when it joined and dropped. Never chat or keys.") { withLog = it }
        // One main button, once there is something to say
        if (happened.isNotBlank()) Button("Share the report", Midnight.accent, Midnight.onAccent) { onReport(did, happened, withLog) }
    }
}

/** A question with a box of a few lines under it. */
@Composable
private fun ReportBox(question: String, value: String, onChange: (String) -> Unit) {
    val words = t(question)
    Column(verticalArrangement = Arrangement.spacedBy(Space.x2)) {
        BasicText(words, style = TextRole.label)
        BasicTextField(
            value,
            onChange,
            modifier = Modifier.fillMaxWidth().heightIn(min = 88.dp)
                .semantics { contentDescription = words }
                .background(Midnight.surface1, Shapes.s)
                .border(1.dp, Midnight.line2, Shapes.s)
                .padding(Space.x3),
            textStyle = TextRole.bodyL,
            cursorBrush = SolidColor(Midnight.accent),
        )
    }
}
