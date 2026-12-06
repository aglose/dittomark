/*
 * Copyright (C) 2020 The Android Open Source Project
 */
package test.pkg

import com.android.tools.lint.checks.infrastructure.*

class OldCopyrightTest {
    fun lint(): TestLintTask = TestLintTask()
    fun testOld() {
        lint().files(kotlin("val ok = 1")).run().expect("No warnings.")
    }
}
