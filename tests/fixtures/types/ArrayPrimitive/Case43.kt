package c43

// A vararg parameter's own type reference has the array's type.
fun nonNull(vararg a: Int) {}

fun nullable(vararg a: Int?) {}

fun nullableLong(vararg a: Long?, b: Int) {}

fun strings(vararg a: String?) {}

fun arrays(vararg a: Array<Int>) {}

fun lists(vararg a: List<Array<Int>>) {}

fun unsigned(vararg a: UInt?) {}

class Ctor(vararg val a: Char?)

val lambda = fun(vararg a: Double?) {}

fun <T> generic(vararg a: T) {}

typealias NullableInt = Int?

fun aliased(vararg a: NullableInt) {}
