// The show's timers on the phone (plan 5.23): the show plan and its run, the reminder, the
// focus ring with its desk sign, and the break.
package dev.projectcontrol.deck.phone

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import dev.projectcontrol.deck.link.ToPc
import dev.projectcontrol.deck.ui.BREAK_MINUTES
import dev.projectcontrol.deck.ui.Cue
import dev.projectcontrol.deck.ui.ClockReminder
import dev.projectcontrol.deck.ui.FocusRun
import dev.projectcontrol.deck.ui.MAX_CLOCK_REMINDERS
import dev.projectcontrol.deck.ui.callNow
import dev.projectcontrol.deck.ui.decodeClockReminders
import dev.projectcontrol.deck.ui.encodeClockReminders
import dev.projectcontrol.deck.ui.focusForCall
import dev.projectcontrol.deck.ui.remindersDue
import dev.projectcontrol.deck.ui.Part
import dev.projectcontrol.deck.ui.PlanRun
import dev.projectcontrol.deck.ui.breakScene
import dev.projectcontrol.deck.ui.cueBetween
import dev.projectcontrol.deck.ui.decodePlan
import dev.projectcontrol.deck.ui.encodePlan
import dev.projectcontrol.deck.ui.focusLeft
import dev.projectcontrol.deck.ui.obsScenes
import dev.projectcontrol.deck.ui.partLeft
import dev.projectcontrol.deck.ui.reminderBetween
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.longOrNull

class ShowPart(
    private val outbox: Outbox,
    private val pace: Pace,
    private val keep: PhoneKeep,
    /** OBS's state now, as the PC last sent it. */
    private val state: () -> JsonObject?,
    /** A note in the deck's top line. */
    private val note: (String) -> Unit = {},
    private val buzz: () -> Unit = {},
    /** The phone's own time of day, in minutes from midnight; -1 when it can't say. */
    private val minuteOfDay: () -> Int = { -1 },
) {
    /** The show plan (module 52), kept on this phone, and the run in progress. */
    var plan: List<Part> by mutableStateOf(decodePlan(keep.plan))
        private set
    var planRun: PlanRun? by mutableStateOf(null)
        private set
    var reminder: Int by mutableStateOf(keep.reminder)
        private set
    /** This phone's clock, a tick a second while the plan or a reminder runs. */
    var clock: Long by mutableStateOf(pace.now())
        private set
    /** The focus ring (module 57): the block running, and Done? once it ended. */
    var focus: FocusRun? by mutableStateOf(null)
        private set
    var focusAsk by mutableStateOf(false)
        private set
    /** The desk sign follows focus blocks (module 57): a choice on the focus page, kept here. */
    var signFollows: Boolean by mutableStateOf(keep.signFollows)
        private set
    /** Reminders by the clock (final design): shown on this phone, never as a pop-up on the PC. */
    var clockReminders: List<ClockReminder> by mutableStateOf(decodeClockReminders(keep.clockReminders))
        private set
    private var lastMinute = -1
    private var remindingSince = 0L
    private var ticking = false

    private val planTick = object : Task {
        override fun run() {
            val before = clock
            val now = pace.now()
            clock = now
            planRun?.let { run ->
                when (cueBetween(partLeft(plan, run, before), partLeft(plan, run, now))) {
                    Cue.OneMinute -> { buzz(); note("1 minute left") }
                    Cue.TimeUp -> { buzz(); note("Time's up") }
                    null -> {}
                }
            }
            // A call on the PC holds focus, and lets it go when the call ends
            focus?.let { running ->
                val held = focusForCall(running, callNow(state()) != null, now)
                if (held != running) {
                    focus = held
                    note(if (held.pausedLeft != null) "Focus paused for the call" else "Focus is back")
                }
            }
            val minute = minuteOfDay()
            for (due in remindersDue(clockReminders, lastMinute, minute)) {
                buzz()
                note(due.words.ifBlank { "Reminder" })
            }
            lastMinute = minute
            val block = focus
            if (block != null && focusLeft(block, now) <= 0) {
                focus = null
                // Done? once per focus block, quietly: no sound, no buzz. A break just ends.
                focusAsk = !block.isBreak
                if (!block.isBreak) sendDeskSign("Free")
            }
            if (reminderBetween(remindingSince, reminder, before, now)) {
                buzz()
                note("Reminder")
            }
            ticking = needsTicks()
            if (ticking) pace.later(1000, this)
        }
    }

    /** Tick once a second while the plan or a reminder runs; one tick at a time. */
    fun keepTicking() {
        clock = pace.now()
        if (ticking || !needsTicks()) return
        ticking = true
        pace.later(1000, planTick)
    }

    private fun needsTicks() = planRun != null || reminder > 0 || focus != null || clockReminders.isNotEmpty()

    /** Add a reminder by the clock; the same time twice keeps the newer words. */
    fun addClockReminder(at: Int, words: String) {
        if (at !in 0 until 24 * 60) return
        val kept = clockReminders.filter { it.at != at } + ClockReminder(at, words.trim().take(60))
        clockReminders = kept.sortedBy { it.at }.take(MAX_CLOCK_REMINDERS)
        keep.clockReminders = encodeClockReminders(clockReminders)
        lastMinute = minuteOfDay()
        keepTicking()
    }

    fun removeClockReminder(at: Int) {
        clockReminders = clockReminders.filter { it.at != at }
        keep.clockReminders = encodeClockReminders(clockReminders)
    }

    fun startFocus(minutes: Int) {
        focusAsk = false
        focus = FocusRun(minutes, pace.now())
        sendDeskSign("Focus")
        keepTicking()
    }

    fun takeBreak() {
        focusAsk = false
        focus = FocusRun(BREAK_MINUTES, pace.now(), isBreak = true)
        keepTicking()
    }

    fun stopFocus() {
        if (focus?.isBreak == false) sendDeskSign("Free")
        focusAsk = false
        focus = null
    }

    fun chooseSignFollows(on: Boolean) {
        signFollows = on
        keep.signFollows = on
    }

    /** Tell the PC the desk sign phones' sign; quiet unless it went wrong. */
    fun putUpSign(sign: String) = sendDeskSign(sign, always = true)

    private fun sendDeskSign(sign: String, always: Boolean = false) {
        if (!signFollows && !always) return
        outbox.sendQuietly(ToPc.DeskSign(sign))
    }

    /** The plan lives on the PC (0.62.0), so every phone and plan key agrees. */
    fun changePlan(parts: List<Part>) {
        plan = parts
        keep.plan = encodePlan(parts)
        sendPlan(parts)
    }

    private fun sendPlan(parts: List<Part>) {
        outbox.send(ToPc.Plan(Json.parseToJsonElement(encodePlan(parts))))
    }

    /** The PC's plan, from the deck. A plan made on this phone before the PC kept one goes to the PC once. */
    fun followPlan(parts: JsonArray?) {
        val fromPc = decodePlan(parts?.toString())
        if (fromPc.isEmpty() && plan.isNotEmpty() && !keep.planSent) {
            keep.planSent = true
            sendPlan(plan)
            return
        }
        keep.planSent = true
        plan = fromPc
        keep.plan = encodePlan(fromPc)
    }

    /** The part the PC says runs, timed on this phone's clock from how long it has run. */
    fun followPlanRun(run: JsonObject?) {
        val index = (run?.get("index") as? JsonPrimitive)?.intOrNull
        val gone = (run?.get("for") as? JsonPrimitive)?.longOrNull
        if (index == null || gone == null) {
            planRun = null
            return
        }
        val startedAt = pace.now() - gone
        val before = planRun
        // The same part: keep the start it had, unless the PC's says otherwise by more than a moment
        if (before == null || before.index != index || kotlin.math.abs(before.startedAt - startedAt) > 1500) {
            planRun = PlanRun(index, startedAt)
        }
    }

    fun startPlan() {
        if (plan.isEmpty()) return
        outbox.send(ToPc.PlanStart)
    }

    fun nextPart() {
        outbox.send(ToPc.PlanNext)
    }

    fun stopPlan() {
        outbox.send(ToPc.PlanStop)
    }

    fun chooseReminder(every: Int) {
        reminder = every
        keep.reminder = every
        remindingSince = pace.now()
        keepTicking()
    }

    /** Break: the scene on air before it, so I'm back can put it back. A break key's
     *  break is the PC's: its scene comes from the state. */
    private var ownBreakFrom: String? by mutableStateOf(null)
    val breakFrom: String?
        get() = (state()?.get("breakFrom") as? JsonPrimitive)?.contentOrNull ?: ownBreakFrom

    fun planBreak() {
        val brb = breakScene(obsScenes(state())) ?: return
        val onAir = (state()?.get("scene") as? JsonPrimitive)?.contentOrNull ?: return
        if (onAir == brb) return
        ownBreakFrom = onAir
        putSceneOnAir(brb)
    }

    fun planBack() {
        if ((state()?.get("breakFrom") as? JsonPrimitive)?.contentOrNull != null) {
            outbox.send(ToPc.Break)
        } else {
            ownBreakFrom?.let(::putSceneOnAir)
        }
        ownBreakFrom = null
    }

    /** The plan's scene goes on air through OBS; the deck shows it once OBS says so. */
    private fun putSceneOnAir(scene: String) {
        outbox.send(ToPc.Scene(scene))
    }

    /** The plan's timer is this phone's own: its time runs on, and the ticks start again
     *  with the next state from the PC. */
    fun linkGone() {
        ticking = false
    }
}
