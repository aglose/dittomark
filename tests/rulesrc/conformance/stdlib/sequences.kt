// Conformance cases for the P-stdlib rows: kotlin.sequences: lazy operators, terminal operators, and the generators
//
// Run ONCE with the real Kotlin runtime by tools/rulesrc/stdlib-conformance.sh; the output is
// sequences.out (committed beside this file, never hand-edited). `src/rulesrc/stdlib/conformance.rs`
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
    t("sequenceOf.1") { sequenceOf(1, 2, 3).toList() }
    t("sequenceOf.empty") { sequenceOf<Int>().toList() }
    t("sequenceOf.show") { sequenceOf(1, 2) }
    t("emptySequence.1") { emptySequence<Int>().toList() }
    t("generateSequence.take") { generateSequence(1) { it + 1 }.take(3).toList() }
    t("generateSequence.ends") { generateSequence(1) { if (it < 3) it + 1 else null }.toList() }
    t("generateSequence.null.seed") { generateSequence(null as Int?) { it }.toList() }
    t("generateSequence.lazy") { run { val l = mutableListOf<Int>(); val s = generateSequence(1) { l.add(it); it + 1 }; s.take(3).toList(); l } }
    t("generateSequence.first") { generateSequence(1) { it * 2 }.first { it > 100 } }
    t("generateSequence.filter.take") { generateSequence(1) { it + 1 }.filter { it % 3 == 0 }.take(3).toList() }
    u("sequence.builder") { sequence { yield(1) }.toList() }
    t("lazy.map") { run { val l = mutableListOf<Int>(); val s = sequenceOf(1, 2, 3).map { l.add(it); it * 2 }; l.size } }
    t("lazy.map.consumed") { run { val l = mutableListOf<Int>(); val s = sequenceOf(1, 2, 3).map { l.add(it); it * 2 }; s.toList(); l.size } }
    t("lazy.take.short.circuits") { run { val l = mutableListOf<Int>(); sequenceOf(1, 2, 3, 4).map { l.add(it); it }.take(2).toList(); l } }
    t("lazy.first.short.circuits") { run { val l = mutableListOf<Int>(); sequenceOf(1, 2, 3, 4).map { l.add(it); it }.first { it > 1 }; l } }
    t("lazy.interleaved") { run { val l = mutableListOf<String>(); sequenceOf(1, 2).map { l.add("m" + it); it }.filter { l.add("f" + it); true }.toList(); l } }
    t("lazy.reiterate") { run { val l = mutableListOf<Int>(); val s = sequenceOf(1, 2).map { l.add(it); it }; s.toList(); s.toList(); l } }
    t("lazy.any.short.circuits") { run { val l = mutableListOf<Int>(); sequenceOf(1, 2, 3).map { l.add(it); it }.any { it == 1 }; l } }
    t("lazy.takeWhile") { run { val l = mutableListOf<Int>(); sequenceOf(1, 2, 3, 4).map { l.add(it); it }.takeWhile { it < 3 }.toList(); l } }
    t("lazy.contains.short.circuits") { run { val l = mutableListOf<Int>(); sequenceOf(1, 2, 3).map { l.add(it); it }.contains(2); l } }
    t("show.map") { sequenceOf(1).map { it } }
    t("show.filter") { sequenceOf(1).filter { true } }
    t("show.sorted") { sequenceOf(3, 1, 2).sorted() }
    t("show.sortedBy") { sequenceOf(3, 1, 2).sortedBy { it } }
    t("show.sortedDescending") { sequenceOf(3, 1, 2).sortedDescending() }
    t("show.sortedByDescending") { sequenceOf(3, 1, 2).sortedByDescending { it } }
    t("show.zip") { sequenceOf(1).zip(sequenceOf(2)) }
    t("show.zipWithNext") { sequenceOf(1, 2).zipWithNext() }
    t("show.flatten") { sequenceOf(listOf(1)).flatten() }
    t("show.mapIndexed") { sequenceOf(1).mapIndexed { i, x -> x + i } }
    t("show.mapIndexedNotNull") { sequenceOf(1).mapIndexedNotNull { i, x -> x + i } }
    t("show.filterIndexed") { sequenceOf(1).filterIndexed { i, x -> true } }
    t("show.distinctBy") { sequenceOf(1).distinctBy { it } }
    t("show.chunked") { sequenceOf(1, 2, 3).chunked(2) }
    t("show.asSequence") { sequenceOf(1).asSequence() }
    t("show.list.asSequence") { listOf(1).asSequence() }
    t("show.take") { sequenceOf(1).take(1) }
    t("show.drop") { sequenceOf(1).drop(1) }
    t("show.takeWhile") { sequenceOf(1).takeWhile { true } }
    t("show.dropWhile") { sequenceOf(1).dropWhile { true } }
    t("show.distinct") { sequenceOf(1).distinct() }
    t("show.withIndex") { sequenceOf(1).withIndex() }
    t("show.filterNot") { sequenceOf(1).filterNot { true } }
    t("show.filterNotNull") { sequenceOf(1).filterNotNull() }
    t("show.filterIsInstance") { sequenceOf(1).filterIsInstance<Int>() }
    t("show.mapNotNull") { sequenceOf(1).mapNotNull { it } }
    t("show.flatMap") { sequenceOf(1).flatMap { listOf(it) } }
    t("any.pred") { sequenceOf(1, 2, 3).any { it > 2 } }
    t("any.noarg") { sequenceOf<Int>().any() }
    t("all.pred") { sequenceOf(1, 2, 3).all { it > 0 } }
    t("none.pred") { sequenceOf(1, 2, 3).none { it > 5 } }
    t("none.noarg") { sequenceOf(1).none() }
    t("count.noarg") { sequenceOf(1, 2, 3).count() }
    t("count.pred") { sequenceOf(1, 2, 3, 4).count { it % 2 == 0 } }
    t("first.1") { sequenceOf(4, 5).first() }
    t("first.pred") { sequenceOf(4, 5, 6).first { it > 4 } }
    t("first.empty") { sequenceOf<Int>().first() }
    t("firstOrNull.1") { sequenceOf<Int>().firstOrNull() }
    t("firstOrNull.pred") { sequenceOf(4, 5, 6).firstOrNull { it > 4 } }
    t("find.1") { sequenceOf(4, 5, 6).find { it > 4 } }
    t("last.1") { sequenceOf(4, 5, 6).last() }
    t("last.pred") { sequenceOf(4, 5, 6).last { it < 6 } }
    t("last.empty") { sequenceOf<Int>().last() }
    t("lastOrNull.1") { sequenceOf(4, 5).lastOrNull() }
    t("lastOrNull.empty") { sequenceOf<Int>().lastOrNull() }
    t("findLast.1") { sequenceOf(4, 5, 6).findLast { it < 6 } }
    t("single.1") { sequenceOf(4).single() }
    t("single.many") { sequenceOf(4, 5).single() }
    t("single.empty") { sequenceOf<Int>().single() }
    t("singleOrNull.1") { sequenceOf(4).singleOrNull() }
    t("singleOrNull.many") { sequenceOf(4, 5).singleOrNull() }
    t("contains.1") { sequenceOf(1, 2).contains(2) }
    t("contains.no") { sequenceOf(1, 2).contains(3) }
    t("contains.in") { 2 in sequenceOf(1, 2) }
    t("indexOf.1") { sequenceOf("a", "b", "a").indexOf("a") }
    t("indexOf.none") { sequenceOf("a").indexOf("z") }
    t("lastIndexOf.1") { sequenceOf("a", "b", "a").lastIndexOf("a") }
    t("indexOfFirst.1") { sequenceOf(1, 2, 3, 4).indexOfFirst { it > 2 } }
    t("indexOfLast.1") { sequenceOf(1, 2, 3, 4).indexOfLast { it < 3 } }
    t("firstNotNullOfOrNull.1") { sequenceOf("a", "bb").firstNotNullOfOrNull { if (it.length > 1) it.length else null } }
    t("elementAt.1") { sequenceOf(1, 2, 3).elementAt(2) }
    t("elementAt.oob") { sequenceOf(1, 2, 3).elementAt(3) }
    t("elementAtOrNull.1") { sequenceOf(1, 2, 3).elementAtOrNull(2) }
    t("elementAtOrNull.oob") { sequenceOf(1, 2, 3).elementAtOrNull(3) }
    t("forEach.1") { run { val l = mutableListOf<Int>(); sequenceOf(1, 2, 3).forEach { l.add(it * 2) }; l } }
    t("forEachIndexed.1") { run { val l = mutableListOf<String>(); sequenceOf("a", "b").forEachIndexed { i, s -> l.add(i.toString() + s) }; l } }
    t("map.1") { sequenceOf(1, 2, 3).map { it * 2 }.toList() }
    t("mapNotNull.1") { sequenceOf(1, 2, 3, 4).mapNotNull { if (it % 2 == 0) it else null }.toList() }
    t("mapIndexed.1") { sequenceOf("a", "b").mapIndexed { i, s -> s + i }.toList() }
    t("mapIndexedNotNull.1") { sequenceOf("a", "b", "c").mapIndexedNotNull { i, s -> if (i != 1) s else null }.toList() }
    t("flatMap.1") { sequenceOf(1, 2).flatMap { listOf(it, it * 10) }.toList() }
    t("flatMap.sequences") { sequenceOf(1, 2).flatMap { sequenceOf(it, it) }.toList() }
    t("flatMap.lazy") { run { val l = mutableListOf<Int>(); sequenceOf(1, 2, 3).flatMap { l.add(it); listOf(it, it) }.take(1).toList(); l } }
    t("flatten.1") { sequenceOf(listOf(1), listOf(2, 3)).flatten().toList() }
    t("flatten.sequences") { sequenceOf(sequenceOf(1), sequenceOf(2)).flatten().toList() }
    t("filter.1") { sequenceOf(1, 2, 3, 4).filter { it % 2 == 0 }.toList() }
    t("filterNot.1") { sequenceOf(1, 2, 3, 4).filterNot { it % 2 == 0 }.toList() }
    t("filterIndexed.1") { sequenceOf("a", "b", "c").filterIndexed { i, _ -> i != 1 }.toList() }
    t("filterIsInstance.1") { sequenceOf(1, "a", 2).filterIsInstance<String>().toList() }
    t("filterNotNull.1") { sequenceOf(1, null, 2).filterNotNull().toList() }
    t("withIndex.1") { sequenceOf("a", "b").withIndex().toList() }
    t("withIndex.map") { sequenceOf("a", "b").withIndex().map { it.index }.toList() }
    t("take.1") { sequenceOf(1, 2, 3).take(2).toList() }
    t("take.over") { sequenceOf(1, 2, 3).take(10).toList() }
    t("take.zero") { sequenceOf(1, 2, 3).take(0).toList() }
    t("take.neg") { sequenceOf(1, 2, 3).take(-1) }
    t("drop.1") { sequenceOf(1, 2, 3).drop(1).toList() }
    t("drop.over") { sequenceOf(1, 2, 3).drop(10).toList() }
    t("drop.neg") { sequenceOf(1, 2, 3).drop(-1) }
    t("takeWhile.1") { sequenceOf(1, 2, 3, 1).takeWhile { it < 3 }.toList() }
    t("dropWhile.1") { sequenceOf(1, 2, 3, 1).dropWhile { it < 3 }.toList() }
    t("toList.1") { sequenceOf(3, 1).toList() }
    t("toMutableList.1") { run { val l = sequenceOf(1).toMutableList(); l.add(2); l } }
    t("toSet.1") { sequenceOf(3, 1, 3).toSet() }
    t("toMutableSet.1") { run { val s = sequenceOf(1, 1).toMutableSet(); s.add(2); s } }
    t("toMap.1") { sequenceOf(1 to "a", 2 to "b").toMap() }
    t("distinct.1") { sequenceOf(3, 1, 3, 2, 1).distinct().toList() }
    t("distinctBy.1") { sequenceOf("a", "bb", "c").distinctBy { it.length }.toList() }
    t("sorted.1") { sequenceOf(3, 1, 2).sorted().toList() }
    t("sortedDescending.1") { sequenceOf(3, 1, 2).sortedDescending().toList() }
    t("sortedBy.1") { sequenceOf("bb", "a", "cc").sortedBy { it.length }.toList() }
    t("sortedByDescending.1") { sequenceOf("bb", "a", "cc").sortedByDescending { it.length }.toList() }
    t("joinToString.0") { sequenceOf(1, 2, 3).joinToString() }
    t("joinToString.sep") { sequenceOf(1, 2, 3).joinToString("-") }
    t("joinToString.limit") { sequenceOf(1, 2, 3, 4).joinToString(limit = 2) }
    t("joinToString.transform") { sequenceOf(1, 2).joinToString { "x" + it } }
    t("fold.1") { sequenceOf(1, 2, 3).fold(0) { acc, x -> acc + x } }
    t("reduce.1") { sequenceOf(1, 2, 3, 4).reduce { acc, x -> acc * x } }
    t("reduce.empty") { sequenceOf<Int>().reduce { acc, x -> acc + x } }
    t("reduceOrNull.1") { sequenceOf<Int>().reduceOrNull { acc, x -> acc + x } }
    t("sum.1") { sequenceOf(1, 2, 3).sum() }
    t("sum.double") { sequenceOf(1.5, 2.5).sum() }
    u("sum.empty") { sequenceOf<Int>().sum() }
    t("sumOf.1") { sequenceOf(1, 2, 3).sumOf { it * 2 } }
    t("maxOrNull.1") { sequenceOf(3, 9, 2).maxOrNull() }
    t("minOrNull.1") { sequenceOf(3, 9, 2).minOrNull() }
    t("max.1") { sequenceOf(3, 9, 2).max() }
    t("max.empty") { sequenceOf<Int>().max() }
    t("min.1") { sequenceOf(3, 9, 2).min() }
    t("maxByOrNull.1") { sequenceOf("a", "ccc", "bb").maxByOrNull { it.length } }
    t("minByOrNull.1") { sequenceOf("aa", "c", "bb").minByOrNull { it.length } }
    t("maxBy.1") { sequenceOf("a", "ccc", "bb").maxBy { it.length } }
    t("minBy.1") { sequenceOf("aa", "c", "bb").minBy { it.length } }
    t("maxOfOrNull.1") { sequenceOf("a", "ccc", "bb").maxOfOrNull { it.length } }
    t("maxOfOrNull.empty") { emptySequence<String>().maxOfOrNull { it.length } }
    t("minOfOrNull.1") { sequenceOf("a", "ccc", "bb").minOfOrNull { it.length } }
    t("minOfOrNull.empty") { emptySequence<String>().minOfOrNull { it.length } }
    t("maxOf.1") { sequenceOf("a", "ccc", "bb").maxOf { it.length } }
    t("minOf.1") { sequenceOf("aa", "c", "bb").minOf { it.length } }
    t("groupBy.1") { sequenceOf(1, 2, 3, 4, 5).groupBy { it % 2 } }
    t("groupBy.value") { sequenceOf("a", "bb", "c").groupBy({ it.length }, { it.uppercase() }) }
    t("associate.1") { sequenceOf("a", "bb").associate { it to it.length } }
    t("associateBy.1") { sequenceOf("a", "bb", "cc").associateBy { it.length } }
    t("associateWith.1") { sequenceOf("a", "bb").associateWith { it.length } }
    t("partition.1") { sequenceOf(1, 2, 3, 4).partition { it % 2 == 0 } }
    t("chunked.1") { sequenceOf(1, 2, 3, 4, 5).chunked(2).toList() }
    t("chunked.transform") { sequenceOf(1, 2, 3, 4, 5).chunked(2) { it.sum() }.toList() }
    t("zip.1") { sequenceOf(1, 2, 3).zip(sequenceOf("a", "b")).toList() }
    t("zip.transform") { sequenceOf(1, 2).zip(sequenceOf(10, 20)) { a, b -> a + b }.toList() }
    t("zipWithNext.1") { sequenceOf(1, 2, 4).zipWithNext().toList() }
    t("zipWithNext.transform") { sequenceOf(1, 2, 4).zipWithNext { a, b -> b - a }.toList() }
    t("asSequence.1") { sequenceOf(1, 2).asSequence().toList() }
    t("chain.1") { listOf(1, 2, 3, 4, 5, 6).asSequence().filter { it % 2 == 0 }.map { it * it }.take(2).toList() }
    t("chain.strings") { listOf("a", "bb", "ccc").asSequence().map { it.length }.sum() }
    t("chain.sorted.first") { listOf(3, 1, 2).asSequence().sorted().first() }
    t("iterate.twice") { run { val s = listOf(1, 2).asSequence().map { it * 2 }; s.toList() + s.toList() } }
}
