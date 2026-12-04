package p

class B1(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean {
        fun <b> g() where b : Any {}
        return a == 1
    }
    override fun hashCode() = a
}

class B2(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = this@B2.a == 1
    override fun hashCode() = a + b
}

class B3(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean {
        b@ for (i in 0..1) { break@b }
        return a == 1
    }
    override fun hashCode() = a
}

class B4(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a infix b
    override fun hashCode() = a
}

class B5(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean {
        /** [b] */
        val x = 1
        return a == x
    }
    override fun hashCode() = a
}

class B6(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a == (other as? B6)?.a
    override fun hashCode() = a.hashCode() * 31 + super.hashCode()
}

class B7(val a: Int, private val b: Int, c: Int) {
    val d = 1
    var e = 2
    override fun equals(other: Any?): Boolean = a == d && c == 1
    override fun hashCode() = b + e
}

class B8 {
    val a = 1
    val b = 2
    override fun equals(other: Any?): Boolean = @Ann a == 1
    override fun hashCode(): Int {
        return run { b }
    }
}

class B9(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a::class == b::class
    override fun hashCode() = ::a.get()
}

class B10(val a: Int, val b: Int) {
    override fun equals(other: Any?) = a == 1
    override fun hashCode() = a
    override fun equals(other: kotlin.Any?) = b == 1
}

class B11(val a: Int, val b: Int) {
    override fun hashCode() = a
    override fun equals(other: Any?) = "${a}$b" == ""
}

enum class E2(val a: Int) {
    X(1) {
        val z = 1
        override fun equals(other: Any?) = z == 1
        override fun hashCode() = a
    };
}

class B12(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = when (other) { is B12 -> a == other.a; else -> false }
    override fun hashCode() = 1
}

class B13(val `a b`: Int, val c: Int) {
    override fun equals(other: Any?): Boolean = `a b` == 1
    override fun hashCode() = c
}

class B14(val Int: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = (other as? kotlin.Int) == 1
    override fun hashCode() = b
}

class B15(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a.let { it == 1 }
    override fun hashCode(): Int = TODO()
}

class B16(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a == other
    override fun hashCode(): Int = b@{ 1 }()
}

class B17(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = super.equals(other) && a == 1
    override fun hashCode(): Int = super<Any>.hashCode()
}

class B18(val Any: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = 1 == 1
    override fun hashCode(): Int = super<Any>.hashCode()
}

class B19 {
    val a = 1
    val b: Int get() = 2
    override fun equals(other: Any?): Boolean = foo(a = 1)
    override fun hashCode(): Int = foo(b = 2)
}

class B20(vararg val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a.size == 1
    override fun hashCode(): Int = b
}

class B21(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a == 1
    override fun hashCode(): Int {
        val b = 3
        return b
    }
}

class B22(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean {
        val (a, c) = Pair(1, 2)
        return true
    }
    override fun hashCode(): Int = b
}

class B23(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a == 1
    override fun hashCode(): Int = object : b {}.hashCode()
}

class B24(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a == 1
    override fun hashCode(): Int = @b 1
}

class B25(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a == 1
    override fun hashCode(): Int = this.b++
}

class B26(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a == 1
    override fun hashCode(): Int = 1.b
}

class B27(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a == 1
    override fun hashCode(): Int = listOf<b>().size
}

class B28(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a == 1
    override fun hashCode(): Int = b.hashCode() contract []
}
