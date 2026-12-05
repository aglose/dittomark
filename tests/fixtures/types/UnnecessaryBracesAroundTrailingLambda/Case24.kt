package c24

fun foo(f: () -> Unit, vararg x: Unit) = f()
fun test() {
    foo({})
}
