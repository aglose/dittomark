// Conformance cases for the P-stdlib rows: Map and MutableMap (insertion ordered: LinkedHashMap) and the Map variants of the Iterable-style functions
//
// Run ONCE with the real Kotlin runtime by tools/rulesrc/stdlib-conformance.sh; the output is
// maps.out (committed beside this file, never hand-edited). `src/rulesrc/stdlib/conformance.rs`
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
    t("size.1") { mapOf(1 to 2, 3 to 4).size }
    t("size.empty") { emptyMap<Int, Int>().size }
    t("size.dup.keys") { mapOf(1 to "a", 1 to "b").size }
    t("isEmpty.1") { emptyMap<Int, Int>().isEmpty() }
    t("isEmpty.no") { mapOf(1 to 2).isEmpty() }
    t("isNotEmpty.1") { mapOf(1 to 2).isNotEmpty() }
    t("isNotEmpty.empty") { emptyMap<Int, Int>().isNotEmpty() }
    t("containsKey.1") { mapOf(1 to "a").containsKey(1) }
    t("containsKey.no") { mapOf(1 to "a").containsKey(2) }
    t("containsKey.null.value") { mapOf(1 to null).containsKey(1) }
    t("containsKey.long.is.not.int") { mapOf<Any, Int>(1 to 2).containsKey(1L) }
    t("contains.in") { 1 in mapOf(1 to "a") }
    t("contains.not.in") { 2 !in mapOf(1 to "a") }
    t("contains.method") { mapOf("k" to 1).contains("k") }
    t("containsValue.1") { mapOf(1 to "a").containsValue("a") }
    t("containsValue.no") { mapOf(1 to "a").containsValue("b") }
    t("containsValue.null") { mapOf(1 to null).containsValue(null) }
    t("get.1") { mapOf(1 to "a").get(1) }
    t("get.missing") { mapOf(1 to "a").get(2) }
    t("get.index") { mapOf(1 to "a")[1] }
    t("get.index.missing") { mapOf("k" to 1)["z"] }
    t("get.long.is.not.int") { mapOf<Any, Int>(1 to 2).get(1L) }
    t("get.string.key") { mapOf("a" to 1, "b" to 2)["b"] }
    t("get.char.key") { mapOf('a' to 1)['a'] }
    t("get.null.key") { mapOf<String?, Int>(null to 1)[null] }
    t("get.list.key") { mapOf(listOf(1, 2) to "x")[listOf(1, 2)] }
    t("get.pair.key") { mapOf(Pair(1, 2) to "x")[Pair(1, 2)] }
    t("get.double.key") { mapOf(1.5 to "x")[1.5] }
    t("getOrDefault.1") { mapOf(1 to "a").getOrDefault(1, "z") }
    t("getOrDefault.missing") { mapOf(1 to "a").getOrDefault(2, "z") }
    t("getOrDefault.null.value") { mapOf<Int, String?>(1 to null).getOrDefault(1, "z") }
    t("getValue.1") { mapOf(1 to "a").getValue(1) }
    t("getValue.missing") { mapOf(1 to "a").getValue(2) }
    t("getOrElse.1") { mapOf(1 to "a").getOrElse(1) { "z" } }
    t("getOrElse.missing") { mapOf(1 to "a").getOrElse(2) { "z" } }
    t("getOrPut.missing") { run { val m = mutableMapOf(1 to "a"); val r = m.getOrPut(2) { "b" }; listOf(r, m) } }
    t("getOrPut.present") { run { val m = mutableMapOf(1 to "a"); val r = m.getOrPut(1) { "b" }; listOf(r, m) } }
    t("getOrPut.null.value") { run { val m = mutableMapOf<Int, String?>(1 to null); val r = m.getOrPut(1) { "b" }; listOf(r, m) } }
    t("getOrPut.list") { run { val m = mutableMapOf<String, MutableList<Int>>(); m.getOrPut("k") { mutableListOf() }.add(1); m.getOrPut("k") { mutableListOf() }.add(2); m } }
    t("computeIfAbsent.missing") { run { val m = mutableMapOf(1 to "a"); val r = m.computeIfAbsent(2) { "b" }; listOf(r, m) } }
    t("computeIfAbsent.present") { run { val m = mutableMapOf(1 to "a"); val r = m.computeIfAbsent(1) { "b" }; listOf(r, m) } }
    t("keys.1") { mapOf(3 to "a", 1 to "b").keys }
    t("keys.empty") { emptyMap<Int, Int>().keys }
    t("keys.toList") { mapOf(3 to "a", 1 to "b").keys.toList() }
    t("keys.size") { mapOf(3 to "a", 1 to "b").keys.size }
    t("keys.contains") { mapOf(3 to "a").keys.contains(3) }
    t("keys.snapshot") { run { val m = mutableMapOf(1 to 2); val k = m.keys.toList(); m.put(3, 4); k } }
    t("values.1") { mapOf(3 to "a", 1 to "b").values }
    t("values.toList") { mapOf(3 to "a", 1 to "b").values.toList() }
    t("values.dup") { mapOf(1 to "a", 2 to "a").values.toList() }
    t("values.sum") { mapOf(1 to 10, 2 to 20).values.sum() }
    t("entries.toList") { mapOf(1 to "a", 2 to "b").entries.toList() }
    t("entries.map") { mapOf(1 to "a", 2 to "b").entries.map { it.key.toString() + it.value } }
    t("entries.destructure") { mapOf(1 to "a", 2 to "b").entries.map { (k, v) -> v + k } }
    t("entries.size") { mapOf(1 to "a").entries.size }
    t("entries.first") { mapOf(1 to "a", 2 to "b").entries.first().key }
    t("entries.sortedBy") { mapOf("b" to 2, "a" to 1).entries.sortedBy { it.key }.map { it.value } }
    t("entries.maxByOrNull") { mapOf("b" to 2, "a" to 1).entries.maxByOrNull { it.value }!!.key }
    t("put.new") { run { val m = mutableMapOf(1 to "a"); val r = m.put(2, "b"); listOf(r, m) } }
    t("put.replace") { run { val m = mutableMapOf(1 to "a"); val r = m.put(1, "z"); listOf(r, m) } }
    t("put.replace.keeps.position") { run { val m = mutableMapOf(1 to "a", 2 to "b"); m.put(1, "z"); m } }
    t("put.null.value") { run { val m = mutableMapOf<Int, String?>(); m.put(1, null); m } }
    t("put.number.keys") { run { val m = mutableMapOf<Any, Int>(); m.put(1, 1); m.put(1L, 2); m.put(1.0, 3); m.size } }
    t("set.1") { run { val m = mutableMapOf(1 to "a"); m.set(2, "b"); m } }
    t("set.replace") { run { val m = mutableMapOf(1 to "a"); m.set(1, "z"); m } }
    t("putAll.1") { run { val m = mutableMapOf(1 to "a"); m.putAll(mapOf(2 to "b", 1 to "z")); m } }
    t("putAll.empty") { run { val m = mutableMapOf(1 to "a"); m.putAll(emptyMap<Int, String>()); m } }
    t("remove.1") { run { val m = mutableMapOf(1 to "a", 2 to "b"); val r = m.remove(1); listOf(r, m) } }
    t("remove.missing") { run { val m = mutableMapOf(1 to "a"); val r = m.remove(9); listOf(r, m) } }
    t("plus.pair") { mapOf(1 to "a") + (2 to "b") }
    t("plus.pair.replace") { mapOf(1 to "a", 2 to "b") + (1 to "z") }
    t("plus.map") { mapOf(1 to "a") + mapOf(2 to "b", 1 to "z") }
    t("plus.method") { mapOf(1 to "a").plus(2 to "b") }
    t("plus.original.unchanged") { run { val m = mapOf(1 to "a"); val n = m + (2 to "b"); m } }
    t("minus.key") { mapOf(1 to "a", 2 to "b").minus(1) }
    t("minus.key.operator") { mapOf(1 to "a", 2 to "b") - 2 }
    t("minus.missing") { mapOf(1 to "a") - 9 }
    t("plusAssign.pair") { run { val m = mutableMapOf(1 to "a"); m.plusAssign(2 to "b"); m } }
    t("plusAssign.map") { run { val m = mutableMapOf(1 to "a"); m.plusAssign(mapOf(2 to "b")); m } }
    t("minusAssign.key") { run { val m = mutableMapOf(1 to "a", 2 to "b"); m.minusAssign(1); m } }
    t("filter.1") { mapOf(1 to "a", 2 to "bb", 3 to "c").filter { it.value.length == 1 } }
    t("filter.destructure") { mapOf(1 to "a", 2 to "bb", 3 to "c").filter { (k, v) -> k > 1 && v.length == 1 } }
    t("filter.none") { mapOf(1 to "a").filter { false } }
    t("filterKeys.1") { mapOf(1 to "a", 2 to "b", 3 to "c").filterKeys { it != 2 } }
    t("filterValues.1") { mapOf(1 to "a", 2 to "b", 3 to "a").filterValues { it == "a" } }
    t("mapValues.1") { mapOf(1 to "a", 2 to "bb").mapValues { it.value.length } }
    t("mapValues.key") { mapOf(1 to "a", 2 to "bb").mapValues { it.key * 10 } }
    t("mapValues.destructure") { mapOf(1 to "a").mapValues { (k, v) -> v + k } }
    t("mapKeys.1") { mapOf(1 to "a", 2 to "b").mapKeys { it.key * 10 } }
    t("mapKeys.collision") { mapOf(1 to "a", 2 to "b").mapKeys { 0 } }
    t("mapKeys.value") { mapOf(1 to "a", 2 to "b").mapKeys { it.value } }
    t("toMap.1") { mapOf(1 to "a").toMap() }
    t("toMap.is.copy") { run { val m = mutableMapOf(1 to "a"); val c = m.toMap(); m.put(2, "b"); c } }
    t("toMutableMap.1") { run { val m = mapOf(1 to "a"); val c = m.toMutableMap(); c.put(2, "b"); listOf(m, c) } }
    t("toList.1") { mapOf(1 to "a", 2 to "b").toList() }
    t("toList.empty") { emptyMap<Int, Int>().toList() }
    t("forEach.entry") { run { val l = mutableListOf<String>(); mapOf(1 to "a", 2 to "b").forEach { l.add(it.key.toString() + it.value) }; l } }
    t("forEach.destructure") { run { val l = mutableListOf<String>(); mapOf(1 to "a", 2 to "b").forEach { (k, v) -> l.add(v + k) }; l } }
    t("mapOf.1") { mapOf(1 to "a", 2 to "b") }
    t("mapOf.empty") { mapOf<Int, Int>() }
    t("mapOf.dup.keys") { mapOf(1 to "a", 2 to "b", 1 to "c") }
    t("mapOf.single") { mapOf(1 to "a") }
    t("mapOf.null.value") { mapOf(1 to null) }
    t("mapOf.nested") { mapOf(1 to mapOf(2 to 3)) }
    t("mapOf.keys.order") { mapOf("b" to 1, "a" to 2, "c" to 3).keys.toList() }
    t("emptyMap.1") { emptyMap<Int, Int>() }
    t("mutableMapOf.1") { mutableMapOf(1 to "a") }
    t("mutableMapOf.empty") { mutableMapOf<Int, Int>() }
    t("mutableMapOf.grow") { run { val m = mutableMapOf<Int, Int>(); m.put(5, 1); m.put(2, 2); m.put(9, 3); m.keys.toList() } }
    t("linkedMapOf.1") { linkedMapOf(2 to "b", 1 to "a") }
    t("linkedHashMap.ctor") { LinkedHashMap<Int, Int>() }
    t("linkedHashMap.ctor.capacity") { LinkedHashMap<Int, Int>(10) }
    t("linkedHashMap.ctor.copy") { LinkedHashMap(mapOf(2 to "b", 1 to "a")) }
    t("buildMap.1") { buildMap { put(1, "a"); put(2, "b") } }
    t("buildMap.empty") { buildMap<Int, Int> { } }
    t("buildMap.capacity") { buildMap(4) { put(1, "a") } }
    t("buildMap.size") { buildMap { put(1, 1); put(2, size) } }
    u("hashMapOf") { hashMapOf(1 to 2) }
    u("HashMap.ctor") { HashMap<Int, Int>() }
    t("map.any") { mapOf(1 to 2, 3 to 4).any { it.value > 3 } }
    t("map.any.no") { mapOf(1 to 2).any { it.value > 3 } }
    t("map.any.noarg") { mapOf(1 to 2).any() }
    t("map.any.noarg.empty") { emptyMap<Int, Int>().any() }
    t("map.all") { mapOf(1 to 2, 3 to 4).all { it.value > 1 } }
    t("map.all.no") { mapOf(1 to 2, 3 to 4).all { it.value > 2 } }
    t("map.none") { mapOf(1 to 2).none { it.value > 5 } }
    t("map.none.noarg") { emptyMap<Int, Int>().none() }
    t("map.count") { mapOf(1 to 2, 3 to 4).count() }
    t("map.count.pred") { mapOf(1 to 2, 3 to 4).count { it.key > 1 } }
    t("map.map") { mapOf(1 to 2, 3 to 4).map { it.key + it.value } }
    t("map.map.destructure") { mapOf(1 to 2, 3 to 4).map { (k, v) -> k * v } }
    t("map.mapNotNull") { mapOf(1 to 2, 3 to 4).mapNotNull { if (it.key > 1) it.value else null } }
    t("map.flatMap") { mapOf(1 to 2, 3 to 4).flatMap { listOf(it.key, it.value) } }
}
