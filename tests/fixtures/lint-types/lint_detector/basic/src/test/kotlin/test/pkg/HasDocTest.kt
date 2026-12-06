/*
 * Copyright (C) 2024 The Android Open Source Project
 */
package test.pkg

import com.android.tools.lint.checks.infrastructure.*

class HasDocTest {
    fun lint(): TestLintTask = TestLintTask()
    fun testDocumentationExample() {
        lint().files(kotlin("val ok = 1")).run().expect("No warnings.")
    }
}
