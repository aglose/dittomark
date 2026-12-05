package c6

fun f(x: Int?, y: Int?) {
    check(lazyMessage = { "m" }, value = x != null)
    kotlin.check(x != null)
    kotlin.check(x != null) { "q" }
    println(check(x != null))
    check(check(x != null).let { true })
    val z = run { check(x != null) }
}
