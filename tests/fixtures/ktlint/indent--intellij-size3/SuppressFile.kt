@file:Suppress("ktlint:standard:indent")

package indent.suppress

class SuppressedByFile {
  val a = 1
      fun f() {
    println()
        }
}

val s = """
    text
        """.trimIndent()
