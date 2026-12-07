package c13
class GoodJvmOverloadsException @JvmOverloads constructor(msg: String, x: Int = 1) : Exception(msg)
