package c11

val x = listOf(1, 2, 3).filter { it > 1 }.last()
val y = sequenceOf(1, 2, 3).filter { it > 2 }.last()
val z = "abc".filter { it > 'a' }.last()
