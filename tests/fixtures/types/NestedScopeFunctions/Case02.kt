package c2
fun f(x: String) { x.let { it.also { with(it) { run { length } } } } }
