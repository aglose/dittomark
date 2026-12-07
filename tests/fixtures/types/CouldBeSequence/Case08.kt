package c8
val x = listOf(1, 2, 3).map { it + 1 }.filter { it > 1 }.asSequence().map { it * 2 }
