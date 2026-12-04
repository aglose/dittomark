package adv

fun t1(x: Any) {
    throw Exception()
    throw Exception
    throw RuntimeException("x")
    throw Error()
    throw Throwable(x as Throwable)
    throw java.lang.Exception()
    throw (Exception())
    throw l@ Exception()
    throw @A Exception()
    throw `Exception`()
    throw Exception<Int>()
    throw Exception {}
    throw Exception()()
    throw Exception?.let { it }
    throw Exception!!
    throw Exception ()
    throw this
    throw super.x
    run { throw Exception() }
    "${throw Exception()}"
    throw if (true) Exception() else Error()
    throw Exception /* c */ ()
    val e = Exception()
    val f = IllegalStateException()
    val g = IllegalArgumentException { }
    val h = NullPointerException(  )
    val i = Throwable("x")
    val j = kotlin.Exception()
    val k = `Exception`()
    val l = RuntimeException<Int>()
    val m = Exception()()
    val n = (Exception)()
    val o = Exception /* c */ ()
    @A Exception()
    ::Exception
    Exception::class
    val p = Exception(
    )
}
class T2 : Exception()
class T3 : Exception {
    constructor() : super()
}
annotation class A
val t4 = Exception()
