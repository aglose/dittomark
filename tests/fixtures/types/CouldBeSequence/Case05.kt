package c5
val x = listOf(1, 2, 3).asSequence().map { it + 1 }.filter { it > 1 }.toList()
