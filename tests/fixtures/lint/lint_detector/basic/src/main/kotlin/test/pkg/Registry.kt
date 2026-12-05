package test.pkg

import com.android.tools.lint.client.api.IssueRegistry
import com.android.tools.lint.detector.api.Issue

class MyRegistry : IssueRegistry() {
    override val issues: List<Issue> get() = listOf(MyDetector.ISSUE, TOP)
}

object Objects {
    val X = Issue.create(id = "inObject", briefDescription = "in object.", explanation = "y", category = com.android.tools.lint.detector.api.Category.CORRECTNESS, priority = 1, severity = com.android.tools.lint.detector.api.Severity.ERROR, implementation = com.android.tools.lint.detector.api.Implementation(MyDetector::class.java, com.android.tools.lint.detector.api.Scope.JAVA_FILE_SCOPE))
}
