package test.pkg

import com.android.tools.lint.detector.api.Detector
import com.android.tools.lint.detector.api.Issue
import com.android.tools.lint.detector.api.JavaContext
import com.android.tools.lint.detector.api.Location

// Real lint also reports the spelling messages and the strings it evaluates from a `val`;
// greenlight does not.
class GapDetector : Detector() {
    fun go(context: JavaContext, issue: Issue, location: Location) {
        context.report(issue, location, "Is this ok")
        context.report(issue, location, "Recieve the message")
        val local = "Local someCamelCase here"
        context.report(issue, location, local)
        context.report(issue, location, "Reported by both.")
    }
}
