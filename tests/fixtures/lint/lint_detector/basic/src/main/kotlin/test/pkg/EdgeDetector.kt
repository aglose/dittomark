package test.pkg

import com.android.tools.lint.detector.api.Category
import com.android.tools.lint.detector.api.Detector
import com.android.tools.lint.detector.api.Implementation
import com.android.tools.lint.detector.api.Issue
import com.android.tools.lint.detector.api.JavaContext
import com.android.tools.lint.detector.api.Location
import com.android.tools.lint.detector.api.ResourceXmlDetector
import com.android.tools.lint.detector.api.Scope
import com.android.tools.lint.detector.api.Severity
import com.android.tools.lint.detector.api.XmlContext
import org.w3c.dom.Element

class EdgeDetector : ResourceXmlDetector() {
    override fun visitElement(context: XmlContext, element: Element) {
        val location: Location = context.getLocation(element)
        context.report(ISSUE, element, location, "Ends with etc.")
        context.report(ISSUE, element, location, "Two sentences. Both here.")
        context.report(ISSUE, element, location, "Really? Yes.")
        context.report(ISSUE, element, location, "Quoted `a ?` and a ? mark")
        context.report(ISSUE, element, location, "A value < 2 or > 3")
        context.report(ISSUE, element, location, "Compare a<b>c")
        context.report(ISSUE, element, location, "Words (in parentheses) are fine")
        context.report(ISSUE, element, location, "Use x.y(z) or (not) this")
        context.report(ISSUE, element, location, "An iOS or eBay or aBc or XmlParser name")
        context.report(ISSUE, element, location, "A getId and setValueNow pair")
        context.report(ISSUE, element, location, "Mail mailto:a@b.com or http://developer.android.com/x.")
        context.report(ISSUE, element, location, "See (https://issuetracker.google.com/issues/123456789) now")
        context.report(ISSUE, element, location, "Both https://example.org/a and http://example.net/b here")
        context.report(ISSUE, element, location, "Escaped ${'$'}name and ${"$"}other fooBar")
        context.report(ISSUE, element, location, """Raw fooBar here""")
        context.report(ISSUE, element, location, "Trimmed fooBar here.".trimIndent())
        context.report(ISSUE, element, location, "Wrapped fooBar " +
            "across two lines.")
        context.report(ISSUE, location, "Three arguments fooBar")
        //noinspection LintImplTextFormat
        context.report(ISSUE, element, location, "Suppressed fooBar")
        context.report(ISSUE, element, location, "")
        context.report(ISSUE, element, location, ".")
    }

    @Suppress("LintImplTextFormat")
    fun quiet(context: JavaContext, location: Location) {
        context.report(ISSUE, location, "Suppressed bazQux.")
        println("quiet")
    }

    fun PrintTarget.go() {
        println("member")
    }

    class PrintTarget {
        fun println(s: String) {}
        fun f() {
            println("own")
        }
    }

    companion object {
        private val IMPL = Implementation(EdgeDetector::class.java, Scope.RESOURCE_FILE_SCOPE)

        @JvmField
        val ISSUE = Issue.create(
            id = "Lowercase_only",
            briefDescription = "A summary",
            explanation = """
                Introduction:
                the colon above makes this a new line.
                - one
                - two
                (1) three
                (a.2) four
                1. five
                ```
                preformatted line
                another
                ```
                Done, see http://medium.com/androiddevelopers/post and https://medium.com/other
                """,
            category = Category.CORRECTNESS,
            priority = 5,
            severity = Severity.WARNING,
            implementation = IMPL,
            moreInfo = "developer.android.com/guide",
        ).addMoreInfo("ftp://developer.android.com/x").addMoreInfo("http://www.corp.google.com/y")

        //noinspection LintImplIdFormat
        val OTHER = Issue.create("bad", "A summary", "Words", Category.CORRECTNESS, 5, Severity.WARNING, IMPL)

        val PREFIXED = Issue.create("com.example.goodId", "A summary", "Words", Category.CORRECTNESS, 5, Severity.WARNING, IMPL)
    }
}
