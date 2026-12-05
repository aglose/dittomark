package c14

val x = listOf(1, 2, 3).filter { it > 1 }.singleOrNull()
val y = sequenceOf(1, 2, 3).filter { it > 2 }.singleOrNull()
val z = "abc".filter { it > 'a' }.singleOrNull()
