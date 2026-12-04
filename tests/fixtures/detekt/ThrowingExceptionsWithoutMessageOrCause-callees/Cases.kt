package adv

fun c1(a: Array<Any>) {
    throw this
    throw super
    throw super.x
    throw Exception()()
    throw [Exception]
    throw a[0]
    throw Exception<Int>()
    throw Exception<Int>
    val n = (Exception)()
    val m = Exception()()
    val o = a.b()
}
fun c2() {
    throw ::Exception
    throw Exception::class
    throw Exception::foo
    throw Exception!!
    throw "Exception"
    throw x.Exception
    throw (Exception)
    throw Exception::class()
    throw (::Exception)()
    val a = (::Exception)()
    val b = x.Exception()
}
