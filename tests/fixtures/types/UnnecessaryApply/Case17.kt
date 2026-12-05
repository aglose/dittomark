package c17

class C(var prop: Int)

fun f() = (C(5)).apply { prop = 10 }
