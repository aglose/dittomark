package c10
fun f(a: Boolean, s: String): Any = if (a) 1 else if (s.isEmpty()) "d" else s
