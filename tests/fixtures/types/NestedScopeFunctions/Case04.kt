package c4
fun f(x: String) { x.let { fun nested() { x.apply { } } } }
