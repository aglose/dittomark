package c9

val x = listOf(1, 2, 3).filter { it > 1 }.first()
val y = sequenceOf(1, 2, 3).filter { it > 2 }.first()
val z = "abc".filter { it > 'a' }.first()
