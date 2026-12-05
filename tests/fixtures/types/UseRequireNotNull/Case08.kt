package c8

class Own {
    fun require(b: Boolean) {}

    fun f(x: Int?) {
        require(x != null)
        this.require(x != null)
        kotlin.require(x != null)
    }
}
