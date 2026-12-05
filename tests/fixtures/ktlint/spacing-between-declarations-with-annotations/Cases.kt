package fixture

annotation class A

val a = 1
@A
val b = 2

val c = 3

@A
val d = 4
val e = 5 // trailing
@A
val f = 6
val g = 7
// comment
@A
val h = 8
val i = 9
/** doc */
@A
fun j() {}
fun k() {}
@A fun l() {}
val m = 1;
@A
val n = 2

class C {
    @A
    val first = 1
    val second = 2
    @A
    fun third() {}
    init {}
    @A
    constructor()
    @A
    class Nested
    @A
    object O

    var x: Int = 1
        get() = field
        @A
        set(value) {
            field = value
        }

    var y: Int = 1
        @A
        get() = field
}

enum class E {
    ONE,
    @A
    TWO,
}

fun local() {
    val a = 1
    @A
    val b = 2
    println(a)
    @A
    val c = 3
}
