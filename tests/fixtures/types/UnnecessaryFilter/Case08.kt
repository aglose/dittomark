package c8

val x = listOf(1, 2, 3).filter { it > 1 }.none()
val y = sequenceOf(1, 2, 3).filter { it > 2 }.none()
val z = "abc".filter { it > 'a' }.none()
