package own02

fun intInt(a: Int, b: Int) = Unit
fun strInt(a: String, b: Int) = Unit
fun anyAny(a: Any, b: Any) = Unit

fun test(x: Int) {
    intInt(Undefined.x, 2)
    intInt(Undefined.x, x)
    strInt(Undefined.x, x)
    anyAny(Undefined.x, x)
    anyAny(Undefined.x, Undefined.y)
    anyAny(undefinedCall(), x)
}
