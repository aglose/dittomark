package fixtures.typeargs

open class B<T>
interface C<T> {
    fun g() {}
}

class A : B <Int>(), C< String > {
    override fun g() {
        super< C >.g()
        super<C>.g()
    }
}

val a: List<String> = listOf()
val b: List <String> = listOf()
val c: List< String > = listOf()
val d: Map<String, List< Int >> = mapOf()
val e = listOf <Int>()
val f = listOf<Int> ()
val g = listOf< Int >()
val h = listOf<Int>(
)
val i: List<
    String,
    > = listOf()
val j: Map< String,
    Int> = mapOf()
val k: Map<String,
    Int > = mapOf()
val l = listOf<
    Int,
    >()
val m = List<Int> ::size
val n = Array <Int>::class

fun lambdas() {
    run<Int> { 1 }
    run <Int> { 1 }
    run<Int> (fun(): Int = 1)
    val x = listOf<Int>() .size
    val y = listOf< /* c */ Int>()
    val z = listOf<Int /* c */ >()
    foo<Int>(1) { }
    foo<Int> (1) { }
}

fun <T> foo(t: T, block: () -> Unit) {}

fun typed(x: Any) = x as List< Int >

fun generic(): Map<String , Int> = mapOf()
