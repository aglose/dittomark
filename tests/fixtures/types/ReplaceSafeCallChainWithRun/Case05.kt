package c5
class A(val b: B)
class B(val c: String)
fun f(a: A?) = a?.b?.c
