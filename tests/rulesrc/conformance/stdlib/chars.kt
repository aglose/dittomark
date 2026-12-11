// Conformance cases for the P-stdlib rows: Char members (java.lang.Character classifications on UTF-16 units)
//
// Run ONCE with the real Kotlin runtime by tools/rulesrc/stdlib-conformance.sh; the output is
// chars.out (committed beside this file, never hand-edited). `src/rulesrc/stdlib/conformance.rs`
// parses the `t("id") { expr }` lines below, evaluates each expression through the builtin table
// with a fake Host, renders the value as `show` does, and compares it with the .out line.
// A `u(...)` case is not run here: the rows must REFUSE it (a stop), because the JVM's answer
// depends on static types a run-time value does not carry.

import kotlin.math.abs

fun esc(s: String): String {
    val sb = StringBuilder()
    for (c in s) {
        when {
            c == '\\' -> sb.append("\\\\")
            c == '"' -> sb.append("\\\"")
            c == '\n' -> sb.append("\\n")
            c == '\r' -> sb.append("\\r")
            c == '\t' -> sb.append("\\t")
            c.code in 0x20..0x7e -> sb.append(c)
            else -> sb.append("\\u" + c.code.toString(16).uppercase().padStart(4, '0'))
        }
    }
    return sb.toString()
}

fun show(v: Any?): String = when (v) {
    null -> "null"
    is String -> "\"" + esc(v) + "\""
    is Char -> "'" + esc(v.toString()) + "'"
    is Long -> v.toString() + "L"
    is Int, is Boolean, is Double -> v.toString()
    is Unit -> "Unit"
    is Map<*, *> -> "map{" + v.entries.joinToString(", ") { show(it.key) + "=" + show(it.value) } + "}"
    is Set<*> -> "set[" + v.joinToString(", ") { show(it) } + "]"
    is Iterable<*> -> "[" + v.joinToString(", ") { show(it) } + "]"
    is Pair<*, *> -> "(" + show(v.first) + ", " + show(v.second) + ")"
    is Triple<*, *, *> -> "(" + show(v.first) + ", " + show(v.second) + ", " + show(v.third) + ")"
    is Map.Entry<*, *> -> "entry(" + show(v.key) + ", " + show(v.value) + ")"
    is IndexedValue<*> -> "iv(" + v.index + ", " + show(v.value) + ")"
    is MatchResult -> "match(" + show(v.value) + ", " + v.range.first + ".." + v.range.last + ")"
    is Regex -> "regex(" + show(v.pattern) + ")"
    is Sequence<*> -> "SEQUENCE!"
    else -> v.toString()
}

fun t(id: String, f: () -> Any?) {
    try {
        println("$id: " + show(f()))
    } catch (e: Throwable) {
        println("$id: !" + e.javaClass.simpleName)
    }
}

@Suppress("UNUSED_PARAMETER")
fun u(id: String, f: () -> Any?) {}

fun main() {
    t("isLetter.ascii") { 'a'.isLetter() }
    t("isLetter.digit") { '1'.isLetter() }
    t("isLetter.underscore") { '_'.isLetter() }
    t("isLetter.accent") { 'é'.isLetter() }
    t("isLetter.cyrillic") { 'Ж'.isLetter() }
    t("isLetter.combining") { 'ͅ'.isLetter() }
    t("isLetter.lone.surrogate") { '\uD83D'.isLetter() }
    t("isLetter.ordinal") { 'ª'.isLetter() }
    t("isDigit.ascii") { '5'.isDigit() }
    t("isDigit.letter") { 'a'.isDigit() }
    t("isDigit.arabic") { '٣'.isDigit() }
    t("isDigit.fraction") { '½'.isDigit() }
    t("isLetterOrDigit.1") { '5'.isLetterOrDigit() }
    t("isLetterOrDigit.2") { 'x'.isLetterOrDigit() }
    t("isLetterOrDigit.3") { '-'.isLetterOrDigit() }
    t("isLetterOrDigit.fraction") { '½'.isLetterOrDigit() }
    t("isUpperCase.1") { 'A'.isUpperCase() }
    t("isUpperCase.2") { 'a'.isUpperCase() }
    t("isUpperCase.digit") { '1'.isUpperCase() }
    t("isUpperCase.sigma") { 'Σ'.isUpperCase() }
    t("isUpperCase.roman") { 'Ⅰ'.isUpperCase() }
    t("isUpperCase.title") { 'ǅ'.isUpperCase() }
    t("isLowerCase.1") { 'a'.isLowerCase() }
    t("isLowerCase.2") { 'A'.isLowerCase() }
    t("isLowerCase.sharp.s") { 'ß'.isLowerCase() }
    t("isLowerCase.ordinal") { 'ª'.isLowerCase() }
    t("isLowerCase.roman") { 'ⅰ'.isLowerCase() }
    t("isWhitespace.space") { ' '.isWhitespace() }
    t("isWhitespace.newline") { '\n'.isWhitespace() }
    t("isWhitespace.nbsp") { ' '.isWhitespace() }
    t("isWhitespace.zero.width") { '​'.isWhitespace() }
    t("isWhitespace.letter") { 'a'.isWhitespace() }
    t("isWhitespace.ideographic") { '　'.isWhitespace() }
    t("isWhitespace.fs") { '\u001C'.isWhitespace() }
    t("uppercaseChar.1") { 'a'.uppercaseChar() }
    t("uppercaseChar.sharp.s") { 'ß'.uppercaseChar() }
    t("uppercaseChar.dz") { 'ǆ'.uppercaseChar() }
    t("uppercaseChar.dotless.i") { 'ı'.uppercaseChar() }
    t("uppercaseChar.digit") { '1'.uppercaseChar() }
    t("uppercaseChar.lone.surrogate") { '\uD83D'.uppercaseChar() }
    t("lowercaseChar.1") { 'A'.lowercaseChar() }
    t("lowercaseChar.dotted.i") { 'İ'.lowercaseChar() }
    t("lowercaseChar.sigma") { 'Σ'.lowercaseChar() }
    t("lowercaseChar.accent") { 'É'.lowercaseChar() }
    t("uppercase.1") { 'a'.uppercase() }
    t("uppercase.sharp.s") { 'ß'.uppercase() }
    t("uppercase.ligature") { 'ﬁ'.uppercase() }
    t("lowercase.1") { 'A'.lowercase() }
    t("lowercase.dotted.i") { 'İ'.lowercase() }
    t("code.1") { 'a'.code }
    t("code.accent") { 'é'.code }
    t("code.surrogate") { '\uD83D'.code }
    t("digitToInt.1") { '7'.digitToInt() }
    t("digitToInt.letter") { 'a'.digitToInt() }
    u("digitToInt.arabic") { '٣'.digitToInt() }
    t("digitToIntOrNull.1") { '7'.digitToIntOrNull() }
    t("digitToIntOrNull.letter") { 'a'.digitToIntOrNull() }
    u("digitToIntOrNull.arabic") { '٣'.digitToIntOrNull() }
    t("isSurrogate.1") { '\uD83D'.isSurrogate() }
    t("isSurrogate.2") { 'a'.isSurrogate() }
    t("plus.int") { 'a'.plus(1) }
    t("plus.neg") { 'b'.plus(-1) }
    t("minus.int") { 'c'.minus(1) }
    t("minus.char") { 'c'.minus('a') }
}
