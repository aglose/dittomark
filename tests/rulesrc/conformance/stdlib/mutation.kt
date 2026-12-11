// Conformance cases for the P-stdlib rows: MutableList / MutableSet members and the collection constructors
//
// Run ONCE with the real Kotlin runtime by tools/rulesrc/stdlib-conformance.sh; the output is
// mutation.out (committed beside this file, never hand-edited). `src/rulesrc/stdlib/conformance.rs`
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
    t("add.list") { run { val l = mutableListOf(1, 2); val r = l.add(3); listOf(r, l) } }
    t("add.list.index") { run { val l = mutableListOf(1, 3); l.add(1, 2); l } }
    t("add.list.index.end") { run { val l = mutableListOf(1); l.add(1, 2); l } }
    t("add.list.index.oob") { run { val l = mutableListOf(1); l.add(5, 2); l } }
    t("add.list.index.neg") { run { val l = mutableListOf(1); l.add(-1, 2); l } }
    t("add.list.dup") { run { val l = mutableListOf(1); l.add(1); l } }
    t("add.list.null") { run { val l = mutableListOf<Int?>(); l.add(null); l } }
    t("add.set") { run { val s = mutableSetOf(1, 2); val a = s.add(3); val b = s.add(3); listOf(a, b, s) } }
    t("add.set.insertion.order") { run { val s = mutableSetOf(3, 1); s.add(2); s.toList() } }
    u("add.readonly") { (listOf(1, 2) as MutableList<Int>).add(3) }
    t("addAll.list") { run { val l = mutableListOf(1); val r = l.addAll(listOf(2, 3)); listOf(r, l) } }
    t("addAll.list.empty") { run { val l = mutableListOf(1); l.addAll(emptyList<Int>()) } }
    t("addAll.list.index") { run { val l = mutableListOf(1, 4); l.addAll(1, listOf(2, 3)); l } }
    t("addAll.list.from.set") { run { val l = mutableListOf(1); l.addAll(setOf(2, 2)); l } }
    t("addAll.set") { run { val s = mutableSetOf(1); val r = s.addAll(listOf(1, 2)); listOf(r, s) } }
    t("addAll.set.nochange") { run { val s = mutableSetOf(1); s.addAll(listOf(1)) } }
    t("addAll.self") { run { val l = mutableListOf(1, 2); l.addAll(l); l } }
    t("remove.list.value") { run { val l = mutableListOf(1, 2, 1); val r = l.remove(1); listOf(r, l) } }
    t("remove.list.missing") { run { val l = mutableListOf(1, 2); l.remove(9) } }
    t("remove.list.strings") { run { val l = mutableListOf("a", "b"); l.remove("a"); l } }
    t("remove.set") { run { val s = mutableSetOf(1, 2); val r = s.remove(1); listOf(r, s, s.remove(1)) } }
    t("removeAt.1") { run { val l = mutableListOf(1, 2, 3); val r = l.removeAt(1); listOf(r, l) } }
    t("removeAt.oob") { mutableListOf(1, 2).removeAt(2) }
    t("removeAt.neg") { mutableListOf(1, 2).removeAt(-1) }
    t("removeAll.collection") { run { val l = mutableListOf(1, 2, 3, 2); val r = l.removeAll(listOf(2)); listOf(r, l) } }
    t("removeAll.collection.none") { run { val l = mutableListOf(1, 2); l.removeAll(listOf(9)) } }
    t("removeAll.pred") { run { val l = mutableListOf(1, 2, 3, 4); val r = l.removeAll { it % 2 == 0 }; listOf(r, l) } }
    t("removeAll.pred.none") { run { val l = mutableListOf(1, 3); l.removeAll { it % 2 == 0 } } }
    t("removeAll.set") { run { val s = mutableSetOf(1, 2, 3); s.removeAll(setOf(1, 3)); s } }
    t("removeAll.set.pred") { run { val s = mutableSetOf(1, 2, 3); s.removeAll { it > 1 }; s } }
    t("retainAll.list") { run { val l = mutableListOf(1, 2, 3, 2); val r = l.retainAll(listOf(2, 3)); listOf(r, l) } }
    t("retainAll.list.none") { run { val l = mutableListOf(1, 2); l.retainAll(listOf(1, 2, 3)) } }
    t("retainAll.set") { run { val s = mutableSetOf(1, 2, 3); s.retainAll(setOf(2)); s } }
    t("removeIf.list") { run { val l = mutableListOf(1, 2, 3, 4); val r = l.removeIf { it > 2 }; listOf(r, l) } }
    t("removeIf.list.none") { run { val l = mutableListOf(1, 2); l.removeIf { it > 5 } } }
    t("removeIf.set") { run { val s = mutableSetOf(1, 2, 3); s.removeIf { it == 2 }; s } }
    t("clear.list") { run { val l = mutableListOf(1, 2); l.clear(); l } }
    t("clear.set") { run { val s = mutableSetOf(1, 2); s.clear(); s } }
    t("clear.map") { run { val m = mutableMapOf(1 to 2); m.clear(); m } }
    t("set.1") { run { val l = mutableListOf(1, 2, 3); val old = l.set(1, 9); listOf(old, l) } }
    t("set.oob") { mutableListOf(1).set(1, 5) }
    t("set.neg") { mutableListOf(1).set(-1, 5) }
    t("removeFirst.1") { run { val l = mutableListOf(1, 2, 3); val r = l.removeFirst(); listOf(r, l) } }
    t("removeFirst.empty") { mutableListOf<Int>().removeFirst() }
    t("removeLast.1") { run { val l = mutableListOf(1, 2, 3); val r = l.removeLast(); listOf(r, l) } }
    t("removeLast.empty") { mutableListOf<Int>().removeLast() }
    t("removeFirstOrNull.1") { run { val l = mutableListOf(1, 2); val r = l.removeFirstOrNull(); listOf(r, l) } }
    t("removeFirstOrNull.empty") { mutableListOf<Int>().removeFirstOrNull() }
    t("removeLastOrNull.1") { run { val l = mutableListOf(1, 2); val r = l.removeLastOrNull(); listOf(r, l) } }
    t("removeLastOrNull.empty") { mutableListOf<Int>().removeLastOrNull() }
    t("sort.1") { run { val l = mutableListOf(3, 1, 2); l.sort(); l } }
    t("sort.strings") { run { val l = mutableListOf("b", "a", "C"); l.sort(); l } }
    t("sort.empty") { run { val l = mutableListOf<Int>(); l.sort(); l } }
    t("sortBy.1") { run { val l = mutableListOf("bb", "a", "cc", "d"); l.sortBy { it.length }; l } }
    t("sortByDescending.1") { run { val l = mutableListOf("bb", "a", "cc", "d"); l.sortByDescending { it.length }; l } }
    t("reverse.1") { run { val l = mutableListOf(1, 2, 3); l.reverse(); l } }
    t("reverse.empty") { run { val l = mutableListOf<Int>(); l.reverse(); l } }
    t("plusAssign.element") { run { val l = mutableListOf(1); l.plusAssign(2); l } }
    t("plusAssign.collection") { run { val l = mutableListOf(1); l.plusAssign(listOf(2, 3)); l } }
    t("plusAssign.set") { run { val s = mutableSetOf(1); s.plusAssign(2); s.plusAssign(1); s } }
    u("plusAssign.list.of.lists") { run { val l = mutableListOf(listOf(1)); l.plusAssign(listOf(2)); l } }
    t("minusAssign.element") { run { val l = mutableListOf(1, 2, 1); l.minusAssign(1); l } }
    t("minusAssign.collection") { run { val l = mutableListOf(1, 2, 3, 1); l.minusAssign(listOf(1, 3)); l } }
    t("minusAssign.set") { run { val s = mutableSetOf(1, 2, 3); s.minusAssign(2); s } }
    t("cme.add.during.forEach") { run { val l = mutableListOf(1, 2, 3); l.forEach { if (it == 1) l.add(9) } } }
    t("cme.remove.during.map") { run { val l = mutableListOf(1, 2, 3); l.map { l.remove(3); it } } }
    t("cme.set.during.forEach.is.fine") { run { val l = mutableListOf(1, 2, 3); l.forEach { l.set(0, 7) }; l } }
    t("cme.set.add.during.forEach") { run { val s = mutableSetOf(1, 2); s.forEach { s.add(it + 10) } } }
    t("cme.remove.second.last") { run { val l = mutableListOf(1, 2, 3); l.forEach { if (it == 2) l.remove(2) }; l } }
    t("listOf.1") { listOf(1, 2, 3) }
    t("listOf.empty") { listOf<Int>() }
    t("listOf.one") { listOf(7) }
    t("listOf.nulls") { listOf(null, 1) }
    t("listOf.mixed") { listOf(1, "a", 'c', 2.5, 3L, true) }
    t("listOf.nested") { listOf(listOf(1), emptyList<Int>()) }
    u("listOf.readonly.add") { (listOf(1) as MutableList<Int>).add(2) }
    u("listOf.readonly.clear") { (listOf(1) as MutableList<Int>).clear() }
    t("emptyList.1") { emptyList<Int>() }
    t("listOfNotNull.1") { listOfNotNull(1, null, 2) }
    t("listOfNotNull.single") { listOfNotNull(null as Int?) }
    t("listOfNotNull.single.value") { listOfNotNull(5 as Int?) }
    t("setOfNotNull.1") { setOfNotNull(3, null, 1, 3) }
    t("setOfNotNull.single") { setOfNotNull(null as Int?) }
    t("setOfNotNull.single.value") { setOfNotNull(5 as Int?) }
    t("mutableListOf.1") { mutableListOf(1, 2) }
    t("mutableListOf.empty") { mutableListOf<Int>() }
    t("mutableListOf.independent") { run { val a = mutableListOf(1); val b = mutableListOf(1); a.add(2); b } }
    t("arrayListOf.1") { arrayListOf(1, 2) }
    t("arrayListOf.empty") { arrayListOf<Int>() }
    t("setOf.1") { setOf(3, 1, 3, 2) }
    t("setOf.empty") { setOf<Int>() }
    t("setOf.strings") { setOf("b", "a", "b") }
    t("setOf.numbers") { setOf(1, 1L, 1.0) }
    t("setOf.null") { setOf(null, 1) }
    t("emptySet.1") { emptySet<Int>() }
    t("mutableSetOf.1") { mutableSetOf(3, 1, 3) }
    t("mutableSetOf.empty") { mutableSetOf<Int>() }
    t("linkedSetOf.1") { linkedSetOf(3, 1, 3) }
    t("arrayList.ctor") { ArrayList<Int>() }
    t("arrayList.ctor.capacity") { ArrayList<Int>(10) }
    t("arrayList.ctor.copy") { ArrayList(listOf(1, 2)) }
    t("arrayList.ctor.copy.independent") { run { val a = listOf(1); val b = ArrayList(a); b.add(2); a } }
    t("arrayList.ctor.neg.capacity") { ArrayList<Int>(-1) }
    t("linkedHashSet.ctor") { LinkedHashSet<Int>() }
    t("linkedHashSet.ctor.copy") { LinkedHashSet(listOf(3, 1, 3)) }
    t("List.ctor") { List(3) { it * 2 } }
    t("List.ctor.zero") { List(0) { it } }
    t("List.ctor.neg") { List(-1) { it } }
    t("List.ctor.strings") { List(2) { "x" + it } }
    t("arrayOf.1") { arrayOf(1, 2, 3).toList() }
    t("arrayOf.size") { arrayOf(1, 2, 3).size }
    t("arrayOf.get") { arrayOf("a", "b")[1] }
    t("arrayOf.set") { run { val a = arrayOf(1, 2); a.set(0, 5); a.toList() } }
    t("arrayOf.oob") { arrayOf(1, 2)[2] }
    t("arrayOf.empty") { arrayOf<Int>().toList() }
    t("arrayOf.map") { arrayOf(1, 2).map { it * 2 } }
    t("buildList.1") { buildList { add(1); add(2) } }
    t("buildList.empty") { buildList<Int> { } }
    t("buildList.capacity") { buildList(5) { add("a") } }
    t("buildList.addAll") { buildList { addAll(listOf(1, 2)); add(3) } }
    t("buildList.size") { buildList { add(1); add(size) } }
    t("buildSet.1") { buildSet { add(2); add(1); add(2) } }
    t("buildSet.empty") { buildSet<Int> { } }
    u("hashSetOf") { hashSetOf(1, 2) }
    u("HashSet.ctor") { HashSet<Int>() }
}
