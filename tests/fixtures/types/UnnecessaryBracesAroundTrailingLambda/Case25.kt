package c25

fun foo(vararg mappers: () -> Unit) = mappers.map { it() }
fun test() {
    foo({})
}
