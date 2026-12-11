// Conformance cases for the P-stdlib rows: Scope functions, preconditions, lazy, Pair / Triple / Map.Entry / IndexedValue
//
// Run ONCE with the real Kotlin runtime by tools/rulesrc/stdlib-conformance.sh; the output is
// scope.out (committed beside this file, never hand-edited). `src/rulesrc/stdlib/conformance.rs`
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
    t("let.1") { 5.let { it + 1 } }
    t("let.string") { "abc".let { it.length } }
    t("let.safe") { (null as String?)?.let { it.length } }
    t("let.safe.value") { ("abc" as String?)?.let { it.length } }
    t("let.returns.lambda.result") { 5.let { "x" } }
    t("let.nested") { 1.let { a -> 2.let { b -> a + b } } }
    t("let.unit") { 5.let { } }
    t("also.1") { run { val l = mutableListOf<Int>(); val r = 5.also { l.add(it) }; listOf(r, l) } }
    t("also.returns.receiver") { "abc".also { it.length } }
    t("apply.1") { mutableListOf(1).apply { add(2) } }
    t("apply.this") { mutableListOf(1).apply { this.add(2) } }
    t("apply.string.builder") { StringBuilder().apply { append("a"); append("b") }.toString() }
    t("apply.returns.receiver") { "abc".apply { length } }
    t("run.ext") { 5.run { this + 1 } }
    t("run.ext.string") { "abc".run { length } }
    t("run.top") { run { 7 } }
    t("run.top.block") { run { val x = 3; x * 2 } }
    t("run.ext.safe") { (null as String?)?.run { length } }
    t("with.1") { with("abc") { length } }
    t("with.list") { with(mutableListOf(1)) { add(2); this } }
    t("with.value") { with(5) { this + 1 } }
    t("takeIf.yes") { 5.takeIf { it > 3 } }
    t("takeIf.no") { 5.takeIf { it > 9 } }
    t("takeIf.safe") { "abc".takeIf { it.isNotEmpty() }?.length }
    t("takeUnless.yes") { 5.takeUnless { it > 9 } }
    t("takeUnless.no") { 5.takeUnless { it > 3 } }
    t("repeat.1") { run { val l = mutableListOf<Int>(); repeat(3) { l.add(it) }; l } }
    t("repeat.zero") { run { val l = mutableListOf<Int>(); repeat(0) { l.add(it) }; l } }
    t("repeat.neg") { run { val l = mutableListOf<Int>(); repeat(-2) { l.add(it) }; l } }
    t("require.ok") { require(true) }
    t("require.fail") { require(false) }
    t("require.fail.message") { require(false) { "bad" } }
    t("require.lazy.message") { run { val l = mutableListOf<Int>(); require(true) { l.add(1); "x" }; l } }
    t("check.ok") { check(true) }
    t("check.fail") { check(false) }
    t("check.fail.message") { check(false) { "bad" } }
    t("requireNotNull.1") { requireNotNull("a" as String?) }
    t("requireNotNull.null") { requireNotNull(null as String?) }
    t("requireNotNull.null.message") { requireNotNull(null as String?) { "m" } }
    t("checkNotNull.1") { checkNotNull("a" as String?) }
    t("checkNotNull.null") { checkNotNull(null as String?) }
    t("checkNotNull.null.message") { checkNotNull(null as String?) { "m" } }
    t("error.1") { error("boom") }
    t("TODO.0") { TODO() }
    t("TODO.message") { TODO("later") }
    t("lazy.value") { lazy { 5 }.value }
    t("lazy.string") { lazy { "a" + "b" }.value }
    t("lazy.deferred") { run { val l = mutableListOf<Int>(); val z = lazy { l.add(1); 5 }; val a = l.size; z.value; z.value; listOf(a, l.size) } }
    t("lazy.null.result") { lazy { null as String? }.value }
    u("println.1") { println("x") }
    u("println.0") { println() }
    u("print.1") { print("x") }
    u("runCatching.top") { runCatching { 1 } }
    u("runCatching.ext") { 5.runCatching { this } }
    t("pair.ctor") { Pair(1, "a") }
    t("pair.to") { 1 to "a" }
    t("pair.first") { Pair(1, "a").first }
    t("pair.second") { Pair(1, "a").second }
    t("pair.component1") { Pair(1, "a").component1() }
    t("pair.component2") { Pair(1, "a").component2() }
    t("pair.toList") { Pair(1, 2).toList() }
    t("pair.equals") { Pair(1, "a") == Pair(1, "a") }
    t("pair.not.equals") { Pair(1, "a") == Pair(1, "b") }
    t("pair.nested") { (1 to (2 to 3)) }
    t("pair.null") { Pair(null, 1) }
    t("pair.to.chain") { 1 to 2 to 3 }
    t("pair.to.list") { listOf(1 to "a", 2 to "b") }
    t("triple.ctor") { Triple(1, "a", 2.5) }
    t("triple.first") { Triple(1, "a", 2.5).first }
    t("triple.second") { Triple(1, "a", 2.5).second }
    t("triple.third") { Triple(1, "a", 2.5).third }
    t("triple.component1") { Triple(1, "a", 2.5).component1() }
    t("triple.component2") { Triple(1, "a", 2.5).component2() }
    t("triple.component3") { Triple(1, "a", 2.5).component3() }
    t("triple.toList") { Triple(1, 2, 3).toList() }
    t("triple.equals") { Triple(1, 2, 3) == Triple(1, 2, 3) }
    t("entry.key") { mapOf(1 to "a").entries.first().key }
    t("entry.value") { mapOf(1 to "a").entries.first().value }
    t("entry.component1") { mapOf(1 to "a").entries.first().component1() }
    t("entry.component2") { mapOf(1 to "a").entries.first().component2() }
    t("entry.show") { mapOf(1 to "a").entries.first() }
    t("indexed.index") { listOf("a").withIndex().first().index }
    t("indexed.value") { listOf("a").withIndex().first().value }
    t("indexed.component1") { listOf("a").withIndex().first().component1() }
    t("indexed.component2") { listOf("a").withIndex().first().component2() }
    t("indexed.show") { listOf("a").withIndex().first() }
}
