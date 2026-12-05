package c12

val x = listOf(1, 2, 3).filter { it > 1 }.lastOrNull()
val y = sequenceOf(1, 2, 3).filter { it > 2 }.lastOrNull()
val z = "abc".filter { it > 'a' }.lastOrNull()
