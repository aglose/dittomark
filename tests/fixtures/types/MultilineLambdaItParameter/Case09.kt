package c9

data class Foo(val x: Int, val y: Int)

fun f(i: Int?) {
    val foo = i?.let {
        Foo(
            x = it,
            y = 2
        )
    }
}
