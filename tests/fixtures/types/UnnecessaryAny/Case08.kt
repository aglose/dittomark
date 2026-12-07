package c8
fun f(list: List<Int>) = list.any { it > 0 } || list.any() || list.any { a -> a == a }
