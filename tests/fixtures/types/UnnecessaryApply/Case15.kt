package c15

class C(var prop: Int)

fun Int.f() = C(5).apply { prop = 10 }
