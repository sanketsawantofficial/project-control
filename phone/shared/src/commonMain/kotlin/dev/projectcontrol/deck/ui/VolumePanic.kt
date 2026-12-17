// Panic from both volume buttons (flow review item 43): press volume up and volume down
// together, while this app is on screen, and Panic runs as from its button (asking first
// if Panic asks first). One button alone still changes the volume as usual, so the chord
// may nudge the volume one step up and one down. Off until the person turns it on in
// Look › While live. Android gives an app its volume buttons only while it is open.
package dev.projectcontrol.deck.ui

/** How close together the two buttons must go down to count as one press. */
const val VOLUME_CHORD_MS = 400L

/** Watches the two volume buttons for both pressed at once. Times are the phone's own
 *  clock in milliseconds; each chord fires once, until both are let go. */
class VolumeChord(private val window: Long = VOLUME_CHORD_MS) {
    private var upAt: Long? = null
    private var downAt: Long? = null
    private var fired = false

    /** A button went down (`up`: volume up). True when this makes the chord. */
    fun pressed(up: Boolean, at: Long): Boolean {
        if (up) upAt = at else downAt = at
        val other = if (up) downAt else upAt
        if (fired || other == null || at - other > window) return false
        fired = true
        return true
    }

    /** A button was let go: the next chord needs both pressed again. */
    fun released(up: Boolean) {
        if (up) upAt = null else downAt = null
        if (upAt == null && downAt == null) fired = false
    }
}
