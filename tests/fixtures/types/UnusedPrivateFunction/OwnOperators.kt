package own.operators

class Num(val v: Int) {
    private operator fun compareTo(other: Num): Int = v - other.v
    fun less(o: Num) = this < o
}

class Idx {
    private operator fun get(i: Int) = i
    private operator fun set(i: Int, value: Int) {}
    fun read() = this[1]
    fun write() { this[1] = 2 }
}

class Iter {
    private operator fun iterator(): Iterator<Int> = listOf(1).iterator()
    fun loop() { for (x in this) println(x) }
}

class Comp(val a: Int) {
    private operator fun component1() = a
    private operator fun component2() = a
    fun split() { val (x, y) = this; println(x + y) }
}

class Unary(val v: Int) {
    private operator fun unaryMinus() = Unary(-v)
    private operator fun not() = v == 0
    private operator fun unaryPlus() = this
    fun neg() = -this
    fun isZero() = !this
}

class Inc(val v: Int) {
    private operator fun inc() = Inc(v + 1)
    private operator fun dec() = Inc(v - 1)
    fun up(): Inc { var x = this; x++; return x }
}

class Range(val v: Int) : Comparable<Range> {
    override fun compareTo(other: Range) = v - other.v
    private operator fun rangeTo(o: Range) = listOf(this, o)
    private operator fun rangeUntil(o: Range) = listOf(this)
    fun span(o: Range) = this..o
}

class Assign {
    private operator fun plusAssign(o: Int) {}
    private operator fun minusAssign(o: Int) {}
    fun add() { this += 1 }
}

class Contains {
    private operator fun contains(o: Int) = o > 0
    fun check(x: Int) = when (x) {
        in this -> true
        else -> false
    }
}

class PlusOnInts {
    private operator fun plus(o: PlusOnInts) = this
    fun sum() = 1 + 2
}

class Times {
    private operator fun times(o: Int) = this
    private operator fun times(o: String) = this
    fun t() = this * 2
}

class Infix {
    private infix fun with(o: Int) = o
    private infix fun with(o: String) = o
    fun use() = this with 1
}

class InfixSingle {
    private infix fun alone(o: Int) = o
    fun use() = this alone 1
}

class MinusOnInt {
    private operator fun Int.minus(o: Int?) = 1
    fun use() = 1 - 2
}
