package c13

val x = listOf(1, 2, 3).filter { it > 1 }.single()
val y = sequenceOf(1, 2, 3).filter { it > 2 }.single()
val z = "abc".filter { it > 'a' }.single()
