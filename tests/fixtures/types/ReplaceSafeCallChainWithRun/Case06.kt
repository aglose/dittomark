package c6
fun mayNull(s: String): String? = s
fun f(s: String?) = s?.let { mayNull(it) }?.length
