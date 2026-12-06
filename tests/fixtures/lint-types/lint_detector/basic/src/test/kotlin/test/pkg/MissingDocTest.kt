/*
 * Copyright (C) 2024 The Android Open Source Project
 */
package test.pkg

import com.android.tools.lint.checks.infrastructure.*

annotation class MyTest

class OtherRunner {
    fun files(vararg files: TestFile): OtherRunner = this
}

class MissingDocTest {
    fun lint(): TestLintTask = TestLintTask()

    @MyTest
    fun testDollarEscapes() {
        lint().files(
            kotlin(
                """
                val a = "${"$"}"
                val b = "${'$'}"
                """
            ),
            java(
                """
                String c = "${'$'}";
                """
            ),
            xml(
                "res/values/strings.xml",
                """
                <string name="x">${"$"}</string>
                """
            ),
            kotlin(
                """
                val ok = "＄"
                """
            ),
            kotlin(
                """
                val indentedNotChecked = "${"$"}"
                """
            ).indented()
        ).run().expect("No warnings.")
        OtherRunner().files(kotlin("""val ignored = "${"$"}""""))
    }

    fun testSecond() {
        lint().projects(
            gradle(
                """
                def x = "${"$"}"
                """
            )
        ).run().expect("No warnings.")
    }

    @Suppress("LintImplDollarEscapes")
    fun testSuppressedDollar() {
        lint().files(kotlin("""val s = "${"$"}"""")).run().expect("No warnings.")
    }
}
