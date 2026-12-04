val a1 = null ?: (1 to 2) // parens required
val a2 = (null ?: 1) to 2

val b1 = null ?: (1 == 2) // parens required
val b2 = (null ?: 1) == 2

val c1 = null ?: (1 > 2) // parens required
val c2 = (null ?: 1) > 2

val d1 = null ?: (1 in 2) // parens required
val d2 = (null ?: 1) in 2

val x: Int? = if (System.currentTimeMillis() % 2 == 1L) 1 else null
val y = 10
val e1 = (x ?: 0) + y // parens required
val e2 = x ?: (0 + y)

val f1 = (x ?: 0) * y // parens required
val f2 = x ?: (0 * y)
