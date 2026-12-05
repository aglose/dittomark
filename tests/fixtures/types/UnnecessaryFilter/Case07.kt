package c7

val x = listOf(1, 2, 3).filter { it > 1 }.any()
val y = sequenceOf(1, 2, 3).filter { it > 2 }.any()
val z = "abc".filter { it > 'a' }.any()
