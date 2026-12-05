package test.pkg

import com.android.tools.lint.detector.api.*
import org.jetbrains.uast.UCallExpression
import com.intellij.psi.PsiMethod

class MyDetector : Detector(), SourceCodeScanner {
    override fun getApplicableMethodNames(): List<String> = listOf("d")

    override fun visitMethodCall(context: JavaContext, node: UCallExpression, method: PsiMethod) {
        context.report(ISSUE, node, context.getLocation(node), "Do not call this method.")
        context.report(ISSUE, node, context.getLocation(node), "Use someCamelCase here")
        context.report(ISSUE, node, context.getLocation(node), "Is this fine ? Maybe")
        context.report(ISSUE, node, context.getLocation(node), "Call foo() instead")
        context.report(ISSUE, node, context.getLocation(node), "Add <uses-sdk> there")
        context.report(ISSUE, node, context.getLocation(node), "See http://b.android.com/12 for details")
        context.report(ISSUE, node, context.getLocation(node), message = "Named someCamelCase here")
        context.report(ISSUE, location = context.getLocation(node), message = "All named someCamelCase here", scope = node)
        context.report(ISSUE, node, context.getLocation(node), "Template ${node.methodName} someCamelCase")
        context.report(ISSUE, node, context.getLocation(node), "Has `someCamelCase` quoted otherCamelCase")
        context.report(ISSUE, node, context.getLocation(node), "Concat some" + "thing fooBar" + " tail")
        context.report(Incident(ISSUE, node, context.getLocation(node), "Incident someCamelCase"))
        println("debug")
        print("debug")
        System.out.println("debug")
    }

    companion object {
        private val IMPL = Implementation(MyDetector::class.java, Scope.JAVA_FILE_SCOPE)

        @JvmField
        val ISSUE = Issue.create(
            id = "badId",
            briefDescription = "lowercase summary.",
            explanation = """
                Some someCamelCase explanation that continues
                on the next line without a backslash.
                """.trimIndent(),
            moreInfo = "http://b.android.com/123",
            category = Category.CORRECTNESS,
            priority = 5,
            severity = Severity.WARNING,
            implementation = IMPL
        )

        @JvmField
        val ISSUE2 = Issue.create(
            "Has Space",
            "This summary is far too long to be a headline in any report at all really yes",
            """Explanation with a continuation\
            without space, see https://issuetracker.google.com/1234 and https://example.com/x or ftp://google.com/y""",
            Category.CORRECTNESS,
            5,
            Severity.WARNING,
            IMPL
        ).addMoreInfo("https://goo.gl/abc").addMoreInfo("https://developer.android.com/ok")

        @JvmField
        val ISSUE3 = Issue.create(
            id = "ThisIssueIdentifierIsMuchTooLongToBeAccepted",
            briefDescription = "Fine summary",
            explanation = """
                Line one that continues\
                here without space.

                A list:
                - one
                - two
                """,
            category = Category.CORRECTNESS,
            priority = 5,
            severity = Severity.WARNING,
            implementation = IMPL
        )

        @JvmField
        val ISSUE4 = Issue.create(
            id = "ALLCAPS",
            briefDescription = "Fine summary 2",
            explanation = "An android app that uses the Sdk.",
            category = Category.CORRECTNESS,
            priority = 5,
            severity = Severity.WARNING,
            implementation = IMPL
        )
    }
}

class Other {
    fun f() {
        println("not a detector")
        val x = com.android.tools.lint.detector.api.Issue.create(id = "bad", briefDescription = "x.", explanation = "y", category = Category.CORRECTNESS, priority = 1, severity = Severity.ERROR, implementation = Implementation(MyDetector::class.java, Scope.JAVA_FILE_SCOPE))
    }
}

val TOP = Issue.create(id = "topLevel", briefDescription = "top.", explanation = "y", category = Category.CORRECTNESS, priority = 1, severity = Severity.ERROR, implementation = Implementation(MyDetector::class.java, Scope.JAVA_FILE_SCOPE))
