package c6

fun f(x: Int?, y: Int?) {
    require(lazyMessage = { "m" }, value = x != null)
    kotlin.require(x != null)
    kotlin.require(x != null) { "q" }
    println(require(x != null))
    require(require(x != null).let { true })
    val z = run { require(x != null) }
}
