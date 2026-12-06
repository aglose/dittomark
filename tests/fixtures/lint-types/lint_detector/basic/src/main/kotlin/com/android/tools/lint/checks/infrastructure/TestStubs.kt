package com.android.tools.lint.checks.infrastructure
class TestFile {
    fun indented(): TestFile = this
}
class TestLintTask {
    fun files(vararg files: TestFile): TestLintTask = this
    fun projects(vararg files: TestFile): TestLintTask = this
    fun run(): TestLintResult = TestLintResult()
}
class TestLintResult {
    fun expect(expectedText: String): TestLintResult = this
}
fun kotlin(source: String): TestFile = TestFile()
fun java(source: String): TestFile = TestFile()
fun xml(to: String, source: String): TestFile = TestFile()
fun gradle(source: String): TestFile = TestFile()
