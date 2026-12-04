package cases

class A1 {
    override fun hashCode(): Int { return super.hashCode() }
}

class A2 {
    override fun equals(other: Any?): Boolean { return super.equals(other) }
}

class A3 {
    fun equals(other: Any?, i: Int): Boolean { return super.equals(other) }
    override fun hashCode(): Int { return super.hashCode() }
}

class A4 {
    override fun equals(other: Any?): Boolean { return super.equals(other) }
    fun hashCode(i: Int): Int { return super.hashCode() }
}

interface I5 {
    fun equals(other: Any?, i: Int): Boolean
}

class A5 : I5 {
    override fun equals(other: Any?, i: Int): Boolean { return super.equals(other) }
    override fun hashCode(): Int { return super.hashCode() }
}

interface I6 {
    fun hashCode(i: Int): Int
}

class A6 : I6 {
    override fun equals(other: Any?): Boolean { return super.equals(other) }
    override fun hashCode(i: Int): Int { return super.hashCode() }
}

class A7 {
    override fun equals(other: Any?): Boolean { return super.equals(other) }
    override fun hashCode(): Int { return super.hashCode() }
}

class A8 {
    override fun equals(other: kotlin.Any?): Boolean { return super.equals(other) }
    override fun hashCode(): Int { return super.hashCode() }
}

open class Base1 {
    open fun Base1.equals(other: Any?): Boolean {
        return false
    }
}
class B1 : Base1() {
    override fun Base1.equals(other: Any?): Boolean {
        return true
    }
}

open class Base2 {
    open fun Base2.hashCode(): Int {
        return 0
    }
}
class B2 : Base2() {
    override fun Base2.hashCode(): Int {
        return 1
    }
}

data class EqualsData(val i: Int) {
    override fun equals(other: Any?): Boolean {
        return super.equals(other)
    }
}
