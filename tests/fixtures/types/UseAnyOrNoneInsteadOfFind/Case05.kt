package c5

val x = sequenceOf(1, 2, 3).firstOrNull { it == 4 } != null
