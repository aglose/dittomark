package c2

val x = listOf(1, 2, 3).filter { it > 1 }.count()
val y = sequenceOf(1, 2, 3).filter { it > 2 }.count()
val z = "abc".filter { it > 'a' }.count()
