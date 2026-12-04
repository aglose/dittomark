fun f(): Int { var i = 0; return @Suppress("x") i++ }
fun g(xs: List<Int>) { for (x in xs) { if (x > 0) break @Suppress("x") } }
fun h(xs: List<Int>) { for (x in xs) { if (x > 0) continue @A } }
fun k(xs: List<Int>): Int { xs.forEach { return@forEach }; return @ 1 }
