package cases

// reports 1 for every equals method
class EqualsReturnsTrue {

    override fun equals(other: Any?): Boolean {
        return true
    }
}

class EqualsReturnsFalse {

    override fun equals(other: Any?): Boolean {
        return false
    }
}

class EqualsReturnsFalseWithUnreachableReturnStatement {

    override fun equals(other: Any?): Boolean {
        return false
        return true
    }
}

class EqualsReturnsFalseWithUnreachableCode {

    override fun equals(other: Any?): Boolean {
        return false
        val i = 0
    }
}

class EqualsReturnsConstantExpression {

    override fun equals(other: Any?) = false
}

class EqualsWithTwoReturnExpressions {

    override fun equals(other: Any?): Boolean {
        if (other is Int) {
            return true
        }
        return true
    }
}

class EqualsReturnsTrueOrFalse {

    override fun equals(other: Any?): Boolean {
        if (other is Int) {
            return true
        }
        return false
    }
}

class CorrectEquals {

    override fun equals(other: Any?): Boolean {
        return this.toString() == other.toString()
    }
}

class ReferentialEquality {

    override fun equals(other: Any?): Boolean {
        return this === other
    }
}

fun equals(other: Any?): Boolean {
    return false
}

class NotOverridingEquals {

    fun equal(other: Any?): Boolean {
        return true
    }
}

class WrongEqualsParameterList {

    fun equals(other: Any, i: Int): Boolean {
        return true
    }
}

class C {
    override fun equals(other: Any?): Boolean {
        @Suppress("UnsafeCallOnNullableType")
        return true
    }
}

open class SuperClass

data class Item(val text: String) : SuperClass() {
    override fun equals(other: Any?): Boolean = (other as? Item)?.text == this.text
    override fun hashCode(): Int = text.hashCode()
}

open class Base1 {
    open fun Base1.equals(other: Any?): Boolean {
        return false
    }
}
class A1 : Base1() {
    override fun Base1.equals(other: Any?): Boolean {
        return true
    }
}
