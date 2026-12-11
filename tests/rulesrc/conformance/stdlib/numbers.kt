// Conformance cases for the P-stdlib rows: Number conversions, coerce*, compareTo, ranges (until, downTo, step), toIntOrNull, minOf / maxOf
//
// Run ONCE with the real Kotlin runtime by tools/rulesrc/stdlib-conformance.sh; the output is
// numbers.out (committed beside this file, never hand-edited). `src/rulesrc/stdlib/conformance.rs`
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
    t("toInt.long") { 5L.toInt() }
    t("toInt.long.wrap") { 3000000000L.toInt() }
    t("toInt.long.neg.wrap") { (-3000000000L).toInt() }
    t("toInt.double") { 3.9.toInt() }
    t("toInt.double.neg") { (-3.9).toInt() }
    t("toInt.double.saturate") { 3000000000.0.toInt() }
    t("toInt.double.neg.saturate") { (-3000000000.0).toInt() }
    t("toInt.int") { 7.toInt() }
    t("toLong.int") { 5.toLong() }
    t("toLong.int.neg") { (-5).toLong() }
    t("toLong.double") { 5.9.toLong() }
    t("toDouble.int") { 5.toDouble() }
    t("toDouble.long") { 5L.toDouble() }
    t("toDouble.double") { 2.5.toDouble() }
    t("toChar.1") { 97.toChar() }
    t("toChar.wrap") { 65601.toChar() }
    t("coerceAtLeast.below") { 3.coerceAtLeast(5) }
    t("coerceAtLeast.above") { 7.coerceAtLeast(5) }
    t("coerceAtLeast.long") { 3L.coerceAtLeast(5L) }
    t("coerceAtLeast.double") { 1.5.coerceAtLeast(2.5) }
    t("coerceAtMost.below") { 3.coerceAtMost(5) }
    t("coerceAtMost.above") { 7.coerceAtMost(5) }
    t("coerceAtMost.long") { 7L.coerceAtMost(5L) }
    t("coerceIn.inside") { 2.coerceIn(1, 3) }
    t("coerceIn.above") { 5.coerceIn(1, 3) }
    t("coerceIn.below") { 0.coerceIn(1, 3) }
    t("coerceIn.empty") { 5.coerceIn(3, 1) }
    t("coerceIn.long") { 5L.coerceIn(1L, 3L) }
    t("compareTo.int") { 1.compareTo(2) }
    t("compareTo.int.equal") { 2.compareTo(2) }
    t("compareTo.int.greater") { 9.compareTo(2) }
    t("compareTo.long") { 5L.compareTo(3L) }
    t("compareTo.char") { 'a'.compareTo('c') }
    t("compareTo.char.greater") { 'z'.compareTo('a') }
    t("compareTo.bool") { true.compareTo(false) }
    t("compareTo.bool.less") { false.compareTo(true) }
    t("compareTo.double") { 1.5.compareTo(2.5) }
    t("compareTo.double.equal") { 1.5.compareTo(1.5) }
    t("until.1") { (1 until 4).toList() }
    t("until.empty") { (1 until 1).toList() }
    t("until.reversed.bounds") { (5 until 1).toList() }
    t("rangeTo.1") { (1..3).toList() }
    t("rangeTo.method") { (1.rangeTo(3)).toList() }
    t("rangeTo.empty") { (3..1).toList() }
    t("downTo.1") { (5 downTo 1).toList() }
    t("downTo.empty") { (1 downTo 5).toList() }
    t("step.1") { (1..10).step(3).toList() }
    t("step.infix") { ((1..10) step 3).toList() }
    t("step.exact") { (1..9).step(4).toList() }
    t("step.down") { (10 downTo 1).step(4).toList() }
    t("step.zero") { (1..5).step(0) }
    t("step.neg") { (1..5).step(-2) }
    t("reversed.range") { (1..4).reversed().toList() }
    t("reversed.until") { (1 until 4).reversed().toList() }
    t("range.first") { (3..8).first }
    t("range.last") { (3..8).last }
    t("range.last.step") { (1..10 step 3).last }
    t("range.step.prop") { (10 downTo 1 step 3).step }
    t("range.step.prop.default") { (1..3).step }
    t("range.contains") { (1..5).contains(3) }
    t("range.contains.no") { (1..5).contains(6) }
    t("range.in") { 3 in 1..5 }
    t("range.not.in") { 3 !in 1..5 }
    t("range.contains.step") { (1..10 step 3).contains(4) }
    t("range.contains.step.no") { (1..10 step 3).contains(5) }
    t("range.contains.down") { (10 downTo 1).contains(5) }
    t("range.isEmpty") { (1..0).isEmpty() }
    t("range.isEmpty.no") { (1..1).isEmpty() }
    t("range.count") { (1..10).count() }
    t("range.count.step") { (1..10 step 4).count() }
    t("range.toList") { (1..4).toList() }
    t("range.map") { (1..3).map { it * 2 } }
    t("range.filter") { (1..6).filter { it % 2 == 0 } }
    t("range.sum") { (1..4).sum() }
    t("range.any") { (1..4).any { it > 3 } }
    t("range.forEach") { run { val l = mutableListOf<Int>(); (1..3).forEach { l.add(it) }; l } }
    t("range.empty.first") { (1..0).first() }
    t("range.indices.list") { listOf("a", "b").indices.toList() }
    t("toIntOrNull.1") { "12".toIntOrNull() }
    t("toIntOrNull.neg") { "-12".toIntOrNull() }
    t("toIntOrNull.plus") { "+5".toIntOrNull() }
    t("toIntOrNull.empty") { "".toIntOrNull() }
    t("toIntOrNull.minus.only") { "-".toIntOrNull() }
    t("toIntOrNull.plus.only") { "+".toIntOrNull() }
    t("toIntOrNull.double") { "1.5".toIntOrNull() }
    t("toIntOrNull.big") { "99999999999".toIntOrNull() }
    t("toIntOrNull.max") { "2147483647".toIntOrNull() }
    t("toIntOrNull.over.max") { "2147483648".toIntOrNull() }
    t("toIntOrNull.min") { "-2147483648".toIntOrNull() }
    t("toIntOrNull.under.min") { "-2147483649".toIntOrNull() }
    t("toIntOrNull.space") { " 5".toIntOrNull() }
    t("toIntOrNull.zeros") { "0012".toIntOrNull() }
    t("toIntOrNull.letters") { "12a".toIntOrNull() }
    t("toIntOrNull.double.sign") { "--1".toIntOrNull() }
    u("toIntOrNull.arabic") { "٣".toIntOrNull() }
    t("toLongOrNull.1") { "123456789012".toLongOrNull() }
    t("toLongOrNull.bad") { "1.2".toLongOrNull() }
    t("toLongOrNull.max") { "9223372036854775807".toLongOrNull() }
    t("toLongOrNull.over") { "9223372036854775808".toLongOrNull() }
    t("toLongOrNull.min") { "-9223372036854775808".toLongOrNull() }
    t("toInt.string") { "42".toInt() }
    t("toInt.string.plus") { "+42".toInt() }
    t("toInt.string.bad") { "4x".toInt() }
    t("toInt.string.empty") { "".toInt() }
    t("toInt.string.big") { "3000000000".toInt() }
    t("toLong.string") { "3000000000".toLong() }
    t("toLong.string.bad") { "x".toLong() }
    t("minOf.int") { minOf(3, 5) }
    t("minOf.int.three") { minOf(3, 5, 1) }
    t("minOf.long") { minOf(2L, 1L) }
    t("minOf.string") { minOf("b", "a") }
    t("maxOf.int") { maxOf(3, 5) }
    t("maxOf.three") { maxOf(3, 5, 4) }
    t("maxOf.char") { maxOf('a', 'z') }
    t("abs.int") { abs(-5) }
    t("abs.long") { abs(-5L) }
    t("abs.min") { abs(-2147483648) }
    t("coerceAtMost.double") { 7.5.coerceAtMost(5.5) }
    t("coerceIn.double") { 7.5.coerceIn(1.5, 5.5) }
    t("coerceIn.double.below") { 0.5.coerceIn(1.5, 5.5) }
}
