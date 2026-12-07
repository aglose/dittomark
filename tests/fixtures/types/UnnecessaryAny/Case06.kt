package c6
fun f(list: List<Int>) = list.any { true } || list.any { x -> println(x); true }
