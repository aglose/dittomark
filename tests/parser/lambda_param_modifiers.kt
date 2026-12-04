// Issue 6: the compiler reads no modifiers on lambda parameters.
val a = { @Suppress("x") IT -> println(IT) }
val b = { a, @Suppress("x") B -> a }
val c = { F, G -> F }
val d = { x: Int, (y, z): Pair<Int, Int> -> x }
