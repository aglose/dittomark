package c45

import java.io.File

class Test {
    private fun File.foo() {}
    private fun String.foo() {}

    fun bar(files: List<File>, strings: List<String>) {
        files.forEach { it.foo() }
        strings.forEach { it.foo() }
    }
}
