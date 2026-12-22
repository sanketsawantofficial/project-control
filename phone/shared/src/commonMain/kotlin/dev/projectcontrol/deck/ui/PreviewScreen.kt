// The Preview page (module 45): a small picture of what's on air, about every 2 s and
// only while the page is open; Preview first (OBS's Studio Mode) puts a scene in Preview,
// then On air sends it out. Every name here is what OBS confirmed.
package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicText
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull

/** OBS's Preview scene while Preview first is on ("" until OBS names one); null while it's off. */
fun previewScene(state: JsonObject?): String? {
    val preview = state?.get("preview") as? JsonPrimitive ?: return null
    return preview.contentOrNull?.takeIf { it.isNotEmpty() }
}

/** Preview first is on once OBS says Studio Mode is. */
fun previewFirstOn(state: JsonObject?): Boolean = (state?.get("studio") as? JsonPrimitive)?.contentOrNull == "true"

/** OBS's transition to on air, and the ones it has, as OBS says. */
fun obsTransition(state: JsonObject?): String? = (state?.get("transition") as? JsonPrimitive)?.contentOrNull?.takeIf { it.isNotEmpty() }

fun obsTransitions(state: JsonObject?): List<String> =
    (state?.get("transitions") as? JsonArray).orEmpty().mapNotNull { (it as? JsonPrimitive)?.contentOrNull }

/** Next: the scene after the one in Preview, in OBS's order, skipping the one on air. */
fun nextScene(scenes: List<String>, inPreview: String?, onAir: String): String? {
    if (scenes.isEmpty()) return null
    val from = scenes.indexOf(inPreview)
    for (step in 1..scenes.size) {
        val scene = scenes[(from + step).mod(scenes.size)]
        if (scene != onAir && scene != inPreview) return scene
    }
    return null
}

/** Every scene OBS has, in its order. */
fun obsScenes(state: JsonObject?): List<String> =
    (state?.get("scenes") as? JsonArray).orEmpty().mapNotNull { (it as? JsonPrimitive)?.contentOrNull }

@Composable
fun PreviewPage(
    state: JsonObject?,
    program: Pair<String, ImageBitmap>?,
    preview: Pair<String, ImageBitmap>?,
    onPreviewFirst: (Boolean) -> Unit,
    onPutInPreview: (String) -> Unit,
    onAir: () -> Unit,
    modifier: Modifier,
    onTransition: (String) -> Unit = {},
    /** Look › This phone › Scene pictures: off, no picture is asked for or shown. */
    pictures: Boolean = true,
) {
    val studio = previewFirstOn(state)
    val inPreview = previewScene(state)
    val onAirScene = (state?.get("scene") as? JsonPrimitive)?.contentOrNull.orEmpty()
    val previewShown: @Composable () -> Unit = {
        Picture(t("Preview") + ": " + (inPreview ?: "…"), preview?.takeIf { it.first == inPreview }?.second, live = false, pictures)
    }
    val onAirShown: @Composable () -> Unit = {
        Picture(t("On air") + ": " + onAirScene, program?.takeIf { it.first == onAirScene }?.second, live = true, pictures)
    }
    val note: @Composable () -> Unit = {
        BasicText(
            t(if (pictures) "A small picture about every 2 seconds, only while this page is open. It stays on your Wi-Fi." else "Scene pictures are off: Look › This phone."),
            style = TextRole.caption,
        )
    }
    val controls: @Composable () -> Unit = {
        Column(verticalArrangement = Arrangement.spacedBy(Space.x2)) {
            val scenes = obsScenes(state)
            LazyRow(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                nextScene(scenes, inPreview, onAirScene)?.let { next ->
                    item { Pill(t("Next") + " →", false) { onPutInPreview(next) } }
                }
                items(scenes.size) { index ->
                    val scene = scenes[index]
                    Pill(scene, scene == inPreview) { onPutInPreview(scene) }
                }
            }
            BasicText(
                t("On air") + " →",
                style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text, fontSize = Type.subtitle, fontWeight = FontWeight.Bold),
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = 56.dp)
                    .background(Midnight.live, Shapes.m)
                    .clickable(role = Role.Button, onClick = onAir)
                    .padding(Space.x4),
            )
            val transitions = obsTransitions(state)
            if (transitions.size > 1) {
                val current = obsTransition(state)
                BasicText(t("Transition"), style = TextRole.label)
                LazyRow(horizontalArrangement = Arrangement.spacedBy(Space.x2)) {
                    items(transitions.size) { index ->
                        val each = transitions[index]
                        Pill(each, each == current) { if (each != current) onTransition(each) }
                    }
                }
            }
        }
    }
    val first: @Composable () -> Unit = { SwitchRow("Preview first", studio) { on -> if (on != studio) onPreviewFirst(on) } }
    BoxWithConstraints(modifier) {
        // On its side a full-width picture would be taller than the screen: the pictures and
        // the controls sit side by side, so On air is always in sight
        val side = onItsSide(maxWidth.value.toInt(), maxHeight.value.toInt())
        Column(Modifier.fillMaxWidth().verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
            if (side) {
                Row(horizontalArrangement = Arrangement.spacedBy(Space.x3)) {
                    if (studio) Box(Modifier.weight(3f)) { previewShown() }
                    Box(Modifier.weight(3f)) { onAirShown() }
                    Column(Modifier.weight(if (studio) 4f else 3f), verticalArrangement = Arrangement.spacedBy(Space.x2)) {
                        first()
                        if (studio) controls() else note()
                    }
                }
                if (studio) note()
            } else {
                first()
                if (studio) { previewShown(); controls() }
                onAirShown()
                note()
            }
        }
    }
}

@Composable
private fun Picture(title: String, image: ImageBitmap?, live: Boolean, pictures: Boolean = true) {
    Column(verticalArrangement = Arrangement.spacedBy(Space.x1)) {
        BasicText(title, style = TextStyle(fontFamily = AppFonts.sans, color = if (live) Midnight.liveText else Midnight.text2, fontSize = Type.label, fontWeight = FontWeight.Medium))
        if (pictures) Box(
            Modifier.fillMaxWidth().aspectRatio(16f / 9f).clip(Shapes.s).background(Midnight.surface2),
            contentAlignment = Alignment.Center,
        ) {
            if (image != null) {
                Image(image, contentDescription = title, modifier = Modifier.fillMaxWidth(), contentScale = ContentScale.Fit)
            } else {
                BasicText(t("Waiting for a picture…"), style = TextStyle(fontFamily = AppFonts.sans, color = Midnight.text3, fontSize = Type.label))
            }
        }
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
