package own2

import java.io.Closeable

suspend fun inlineStdlib(list: List<Int>, map: MutableMap<Int, Int>, closeable: Closeable, r: Result<Int>, s: Sequence<Int>, x: Int?, file: java.io.File) {
    list.mapIndexed { _, _ -> Thread.sleep(1) }
    list.mapNotNull { Thread.sleep(1); 1 }
    list.flatMap { Thread.sleep(1); listOf(1) }
    list.filterNot { Thread.sleep(1); true }
    list.onEach { Thread.sleep(1) }
    list.all { Thread.sleep(1); true }
    list.none { Thread.sleep(1); true }
    list.count { Thread.sleep(1); true }
    list.reduce { a, b -> Thread.sleep(1); a + b }
    list.first { Thread.sleep(1); true }
    list.firstOrNull { Thread.sleep(1); true }
    list.last { Thread.sleep(1); true }
    list.lastOrNull { Thread.sleep(1); true }
    list.find { Thread.sleep(1); true }
    list.findLast { Thread.sleep(1); true }
    list.sumOf { Thread.sleep(1); 1 }
    r.getOrElse { Thread.sleep(1); 1 }
    r.onSuccess { Thread.sleep(1) }
    r.onFailure { Thread.sleep(1) }
    buildList<Int> { Thread.sleep(1) }
    list.groupBy { Thread.sleep(1); it }
    list.associate { Thread.sleep(1); it to it }
    list.associateBy { Thread.sleep(1); it }
    list.partition { Thread.sleep(1); true }
    list.takeWhile { Thread.sleep(1); true }
    list.dropWhile { Thread.sleep(1); true }
    map.mapValues { Thread.sleep(1); 1 }
    map.mapKeys { Thread.sleep(1); 1 }
    map.getOrPut(1) { Thread.sleep(1); 1 }
    x.takeIf { Thread.sleep(1); true }
    x.takeUnless { Thread.sleep(1); true }
    closeable.use { Thread.sleep(1) }
    s.map { Thread.sleep(1) }
    s.filter { Thread.sleep(1); true }
    s.forEach { Thread.sleep(1) }
    file.forEachLine { Thread.sleep(1) }
    list.sortedByDescending { Thread.sleep(1); it }
    list.maxByOrNull { Thread.sleep(1); it }
    list.minOf { Thread.sleep(1); 1 }
    list.sumBy { Thread.sleep(1); 1 }
    list.zip(list) { a, b -> Thread.sleep(1); a + b }
    list.associateWith { Thread.sleep(1) }
    list.joinToString { Thread.sleep(1); "" }
    list.indexOfFirst { Thread.sleep(1); true }
    list.toSortedSet(compareBy { Thread.sleep(1); it })
    Array(3) { Thread.sleep(1) }
    List(3) { Thread.sleep(1) }
    kotlin.run { Thread.sleep(1) }
    kotlin.synchronized(Any()) { Thread.sleep(1) }
    list.windowed(2) { Thread.sleep(1) }
    list.chunked(2) { Thread.sleep(1) }
    list.runningFold(0) { a, b -> Thread.sleep(1); a + b }
    list.flatMapIndexed { _, _ -> Thread.sleep(1); listOf(1) }
    list.onEachIndexed { _, _ -> Thread.sleep(1) }
    list.ifEmpty { Thread.sleep(1); list }
    x.let { Thread.sleep(1) }
    x?.let { Thread.sleep(1) }
    x?.also { Thread.sleep(1) }
    with(x) { Thread.sleep(1) }
    x?.run { Thread.sleep(1) }
    x?.apply { Thread.sleep(1) }
    measure { Thread.sleep(1) }
    list.mapIndexedNotNull { _, _ -> Thread.sleep(1); 1 }
    list.filterIndexed { _, _ -> Thread.sleep(1); true }
    list.foldIndexed(0) { _, a, b -> Thread.sleep(1); a + b }
    list.reduceOrNull { a, b -> Thread.sleep(1); a + b }
    list.indexOfLast { Thread.sleep(1); true }
    list.minByOrNull { Thread.sleep(1); it }
    list.maxOf { Thread.sleep(1); it }
    list.firstNotNullOf { Thread.sleep(1); it }
    MutableList(3) { Thread.sleep(1) }
    "".ifBlank { Thread.sleep(1); "" }
    list.runningReduce { a, b -> Thread.sleep(1); a + b }
    (list as MutableList).removeAll { Thread.sleep(1); true }
}

inline fun measure(block: () -> Unit) = block()
