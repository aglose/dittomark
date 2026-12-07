package c3
fun f(x: String) { x.let { it.length }; x.apply { length } }
