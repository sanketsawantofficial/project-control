package dev.projectcontrol.deck.ui

import kotlin.test.Test
import kotlin.test.assertContains
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class ReportTest {
    @Test
    fun aReportHasTheWordsTheVersionAndTheLogOnlyWhenAsked() {
        val report = problemReport("Tapped Mic", " It stayed red ", "App", "1.2.3", "Android 14", "10:00  Joined")
        assertTrue(report.startsWith("$REPORT_DID\nTapped Mic\n\n$REPORT_HAPPENED\nIt stayed red\n"), report)
        assertContains(report, "App 1.2.3 on Android 14")
        assertContains(report, "10:00  Joined")
        assertFalse("Joined" in problemReport("", "Froze", "App", "1.2.3", "Android 14", null))
    }

    @Test
    fun theQuestionsAreTheOnesOnGithubsForm() {
        val form = java.io.File("../../.github/ISSUE_TEMPLATE/problem.yml").readText()
        for (question in listOf(REPORT_DID, REPORT_HAPPENED, "Where?", "Version", "Error report")) assertContains(form, "label: $question")
    }
}
