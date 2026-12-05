package s1

fun long(a: Int, b: Int) {}
fun long2(a: Int, b: Int, c: Int) {}
fun long3(a: Int) {}
fun long4(a: Int, b: Int = 1, c: Int) {}
fun long5(a: Int, b: Int, c: Int = 2) {}
class LongCtor(a: Int, b: Int, c: Int)
class LongCtor2(a: Int)
class LongCtor3() { constructor(a: Int, b: Int, c: Int) : this() }
class LongCtor4() { constructor(a: Int) : this() }
data class Data(val a: Int, val b: Int)
data class Data2(val a: Int)
data class Data3(val a: Int, val b: Int, val c: Int)
