plugins {
    id("a")
        .version("1").apply(false)
}
val x = listOf(1)
    .map { it }.filter { it > 0 }
val y = x
    .firstOrNull() ?: 0
listOf(1)
    .map { it }.size
