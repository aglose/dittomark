package c10

val x = listOf(1, 2, 3).filter { it > 1 }.firstOrNull()
val y = sequenceOf(1, 2, 3).filter { it > 2 }.firstOrNull()
val z = "abc".filter { it > 'a' }.firstOrNull()
