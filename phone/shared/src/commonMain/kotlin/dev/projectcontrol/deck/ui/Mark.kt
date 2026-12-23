package dev.projectcontrol.deck.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// Written by scripts/logo.mjs. The KreZ mark (plan 4.35, docs/design/logo/): a deck key whose
// outline opens at the bottom right, where the owner's KZ sits, with a shaded face and an
// orange status light, on the black tile; the same shapes as the PC. 40 dp and under draws
// the small version: a thicker outline, a bigger KZ, no light.
private fun p(d: String): Path = PathParser().parsePathString(d).toPath()

private class Look(
    val face: Path, val faceTop: Float, val faceBottom: Float,
    val frame: Path,
    val bar: Path, val barFrom: Float, val barTo: Float,
    val white: Path,
    val top: Path, val topFrom: Offset, val topTo: Offset,
    val leg: Path, val legFrom: Offset, val legTo: Offset,
    val light: Float, val lightAt: Offset,
)

private val big by lazy {
    Look(
        face = p("M140.44 79H371.56A61.44 61.44 0 0 1 433 140.44V371.56A61.44 61.44 0 0 1 371.56 433H140.44A61.44 61.44 0 0 1 79 371.56V140.44A61.44 61.44 0 0 1 140.44 79Z"), faceTop = 79f, faceBottom = 433f,
        frame = p("M448 261.51V140.44A76.44 76.44 0 0 0 371.56 64H140.44A76.44 76.44 0 0 0 64 140.44V371.56A76.44 76.44 0 0 0 140.44 448H151A15 15 0 0 0 151 418H140.44A46.44 46.44 0 0 1 94 371.56V140.44A46.44 46.44 0 0 1 140.44 94H371.56A46.44 46.44 0 0 1 418 140.44V261.51A15 15 0 0 0 448 261.51Z"),
        bar = p("M335.96 417.68H444.27L424.42 440.12Q420.97 444 414.93 444H344.16Q339.85 444 336.83 440.98L327.33 431.05Q326.04 429.33 327.76 427.6Z"), barFrom = 326.04f, barTo = 444.27f,
        white = p("M250.95 330.51H278.57L262.6 381.86L315.68 330.51H351.07L291.95 389.63L268.21 410.34L257.43 399.55L243.62 444H216ZM388.61 359.85H427.88L368.33 418.11H335.96Z"),
        top = p("M356.68 330.51H436.51Q446 330.51 441.68 340L427.88 358.13H329.06Z"), topFrom = Offset(446f, 330.51f), topTo = Offset(329.06f, 358.13f),
        leg = p("M293.24 391.35L338.98 444H297.99L269.51 411.64Z"), legFrom = Offset(269.51f, 391.35f), legTo = Offset(338.98f, 444f),
        light = 18f, lightAt = Offset(372f, 140f),
    )
}
private val small by lazy {
    Look(
        face = p("M129.04 58H382.96A71.04 71.04 0 0 1 454 129.04V382.96A71.04 71.04 0 0 1 382.96 454H129.04A71.04 71.04 0 0 1 58 382.96V129.04A71.04 71.04 0 0 1 129.04 58Z"), faceTop = 58f, faceBottom = 454f,
        frame = p("M478 269.84V129.04A95.04 95.04 0 0 0 382.96 34H129.04A95.04 95.04 0 0 0 34 129.04V382.96A95.04 95.04 0 0 0 129.04 478H144A24 24 0 0 0 144 430H129.04A47.04 47.04 0 0 1 82 382.96V129.04A47.04 47.04 0 0 1 129.04 82H382.96A47.04 47.04 0 0 1 430 129.04V269.84A24 24 0 0 0 478 269.84Z"),
        bar = p("M342.04 443.95H473.9L449.73 471.27Q445.53 476 438.18 476H352.02Q346.77 476 343.09 472.32L331.53 460.24Q329.96 458.14 332.06 456.04Z"), barFrom = 329.96f, barTo = 473.9f,
        white = p("M238.55 337.84H272.17L252.74 400.35L317.35 337.84H360.43L288.46 409.81L259.56 435.02L246.43 421.89L229.62 476H196ZM406.13 373.56H453.94L381.44 444.48H342.04Z"),
        top = p("M367.26 337.84H464.44Q476 337.84 470.75 349.4L453.94 371.46H333.64Z"), topFrom = Offset(476f, 337.84f), topTo = Offset(333.64f, 371.46f),
        leg = p("M290.03 411.91L345.72 476H295.81L261.14 436.6Z"), legFrom = Offset(261.14f, 411.91f), legTo = Offset(345.72f, 476f),
        light = 0f, lightAt = Offset.Zero,
    )
}
private val amber = Color(0xFFFFC21A)
private val red = Color(0xFFFF4D00)

// The Christmas hat, for each version of the mark, on the tile's own 512 board
private val hatOnBig by lazy {
    listOf(
        Color(0xFFD9443F) to p("M307 64.22C343.22 17.92 394.53 -17.2 444.99 -10.35C487.01 -4.57 517.14 32.93 505.74 83.59L484.64 80.89C485.69 63.51 479.7 51.93 471.22 45.93C469.76 74.26 461.88 101.97 452.14 128.85Z"),
        Color(0xFFB5322E) to p("M471.22 45.93C469.76 74.26 461.88 101.97 452.14 128.85L427.95 118.08C444.93 89.96 450.94 61.42 443.51 38.05C455.63 35.86 465.1 39.63 471.22 45.93Z"),
        Color(0xFF0C0C0E) to p("M322.52 44.38L456.5 104.03A32.59 32.59 0 0 1 429.99 163.58L296.01 103.93A32.59 32.59 0 0 1 322.52 44.38ZM461.89 81.91A32.59 32.59 0 1 1 521.44 108.42A32.59 32.59 0 1 1 461.89 81.91Z"),
        Color(0xFFF5F5F7) to p("M319.21 51.82L453.19 111.47A24.44 24.44 0 0 1 433.3 156.13L299.32 96.48A24.44 24.44 0 0 1 319.21 51.82ZM467.85 84.56A26.07 26.07 0 1 1 515.48 105.77A26.07 26.07 0 1 1 467.85 84.56Z"),
    )
}
private val hatOnSmall by lazy {
    listOf(
        Color(0xFFD9443F) to p("M311.73 34.73C353.61 -18.81 412.94 -59.42 471.28 -51.49C519.87 -44.81 554.71 -1.46 541.52 57.12L517.13 54C518.34 33.91 511.41 20.51 501.61 13.57C499.92 46.33 490.81 78.37 479.55 109.45Z"),
        Color(0xFFB5322E) to p("M501.61 13.57C499.92 46.33 490.81 78.37 479.55 109.45L451.58 97C471.21 64.49 478.17 31.49 469.57 4.46C483.59 1.94 494.54 6.3 501.61 13.57Z"),
        Color(0xFF0C0C0E) to p("M329.68 11.79L484.59 80.76A37.68 37.68 0 0 1 453.94 149.61L299.02 80.64A37.68 37.68 0 0 1 329.68 11.79ZM490.82 55.18A37.68 37.68 0 1 1 559.67 85.83A37.68 37.68 0 1 1 490.82 55.18Z"),
        Color(0xFFF5F5F7) to p("M325.84 20.39L480.76 89.36A28.26 28.26 0 0 1 457.77 141L302.85 72.03A28.26 28.26 0 0 1 325.84 20.39ZM497.71 58.24A30.15 30.15 0 1 1 552.79 82.76A30.15 30.15 0 1 1 497.71 58.24Z"),
    )
}

@Composable
internal fun Mark(size: Dp = 64.dp, label: String = "Logo") {
    val look = if (size <= 40.dp) small else big
    Canvas(Modifier.size(size).semantics { contentDescription = label }) {
        val w = this.size.width
        drawRoundRect(Color(0xFF0C0C0E), cornerRadius = CornerRadius(w * 14f / 64f))
        // The 512 board fills 82 % of the tile, centred
        val u = w * 0.82f / 512f
        translate(w * 0.09f, w * 0.09f) {
            scale(u, u, pivot = Offset.Zero) {
                drawPath(look.face, Brush.verticalGradient(listOf(Color(0xFF2B2833), Color(0xFF15141A)), startY = look.faceTop, endY = look.faceBottom))
                drawPath(look.frame, Color.White)
                if (look.light > 0f) drawCircle(Color(0xFFF7931E), radius = look.light, center = look.lightAt)
                drawPath(look.bar, Brush.horizontalGradient(0.42f to Color.White, 0.7f to Color(0xFFFFB13B), 1f to red, startX = look.barFrom, endX = look.barTo))
                drawPath(look.white, Color.White)
                drawPath(look.top, Brush.linearGradient(listOf(amber, red), start = look.topFrom, end = look.topTo))
                drawPath(look.leg, Brush.linearGradient(listOf(amber, red), start = look.legFrom, end = look.legTo))
            }
        }
    }
}

/** The hat over a mark of the same size, worn on its top right corner (plan 4.34). */
@Composable
internal fun MarkHat(size: Dp) {
    val hat = if (size <= 40.dp) hatOnSmall else hatOnBig
    Canvas(Modifier.size(size).clearAndSetSemantics { }) {
        val u = this.size.width / 512f
        scale(u, u, pivot = Offset.Zero) { for ((colour, path) in hat) drawPath(path, colour) }
    }
}
