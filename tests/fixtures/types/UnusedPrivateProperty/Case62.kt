package c62

class Source(private val data: String, private val cache: Int) {
    fun show() = data

    companion object {
        fun createFrom(cache: Int) = Source(data = "x", cache = cache)
    }
}

class Other(private val size: Int) {
    fun copyWith() = Other(size = 3)
}

class Third(private val depth: Int) {
    val next = Third(depth = 3)
}
