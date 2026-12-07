package c9
@Suppress("CouldBeSequence") val x = listOf(1, 2, 3).map { it + 1 }.filter { it > 1 }.distinct()
