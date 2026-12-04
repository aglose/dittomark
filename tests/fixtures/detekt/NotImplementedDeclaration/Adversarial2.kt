package adv

annotation class Ann(val x: String)

fun n1() {
    throw label@ NotImplementedError()
}
fun n2() {
    throw @Ann("") NotImplementedError()
}
fun n3() {
    throw (NotImplementedError())
}
fun n4(x: Any?) {
    throw NotImplementedError() as Throwable
}
fun n5(x: Throwable?) {
    throw x ?: NotImplementedError()
}
fun n6() {
    throw NotImplementedError()!!
}
fun n7() {
    throw a.b.NotImplementedError()
}
fun n8() {
    throw a?.NotImplementedError()
}
fun n9() {
    throw NotImplementedError<Int>()
}
fun n10() {
    throw `NotImplementedError`()
}
fun n11() {
    throw if (true) NotImplementedError() else Exception()
}
fun n12() = "${TODO()}"
@Ann(TODO()) fun n13() {}
fun n14(x: Int = TODO()) {}
val n15: Int = TODO()
class N16 {
    init { TODO() }
    val p get() = TODO()
    constructor(x: Int) : this(TODO(), 1)
    constructor(x: Int, y: Int)
}
open class B(x: Any)
class N17 : B(TODO())
enum class N18(x: Any) { A(TODO()), B(1) { override fun toString() = TODO() } }
fun n19() {
    foo(object { fun f() = TODO() })
    kotlin.TODO()
    TODO()()
    TODO().let { TODO() }
    TODO()[0]
    x[TODO()]
    TODO("a", "b")
    TODO("a") {}
    TODO {}
    TODO { throw NotImplementedError() }
    throw NotImplementedError(TODO())
    when (TODO()) { TODO() -> TODO() }
    if (TODO()) TODO() else TODO()
    val l = { TODO() }
    val g = fun() { TODO() }
    TODO<Int>()
    TODO /* c */ ()
    TODO
    ::TODO
    -TODO()
    TODO()!!
    TODO() + TODO()
    @Ann("") TODO()
    (TODO())
    l@ TODO()
    return TODO()
}
fun n20() {
    throw NotImplementedError
    throw x.NotImplementedError
}
fun n21() {
    throw (label@ (NotImplementedError()))
}
fun n22() {
    throw -NotImplementedError()
    throw NotImplementedError()++
    throw a NotImplementedError b
    throw a is NotImplementedError
}
fun n23() {
    throw x[NotImplementedError()]
    throw this
    throw NotImplementedError::class
}
