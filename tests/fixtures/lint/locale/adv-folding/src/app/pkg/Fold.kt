package app.pkg

import java.util.Locale
import java.util.Locale.getDefault

fun fold() {
    String.format("%" + -1 + "d", 1)
    String.format("%" + 0x1F, 1)
    String.format("%" + 1L + "f", 1)
    String.format("%" + true, 1)
    String.format("%" + 1u + "d", 1)
    String.format("%" + 1.5 + "f", 1)
    String.format("%" + 'd', 1)
    String.format("%" + '\'', 1)
    String.format("%${'d'}", 1)
    String.format("%${true}", 1)
    String.format("%${-2}e", 1)
    String.format("%" + ("d"), 1)
    String.format("%" + (1 + 2) + "d", 1)
    String.format("%" + (2147483647 + 1) + "d", 1)
    String.format("%" + (7 / 2) + "." + (7 % 4) + "f", 1)
    String.format("%" + (1 / 0) + "d", 1)
    String.format("%" + (3L * 2) + "d", 1)
    String.format("%" + 1e10, 1)
    String.format("%" + 1.0E-4, 1)
    String.format("%" + .5f + "f", 1)
    String.format("%" + 100.0 + "f", 1)
    String.format("%" + 0xFFFFFFFF + "d", 1)
    String.format("${1}", 1)
    String.format("${"%d"}", 1)
    String.format("${'%'}d", 1)
    String.format("%" + null, 1)
    String.format("%1_0d", 1)
    String.format("%" + 1_0 + "d", 1)
    String.format("%" + 0b11 + "d", 1)
    String.format("""
        %d
    """.trimIndent(), 1)
    String.format("""
        |%f
    """.trimMargin(), 1)
    String.format("""
        #%f
    """.trimMargin("#"), 1)
    String.format("""
        |%
        |d
    """.trimMargin(), 1)
    String.format("%\n  ".trimIndent() + "d", 1)
    String.format("%\n  ".trimMargin() + "d", 1)
    String.format("% ".trimIndent() + "d", 1)
    String.format(("  %".trimIndent()) + "e", 1)
    String.format("%d"?.trimIndent(), 1)
    String.format("%d".`trimIndent`(), 1)
    String.format("%d".trim(), 1)
    String.format(if (true) "%d" else "x", 1)
}

class Member {
    fun getDefault() = 1
    companion object {
        val m = getDefault()
    }
}

object Obj2 {
    val top = getDefault()
    fun inner() {
        fun getDefault() = 2
    }
}
