package own.smartcast

open class Base
class Foo : Base()
class Bar : Base()

class Casts {
    private fun Any.ext() = 1
    private fun Foo.ext() = 2
    private fun Bar.ext() = 3

    fun use(x: Any) = if (x is Foo) x.ext() else 0

    private operator fun Foo.plus(o: Int) = this
    private operator fun Bar.plus(o: Int) = this

    fun add(x: Base) = when (x) {
        is Foo -> x + 1
        else -> x
    }

    private operator fun Foo.minus(o: Int) = this
    private operator fun Bar.minus(o: Int) = this

    fun sub(x: Base): Any {
        x as Bar
        return x - 1
    }
}

class Instances {
    private fun peer() = 1
    private fun peer(a: Int) = a

    fun use(other: Instances) = other.peer()
}

class Unrelated {
    private fun peer() = 1
    private fun peer(a: Int) = a
}

class Nullable {
    private fun take(a: String) = a
    private fun take(a: Int) = a

    fun use() = take(null ?: "x")
}
