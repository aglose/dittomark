package c6
fun f(l: List<List<Int>>) = l.flatMap { it }.count { it > 0 }
