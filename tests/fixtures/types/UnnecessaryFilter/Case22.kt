package c22

val x = listOf(1, 2, 3)
    .asSequence()
    .map { it * 2 }
    .count { it > 1 }
