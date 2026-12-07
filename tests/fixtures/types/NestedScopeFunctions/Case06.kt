package c6
fun custom(b: () -> Unit) = b()
fun f(x: String) { x.let { custom { x.apply { } } } }
