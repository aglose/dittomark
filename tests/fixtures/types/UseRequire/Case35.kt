package c35

class Holder(val msg: String, val opt: String?) {
    fun f(a: Int) {
        if (a > 0) throw IllegalArgumentException(msg)
        if (a > 1) throw IllegalArgumentException(opt)
        if (a > 2) throw IllegalArgumentException(this.msg)
        if (a > 3) throw IllegalArgumentException(msg.trim())
        if (a > 4) throw IllegalArgumentException(opt ?: "x")
        if (a > 5) throw IllegalArgumentException(opt!!)
    }
}
