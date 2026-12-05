package c8

class Own {
    fun check(b: Boolean) {}

    fun f(x: Int?) {
        check(x != null)
        this.check(x != null)
        kotlin.check(x != null)
    }
}
