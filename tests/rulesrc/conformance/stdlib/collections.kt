// Conformance cases for the P-stdlib rows: Iterable / Collection / List / Set extension functions, and the CharSequence variants of the same names
//
// Run ONCE with the real Kotlin runtime by tools/rulesrc/stdlib-conformance.sh; the output is
// collections.out (committed beside this file, never hand-edited). `src/rulesrc/stdlib/conformance.rs`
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
    t("any.pred") { listOf(1, 2, 3).any { it > 2 } }
    t("any.pred.no") { listOf(1, 2, 3).any { it > 5 } }
    t("any.noarg") { listOf(1).any() }
    t("any.noarg.empty") { emptyList<Int>().any() }
    t("all.pred") { listOf(1, 2, 3).all { it > 0 } }
    t("all.pred.no") { listOf(1, 2, 3).all { it > 1 } }
    t("all.empty") { emptyList<Int>().all { it > 1 } }
    t("none.pred") { listOf(1, 2, 3).none { it > 5 } }
    t("none.pred.no") { listOf(1, 2, 3).none { it > 2 } }
    t("none.noarg") { emptyList<Int>().none() }
    t("none.noarg.no") { listOf(1).none() }
    t("count.noarg") { listOf(1, 2, 3).count() }
    t("count.pred") { listOf(1, 2, 3, 4).count { it % 2 == 0 } }
    t("count.set") { setOf(1, 2, 2, 3).count() }
    t("first.1") { listOf(4, 5, 6).first() }
    t("first.pred") { listOf(4, 5, 6).first { it > 4 } }
    t("first.empty") { emptyList<Int>().first() }
    t("first.pred.none") { listOf(4, 5, 6).first { it > 9 } }
    t("first.set") { setOf(7, 8).first() }
    t("firstOrNull.1") { listOf(4, 5).firstOrNull() }
    t("firstOrNull.empty") { emptyList<Int>().firstOrNull() }
    t("firstOrNull.pred") { listOf(4, 5, 6).firstOrNull { it > 4 } }
    t("firstOrNull.pred.none") { listOf(4, 5, 6).firstOrNull { it > 9 } }
    t("find.1") { listOf(4, 5, 6).find { it > 4 } }
    t("find.none") { listOf(4, 5, 6).find { it > 9 } }
    t("last.1") { listOf(4, 5, 6).last() }
    t("last.pred") { listOf(4, 5, 6).last { it < 6 } }
    t("last.empty") { emptyList<Int>().last() }
    t("last.pred.none") { listOf(4, 5, 6).last { it > 9 } }
    t("last.set") { setOf(7, 8).last() }
    t("lastOrNull.1") { listOf(4, 5).lastOrNull() }
    t("lastOrNull.empty") { emptyList<Int>().lastOrNull() }
    t("lastOrNull.pred") { listOf(4, 5, 6).lastOrNull { it < 6 } }
    t("findLast.1") { listOf(4, 5, 6).findLast { it < 6 } }
    t("findLast.none") { listOf(4, 5, 6).findLast { it > 9 } }
    t("single.1") { listOf(4).single() }
    t("single.many") { listOf(4, 5).single() }
    t("single.empty") { emptyList<Int>().single() }
    t("single.pred") { listOf(4, 5, 6).single { it > 5 } }
    t("single.pred.many") { listOf(4, 5, 6).single { it > 4 } }
    t("single.pred.none") { listOf(4, 5, 6).single { it > 9 } }
    t("singleOrNull.1") { listOf(4).singleOrNull() }
    t("singleOrNull.many") { listOf(4, 5).singleOrNull() }
    t("singleOrNull.empty") { emptyList<Int>().singleOrNull() }
    t("singleOrNull.pred") { listOf(4, 5, 6).singleOrNull { it > 5 } }
    t("singleOrNull.pred.many") { listOf(4, 5, 6).singleOrNull { it > 4 } }
    t("contains.list") { listOf(1, 2).contains(2) }
    t("contains.list.no") { listOf(1, 2).contains(3) }
    t("contains.in") { 2 in listOf(1, 2) }
    t("contains.not.in") { 3 !in listOf(1, 2) }
    t("contains.set") { setOf("a", "b").contains("a") }
    t("contains.null") { listOf(1, null).contains(null) }
    t("contains.range.iterable") { (1..3).contains(2) }
    t("containsAll.1") { listOf(1, 2, 3).containsAll(listOf(1, 3)) }
    t("containsAll.no") { listOf(1, 2, 3).containsAll(listOf(1, 4)) }
    t("containsAll.empty") { listOf(1).containsAll(emptyList<Int>()) }
    t("indexOf.1") { listOf("a", "b", "a").indexOf("a") }
    t("indexOf.none") { listOf("a", "b").indexOf("z") }
    t("indexOf.set") { setOf("a", "b").indexOf("b") }
    t("lastIndexOf.1") { listOf("a", "b", "a").lastIndexOf("a") }
    t("lastIndexOf.none") { listOf("a").lastIndexOf("z") }
    t("indexOfFirst.1") { listOf(1, 2, 3, 4).indexOfFirst { it > 2 } }
    t("indexOfFirst.none") { listOf(1, 2).indexOfFirst { it > 5 } }
    t("indexOfLast.1") { listOf(1, 2, 3, 4).indexOfLast { it < 3 } }
    t("indexOfLast.none") { listOf(1, 2).indexOfLast { it > 5 } }
    t("firstNotNullOfOrNull.1") { listOf("a", "bb", "ccc").firstNotNullOfOrNull { if (it.length > 1) it.length else null } }
    t("firstNotNullOfOrNull.none") { listOf("a").firstNotNullOfOrNull { null as Int? } }
    t("get.1") { listOf(1, 2, 3).get(1) }
    t("get.oob") { listOf(1, 2, 3).get(3) }
    t("get.neg") { listOf(1, 2, 3).get(-1) }
    t("get.index") { listOf(1, 2, 3)[2] }
    t("get.index.oob") { listOf(1, 2, 3)[5] }
    t("getOrNull.1") { listOf(1, 2, 3).getOrNull(1) }
    t("getOrNull.oob") { listOf(1, 2, 3).getOrNull(3) }
    t("getOrNull.neg") { listOf(1, 2, 3).getOrNull(-1) }
    t("getOrElse.1") { listOf(1, 2, 3).getOrElse(1) { 9 } }
    t("getOrElse.oob") { listOf(1, 2, 3).getOrElse(7) { it * 2 } }
    t("elementAt.1") { listOf(1, 2, 3).elementAt(2) }
    t("elementAt.oob") { listOf(1, 2, 3).elementAt(3) }
    t("elementAt.set") { setOf(5, 6, 7).elementAt(1) }
    t("elementAt.set.oob") { setOf(5, 6).elementAt(2) }
    t("elementAtOrNull.1") { listOf(1, 2, 3).elementAtOrNull(2) }
    t("elementAtOrNull.oob") { listOf(1, 2, 3).elementAtOrNull(3) }
    t("elementAtOrNull.neg") { listOf(1, 2, 3).elementAtOrNull(-1) }
    t("component1.1") { listOf(1, 2, 3, 4, 5).component1() }
    t("component2.1") { listOf(1, 2, 3, 4, 5).component2() }
    t("component3.1") { listOf(1, 2, 3, 4, 5).component3() }
    t("component4.1") { listOf(1, 2, 3, 4, 5).component4() }
    t("component5.1") { listOf(1, 2, 3, 4, 5).component5() }
    t("component3.oob") { listOf(1, 2).component3() }
    t("size.list") { listOf(1, 2, 3).size }
    t("size.set") { setOf(1, 1, 2).size }
    t("size.empty") { emptyList<Int>().size }
    t("isEmpty.list") { emptyList<Int>().isEmpty() }
    t("isEmpty.list.no") { listOf(1).isEmpty() }
    t("isEmpty.set") { emptySet<Int>().isEmpty() }
    t("isNotEmpty.list") { listOf(1).isNotEmpty() }
    t("isNotEmpty.empty") { emptyList<Int>().isNotEmpty() }
    t("lastIndex.1") { listOf(1, 2, 3).lastIndex }
    t("lastIndex.empty") { emptyList<Int>().lastIndex }
    t("indices.1") { listOf("a", "b", "c").indices.toList() }
    t("indices.empty") { emptyList<Int>().indices.toList() }
    t("subList.1") { listOf(1, 2, 3, 4).subList(1, 3) }
    t("subList.empty") { listOf(1, 2, 3).subList(2, 2) }
    t("subList.oob") { listOf(1, 2, 3).subList(1, 4) }
    t("subList.reversed.bounds") { listOf(1, 2, 3).subList(2, 1) }
    t("forEach.1") { run { val l = mutableListOf<Int>(); listOf(1, 2, 3).forEach { l.add(it * 2) }; l } }
    t("forEachIndexed.1") { run { val l = mutableListOf<String>(); listOf("a", "b").forEachIndexed { i, s -> l.add(i.toString() + s) }; l } }
    t("onEach.1") { run { val l = mutableListOf<Int>(); val r = listOf(1, 2).onEach { l.add(it) }; r.size + l.size } }
    t("onEach.returns.receiver") { listOf(1, 2).onEach { } }
    t("map.1") { listOf(1, 2, 3).map { it * 2 } }
    t("map.set") { setOf(1, 2, 2).map { it + 1 } }
    t("map.empty") { emptyList<Int>().map { it * 2 } }
    t("mapNotNull.1") { listOf(1, 2, 3, 4).mapNotNull { if (it % 2 == 0) it * 10 else null } }
    t("mapIndexed.1") { listOf("a", "b").mapIndexed { i, s -> s + i } }
    t("mapIndexedNotNull.1") { listOf("a", "b", "c").mapIndexedNotNull { i, s -> if (i != 1) s else null } }
    t("flatMap.1") { listOf(1, 2, 3).flatMap { listOf(it, it * 10) } }
    t("flatMap.empty.inner") { listOf(1, 2).flatMap { emptyList<Int>() } }
    t("flatMap.set") { listOf(1, 2).flatMap { setOf(it) } }
    t("flatten.1") { listOf(listOf(1), listOf(2, 3), emptyList<Int>()).flatten() }
    t("flatten.sets") { listOf(setOf(1), setOf(2)).flatten() }
    t("filter.1") { listOf(1, 2, 3, 4).filter { it % 2 == 0 } }
    t("filter.set") { setOf(1, 2, 3).filter { it > 1 } }
    t("filterNot.1") { listOf(1, 2, 3, 4).filterNot { it % 2 == 0 } }
    t("filterIndexed.1") { listOf("a", "b", "c").filterIndexed { i, _ -> i != 1 } }
    t("filterIsInstance.1") { listOf(1, "a", 2, "b", null).filterIsInstance<String>() }
    t("filterIsInstance.int") { listOf(1, "a", 2L, 2.5).filterIsInstance<Int>() }
    t("filterIsInstance.number") { listOf(1, "a", 2L, 2.5).filterIsInstance<Number>() }
    t("filterNotNull.1") { listOf(1, null, 2, null).filterNotNull() }
    t("withIndex.1") { listOf("a", "b").withIndex().toList() }
    t("withIndex.map") { listOf("a", "b").withIndex().map { it.index.toString() + it.value } }
    t("withIndex.destructure") { listOf("a", "b").withIndex().map { (i, s) -> s + i } }
    t("take.1") { listOf(1, 2, 3).take(2) }
    t("take.over") { listOf(1, 2, 3).take(10) }
    t("take.zero") { listOf(1, 2, 3).take(0) }
    t("take.neg") { listOf(1, 2, 3).take(-1) }
    t("take.set") { setOf(1, 2, 3).take(2) }
    t("drop.1") { listOf(1, 2, 3).drop(1) }
    t("drop.over") { listOf(1, 2, 3).drop(10) }
    t("drop.neg") { listOf(1, 2, 3).drop(-1) }
    t("takeLast.1") { listOf(1, 2, 3).takeLast(2) }
    t("takeLast.over") { listOf(1, 2, 3).takeLast(9) }
    t("takeLast.zero") { listOf(1, 2, 3).takeLast(0) }
    t("takeLast.neg") { listOf(1, 2, 3).takeLast(-1) }
    t("dropLast.1") { listOf(1, 2, 3).dropLast(1) }
    t("dropLast.over") { listOf(1, 2, 3).dropLast(9) }
    t("dropLast.neg") { listOf(1, 2, 3).dropLast(-1) }
    t("takeWhile.1") { listOf(1, 2, 3, 1).takeWhile { it < 3 } }
    t("takeWhile.all") { listOf(1, 2).takeWhile { it < 3 } }
    t("dropWhile.1") { listOf(1, 2, 3, 1).dropWhile { it < 3 } }
    t("dropWhile.all") { listOf(1, 2).dropWhile { it < 3 } }
    t("takeLastWhile.1") { listOf(1, 5, 2, 3).takeLastWhile { it < 4 } }
    t("dropLastWhile.1") { listOf(1, 5, 2, 3).dropLastWhile { it < 4 } }
    t("toList.set") { setOf(3, 1, 2).toList() }
    t("toList.list.copy") { run { val a = mutableListOf(1); val b = a.toList(); a.add(2); b } }
    t("toMutableList.1") { run { val a = listOf(1); val b = a.toMutableList(); b.add(2); b + a } }
    t("toSet.1") { listOf(3, 1, 3, 2).toSet() }
    t("toSet.empty") { emptyList<Int>().toSet() }
    t("toMutableSet.1") { run { val s = listOf(1, 1, 2).toMutableSet(); s.add(3); s } }
    t("toMap.1") { listOf(1 to "a", 2 to "b", 1 to "c").toMap() }
    t("toMap.empty") { listOf(1 to 2).filter { false }.toMap() }
    t("distinct.1") { listOf(3, 1, 3, 2, 1).distinct() }
    t("distinct.strings") { listOf("a", "A", "a").distinct() }
    t("distinct.numbers") { listOf(1, 1L, 1.0).distinct() }
    t("distinctBy.1") { listOf("a", "bb", "c", "dd").distinctBy { it.length } }
    t("sorted.1") { listOf(3, 1, 2).sorted() }
    t("sorted.strings") { listOf("b", "a", "C").sorted() }
    t("sorted.empty") { emptyList<Int>().sorted() }
    t("sorted.chars") { listOf('b', 'a').sorted() }
    t("sorted.doubles") { listOf(2.5, 1.5).sorted() }
    t("sorted.set") { setOf(3, 1, 2).sorted() }
    t("sortedDescending.1") { listOf(3, 1, 2).sortedDescending() }
    t("sortedBy.1") { listOf("bb", "a", "cc", "d").sortedBy { it.length } }
    t("sortedBy.stable") { listOf("b1", "a1", "c0").sortedBy { it[1] } }
    t("sortedByDescending.1") { listOf("bb", "a", "cc", "d").sortedByDescending { it.length } }
    t("sortedByDescending.stable") { listOf("b1", "a1", "c0").sortedByDescending { it[1] } }
    t("reversed.1") { listOf(1, 2, 3).reversed() }
    t("reversed.set") { setOf(1, 2, 3).reversed() }
    t("joinToString.0") { listOf(1, 2, 3).joinToString() }
    t("joinToString.sep") { listOf(1, 2, 3).joinToString("-") }
    t("joinToString.prefix.postfix") { listOf(1, 2, 3).joinToString(", ", "[", "]") }
    t("joinToString.named") { listOf(1, 2, 3).joinToString(separator = "|", prefix = "<", postfix = ">") }
    t("joinToString.limit") { listOf(1, 2, 3, 4).joinToString(limit = 2) }
    t("joinToString.limit.truncated") { listOf(1, 2, 3, 4).joinToString(", ", "", "", 2, "...") }
    t("joinToString.limit.exact") { listOf(1, 2).joinToString(limit = 2) }
    t("joinToString.limit.zero") { listOf(1, 2).joinToString(limit = 0) }
    t("joinToString.transform") { listOf(1, 2, 3).joinToString { it.toString() + "!" } }
    t("joinToString.sep.transform") { listOf(1, 2, 3).joinToString("+") { (it * 2).toString() } }
    t("joinToString.transform.named") { listOf(1, 2, 3).joinToString(separator = ";", transform = { "x" + it }) }
    t("joinToString.empty") { emptyList<Int>().joinToString() }
    t("joinToString.empty.prefix") { emptyList<Int>().joinToString(prefix = "(", postfix = ")") }
    t("joinToString.null.elements") { listOf("a", null).joinToString() }
    t("joinToString.chars") { listOf('a', 'b').joinToString("") }
    t("joinToString.nested") { listOf(listOf(1), listOf(2)).joinToString() }
    t("joinToString.doubles") { listOf(1.0, 2.5).joinToString() }
    t("fold.1") { listOf(1, 2, 3).fold(0) { acc, x -> acc + x } }
    t("fold.string") { listOf(1, 2, 3).fold("") { acc, x -> acc + x } }
    t("fold.empty") { emptyList<Int>().fold(7) { acc, x -> acc + x } }
    t("fold.order") { listOf("a", "b", "c").fold("") { acc, x -> x + acc } }
    t("reduce.1") { listOf(1, 2, 3, 4).reduce { acc, x -> acc * x } }
    t("reduce.empty") { emptyList<Int>().reduce { acc, x -> acc + x } }
    t("reduce.single") { listOf(5).reduce { acc, x -> acc + x } }
    t("reduceOrNull.1") { listOf(1, 2, 3).reduceOrNull { acc, x -> acc + x } }
    t("reduceOrNull.empty") { emptyList<Int>().reduceOrNull { acc, x -> acc + x } }
    t("sum.int") { listOf(1, 2, 3).sum() }
    t("sum.long") { listOf(1L, 2L).sum() }
    t("sum.double") { listOf(1.5, 2.5).sum() }
    t("sum.overflow") { listOf(2147483647, 1).sum() }
    u("sum.empty") { emptyList<Int>().sum() }
    t("sumOf.int") { listOf(1, 2, 3).sumOf { it * 2 } }
    t("sumOf.long") { listOf(1, 2, 3).sumOf { it.toLong() } }
    t("sumOf.double") { listOf(1, 2).sumOf { it * 0.5 } }
    t("sumOf.length") { listOf("a", "bb").sumOf { it.length } }
    u("sumOf.empty") { emptyList<Int>().sumOf { it * 2 } }
    t("maxOrNull.1") { listOf(3, 9, 2).maxOrNull() }
    t("maxOrNull.empty") { emptyList<Int>().maxOrNull() }
    t("maxOrNull.strings") { listOf("a", "c", "b").maxOrNull() }
    t("minOrNull.1") { listOf(3, 9, 2).minOrNull() }
    t("minOrNull.empty") { emptyList<Int>().minOrNull() }
    t("max.1") { listOf(3, 9, 2).max() }
    t("max.empty") { emptyList<Int>().max() }
    t("max.doubles") { listOf(1.5, 0.5).max() }
    t("min.1") { listOf(3, 9, 2).min() }
    t("min.empty") { emptyList<Int>().min() }
    t("maxByOrNull.1") { listOf("a", "ccc", "bb").maxByOrNull { it.length } }
    t("maxByOrNull.empty") { emptyList<String>().maxByOrNull { it.length } }
    t("maxByOrNull.ties") { listOf("aa", "bb").maxByOrNull { it.length } }
    t("minByOrNull.1") { listOf("aa", "c", "bb").minByOrNull { it.length } }
    t("minByOrNull.ties") { listOf("a", "b").minByOrNull { it.length } }
    t("maxBy.1") { listOf("a", "ccc", "bb").maxBy { it.length } }
    t("maxBy.empty") { emptyList<String>().maxBy { it.length } }
    t("minBy.1") { listOf("aa", "c", "bb").minBy { it.length } }
    t("minBy.empty") { emptyList<String>().minBy { it.length } }
    t("maxOfOrNull.1") { listOf("a", "ccc", "bb").maxOfOrNull { it.length } }
    t("maxOfOrNull.empty") { emptyList<String>().maxOfOrNull { it.length } }
    t("maxOfOrNull.ties") { listOf("aa", "bb").maxOfOrNull { it } }
    t("minOfOrNull.1") { listOf("a", "ccc", "bb").minOfOrNull { it.length } }
    t("minOfOrNull.empty") { emptyList<String>().minOfOrNull { it.length } }
    t("maxOfOrNull.set") { setOf(2, 9, 4).maxOfOrNull { it * 2 } }
    t("maxOf.1") { listOf("a", "ccc", "bb").maxOf { it.length } }
    t("maxOf.empty") { emptyList<String>().maxOf { it.length } }
    t("minOf.1") { listOf("aa", "c", "bb").minOf { it.length } }
    t("groupBy.1") { listOf(1, 2, 3, 4, 5).groupBy { it % 2 } }
    t("groupBy.strings") { listOf("a", "bb", "c").groupBy { it.length } }
    t("groupBy.value.transform") { listOf("a", "bb", "c").groupBy({ it.length }, { it.uppercase() }) }
    t("groupBy.empty") { emptyList<Int>().groupBy { it } }
    t("associate.1") { listOf("a", "bb").associate { it to it.length } }
    t("associate.dup.keys") { listOf("a", "b").associate { 1 to it } }
    t("associateBy.1") { listOf("a", "bb", "cc").associateBy { it.length } }
    t("associateBy.value") { listOf("a", "bb", "cc").associateBy({ it.length }, { it.uppercase() }) }
    t("associateWith.1") { listOf("a", "bb").associateWith { it.length } }
    t("partition.1") { listOf(1, 2, 3, 4).partition { it % 2 == 0 } }
    t("partition.empty") { emptyList<Int>().partition { it > 0 } }
    t("chunked.1") { listOf(1, 2, 3, 4, 5).chunked(2) }
    t("chunked.exact") { listOf(1, 2, 3, 4).chunked(2) }
    t("chunked.big") { listOf(1, 2).chunked(5) }
    t("chunked.transform") { listOf(1, 2, 3, 4, 5).chunked(2) { it.sum() } }
    t("chunked.zero") { listOf(1, 2).chunked(0) }
    t("chunked.empty") { emptyList<Int>().chunked(2) }
    t("zip.1") { listOf(1, 2, 3).zip(listOf("a", "b")) }
    t("zip.transform") { listOf(1, 2).zip(listOf(10, 20)) { a, b -> a + b } }
    t("zip.set") { setOf(1, 2).zip(listOf("x", "y")) }
    t("zipWithNext.1") { listOf(1, 2, 4, 7).zipWithNext() }
    t("zipWithNext.transform") { listOf(1, 2, 4, 7).zipWithNext { a, b -> b - a } }
    t("zipWithNext.short") { listOf(1).zipWithNext() }
    t("plus.list.element") { listOf(1, 2).plus(3) }
    t("plus.list.list") { listOf(1, 2).plus(listOf(3, 4)) }
    t("plus.list.operator") { listOf(1, 2) + 3 }
    t("plus.list.set") { listOf(1, 2) + setOf(3) }
    t("plus.list.empty") { listOf(1, 2).plus(emptyList<Int>()) }
    t("plus.list.null") { listOf(1, 2).plus(null as Int?) }
    t("plus.set.element") { setOf(1, 2).plus(2) }
    t("plus.set.new") { setOf(1, 2).plus(3) }
    t("plus.set.list") { setOf(1, 2).plus(listOf(2, 3)) }
    u("plus.list.of.lists") { listOf(listOf(1)).plus(listOf(2)) }
    t("minus.list.element") { listOf(1, 2, 1).minus(1) }
    t("minus.list.list") { listOf(1, 2, 3, 1).minus(listOf(1, 3)) }
    t("minus.list.operator") { listOf(1, 2, 3) - 2 }
    t("minus.list.none") { listOf(1, 2) - 9 }
    t("minus.set.element") { setOf(1, 2, 3).minus(2) }
    t("minus.set.list") { setOf(1, 2, 3).minus(listOf(1, 3)) }
    u("minus.list.of.lists") { listOf(listOf(1)).minus(listOf(1)) }
    t("union.1") { listOf(1, 2).union(listOf(2, 3)) }
    t("union.set") { setOf(1, 2).union(setOf(3)) }
    t("intersect.1") { listOf(1, 2, 3).intersect(listOf(3, 2, 9)) }
    t("intersect.none") { listOf(1).intersect(listOf(2)) }
    t("subtract.1") { listOf(1, 2, 3).subtract(listOf(2)) }
    t("subtract.set") { setOf(1, 2, 3).subtract(setOf(1, 3)) }
    t("asSequence.1") { listOf(1, 2, 3).asSequence().toList() }
    t("asSequence.set") { setOf(1, 2).asSequence().toList() }
    t("str.any") { "abc".any { it == 'b' } }
    t("str.any.noarg") { "".any() }
    t("str.all") { "abc".all { it.isLetter() } }
    t("str.none") { "abc".none { it == 'z' } }
    t("str.none.noarg") { "".none() }
    t("str.count") { "abc".count() }
    t("str.count.pred") { "banana".count { it == 'a' } }
    t("str.count.surrogates") { "a😀b".count() }
    t("str.first") { "abc".first() }
    t("str.first.pred") { "abc".first { it > 'a' } }
    t("str.first.empty") { "".first() }
    t("str.firstOrNull") { "".firstOrNull() }
    t("str.firstOrNull.pred") { "abc".firstOrNull { it > 'a' } }
    t("str.find") { "abc".find { it > 'a' } }
    t("str.last") { "abc".last() }
    t("str.last.empty") { "".last() }
    t("str.last.pred") { "abc".last { it < 'c' } }
    t("str.lastOrNull") { "abc".lastOrNull() }
    t("str.findLast") { "abc".findLast { it < 'c' } }
    t("str.single") { "a".single() }
    t("str.single.many") { "ab".single() }
    t("str.singleOrNull") { "ab".singleOrNull() }
    t("str.singleOrNull.1") { "a".singleOrNull() }
    t("str.indexOfFirst") { "abcabc".indexOfFirst { it == 'c' } }
    t("str.indexOfLast") { "abcabc".indexOfLast { it == 'c' } }
    t("str.forEach") { run { val l = mutableListOf<Char>(); "abc".forEach { l.add(it) }; l } }
    t("str.map") { "abc".map { it.code } }
    t("str.map.upper") { "abc".map { it.uppercaseChar() } }
    t("str.mapIndexed") { "ab".mapIndexed { i, c -> c.toString() + i } }
    t("str.mapNotNull") { "a1b2".mapNotNull { if (it.isDigit()) it.digitToInt() else null } }
    t("str.flatMap") { "ab".flatMap { listOf(it, it) } }
    t("str.filter") { "a1b2".filter { it.isLetter() } }
    t("str.filterNot") { "a1b2".filterNot { it.isLetter() } }
    t("str.take") { "abcdef".take(3) }
    t("str.take.over") { "abc".take(10) }
    t("str.take.neg") { "abc".take(-1) }
    t("str.drop") { "abcdef".drop(2) }
    t("str.drop.over") { "abc".drop(10) }
    t("str.takeLast") { "abcdef".takeLast(2) }
    t("str.takeLast.over") { "abc".takeLast(10) }
    t("str.dropLast") { "abcdef".dropLast(2) }
    t("str.dropLast.over") { "abc".dropLast(10) }
    t("str.takeWhile") { "abc123".takeWhile { it.isLetter() } }
    t("str.dropWhile") { "abc123".dropWhile { it.isLetter() } }
    t("str.takeLastWhile") { "abc123".takeLastWhile { it.isDigit() } }
    t("str.dropLastWhile") { "abc123".dropLastWhile { it.isDigit() } }
    t("str.toList") { "abc".toList() }
    t("str.toList.surrogates") { "a😀".toList().size }
    t("str.toMutableList") { "ab".toMutableList() }
    t("str.toSet") { "aab".toSet() }
    t("str.fold") { "abc".fold(0) { acc, c -> acc + c.code } }
    t("str.reduce") { "abc".reduce { a, b -> if (a > b) a else b } }
    t("str.reduce.empty") { "".reduce { a, b -> a } }
    t("str.reduceOrNull") { "".reduceOrNull { a, b -> a } }
    t("str.associate") { "ab".associate { it to it.code } }
    t("str.associateBy") { "ab".associateBy { it.code } }
    t("str.associateBy.value") { "ab".associateBy({ it.code }, { it.uppercaseChar() }) }
    t("str.partition") { "a1b2".partition { it.isDigit() } }
    t("str.chunked") { "abcde".chunked(2) }
    t("str.chunked.transform") { "abcde".chunked(2) { it.length } }
    t("str.chunked.zero") { "abc".chunked(0) }
    t("mapTo.1") { listOf(1, 2).mapTo(mutableListOf<Int>()) { it * 2 } }
    t("mapTo.set") { listOf(1, 2, 2).mapTo(mutableSetOf<Int>()) { it % 2 } }
    t("mapTo.append") { run { val d = mutableListOf(9); listOf(1).mapTo(d) { it }; d } }
    t("mapTo.map") { mapOf(1 to 2).mapTo(mutableListOf<Int>()) { it.key + it.value } }
    t("mapTo.str") { "ab".mapTo(mutableListOf<Int>()) { it.code } }
    t("mapNotNullTo.1") { listOf(1, 2, 3).mapNotNullTo(mutableListOf<Int>()) { if (it > 1) it else null } }
    t("flatMapTo.1") { listOf(1, 2).flatMapTo(mutableListOf<Int>()) { listOf(it, it) } }
    t("filterTo.1") { listOf(1, 2, 3).filterTo(mutableListOf<Int>()) { it > 1 } }
    t("filterNotTo.1") { listOf(1, 2, 3).filterNotTo(mutableListOf<Int>()) { it > 1 } }
    t("asReversed.1") { listOf(1, 2, 3).asReversed() }
    t("asReversed.empty") { emptyList<Int>().asReversed() }
    t("groupingBy.eachCount") { listOf("a", "bb", "c").groupingBy { it.length }.eachCount() }
    t("groupingBy.eachCount.empty") { emptyList<String>().groupingBy { it.length }.eachCount() }
    t("groupingBy.eachCount.str") { "abca".groupingBy { it }.eachCount() }
    t("groupingBy.eachCount.seq") { sequenceOf(1, 1, 2).groupingBy { it }.eachCount() }
    t("mapTo.seq") { sequenceOf(1, 2).mapTo(mutableListOf<Int>()) { it * 2 } }
    t("mapNotNullTo.seq") { sequenceOf(1, 2).mapNotNullTo(mutableListOf<Int>()) { if (it > 1) it else null } }
    t("mapNotNullTo.str") { "a1".mapNotNullTo(mutableListOf<Int>()) { if (it.isDigit()) it.digitToInt() else null } }
    t("mapNotNullTo.map") { mapOf(1 to 2, 3 to 4).mapNotNullTo(mutableListOf<Int>()) { if (it.key > 1) it.value else null } }
    t("flatMapTo.seq") { sequenceOf(1, 2).flatMapTo(mutableListOf<Int>()) { listOf(it, it) } }
    t("flatMapTo.str") { "ab".flatMapTo(mutableListOf<Char>()) { listOf(it, it) } }
    t("flatMapTo.map") { mapOf(1 to 2).flatMapTo(mutableListOf<Int>()) { listOf(it.key, it.value) } }
    t("filterTo.seq") { sequenceOf(1, 2, 3).filterTo(mutableListOf<Int>()) { it > 1 } }
    t("filterNotTo.seq") { sequenceOf(1, 2, 3).filterNotTo(mutableListOf<Int>()) { it > 1 } }
}
