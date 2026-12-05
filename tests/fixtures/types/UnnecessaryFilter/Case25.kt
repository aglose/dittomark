package c25

val x = listOf(1, 2, 3).filter { it > 1 }.count { it > 2 }
val y = listOf(1, 2, 3).filter { it > 1 }.singleOrNull { it > 2 }
