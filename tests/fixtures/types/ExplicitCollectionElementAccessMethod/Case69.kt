package c69

class Impl {
    operator fun get(i: Int) = 1
    fun f() {
        get(0)
        this.get(0)
        with(this) { get(0) }
        apply { get(0) }
    }
}

fun Impl.ext() {
    get(0)
    this.get(0)
}

fun f(i: Impl) {
    i.apply { get(0) }
    i.get(0).toString()
    i.also { it.get(0) }
    i.let { it.get(0) }
    i.get(0).let { it.dec() }
}
