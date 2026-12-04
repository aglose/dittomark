package cases


fun interface Fi : Iterator<String> {
    override fun hasNext(): Boolean = next() != ""
    fun other()
}

data object Dob : Iterator<String> {
    override fun hasNext(): Boolean = next() != ""
    override fun next(): String = ""
}

sealed interface Si : Iterator<Int> {
    override fun hasNext(): Boolean = next() != 0
    override fun next(): Int = throw NoSuchElementException()
}

class Generic<T>(private val t: T) : Iterator<T> where T : Any {
    fun String.hasNext(): Boolean = next() != t
    override fun hasNext(): Boolean = false
    override fun next(): T = t
}

class InNested : Iterator<String> {
    object Helper {
        fun hasNext(): Boolean = next() != ""
        fun next(): String = ""
    }

    companion object {
        fun hasNext(): Boolean = next() != ""
        fun next(): String = ""
    }

    override fun hasNext(): Boolean = false
    override fun next(): String = throw NoSuchElementException()
}

class WithPrimary @JvmOverloads constructor(val a: Int = 1) : Any(), Comparable<Int>, Iterator<String> {
    override fun hasNext(): Boolean = run { next() } != ""
    override fun next(): String {
        fun local() {
            throw NoSuchElementException()
        }
        return ""
    }

    override fun compareTo(other: Int): Int = 0
}

class ThrowsInExpression : Iterator<String> {
    override fun hasNext(): Boolean = false
    override fun next(): String = list.firstOrNull() ?: throw NoSuchElementException("empty")
    private val list = listOf<String>()
}

class ThrowsGeneric : Iterator<String> {
    override fun hasNext(): Boolean = false
    override fun next(): String = throw NoSuchElementException<String>()
}

class ThrowsOther : Iterator<String> {
    override fun hasNext(): Boolean = false
    override fun next(): String = throw `NoSuchElementException`()
}

class NextIsProperty : Iterator<String> {
    val next: String = ""
    override fun hasNext(): Boolean = false
}

class NextIsAbstract : Iterator<String> {
    override fun hasNext(): Boolean = next<Int>() != ""
    abstract override fun next(): String
}

typealias Iterator4 = Iterator<String>

class ViaAlias : Iterator4 {
    override fun hasNext(): Boolean = next() != ""
    override fun next(): String = ""
}
