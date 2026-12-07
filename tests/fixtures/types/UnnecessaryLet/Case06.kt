package c6
fun f(x: String?) = x?.let { it.trim().length }
