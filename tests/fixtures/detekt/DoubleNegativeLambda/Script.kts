val l = listOf(1)
l.none { it != 0 }
val x = 1.takeUnless { !(it > 0) }
fun f() = l.none { it.isNotX() }
fun Int.isNotX() = this != 0
