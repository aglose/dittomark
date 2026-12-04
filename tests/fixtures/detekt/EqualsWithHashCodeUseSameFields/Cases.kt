package cases

class Person1(val name: String, val age: Int) {
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is Person1) return false
        return name == other.name && age == other.age
    }
    override fun hashCode(): Int = name.hashCode() * 31 + age.hashCode()
}

data class Person2(val name: String, val age: Int)

class Person3(val name: String, val age: Int)

class Person4(val name: String, val age: Int) {
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is Person4) return false
        return name == other.name && age == other.age
    }
    override fun hashCode(): Int = name.hashCode()
}

class Person5(val name: String, val age: Int) {
    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is Person5) return false
        return name == other.name
    }
    override fun hashCode(): Int = name.hashCode() * 31 + age.hashCode()
}

class Both(val name: String, val age: Int, val zip: String, val city: String, val both: Int) {
    override fun equals(other: Any?): Boolean {
        if (other !is Both) return false
        return zip == other.zip && name == other.name && both == other.both
    }
    override fun hashCode(): Int = city.hashCode() * 31 + age.hashCode() + both
}

class MemberProps(name: String, age: Int) {
    val name = name
    var age = age
    val Zed = 1
    val alpha = 2
    val `back tick` = 3
    val _under = 4
    override fun equals(other: Any?): Boolean {
        if (other !is MemberProps) return false
        return name == other.name && Zed == other.Zed && alpha == other.alpha && `back tick` == other.`back tick` && _under == other._under
    }
    override fun hashCode(): Int = age
}

class NotProps(name: String, age: Int) {
    override fun equals(other: Any?): Boolean = name == other
    override fun hashCode(): Int = age
}

class NoPropsAtAll {
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = 1
}

data class DataOuter(val a: Int) {
    // not visited: the rule does not descend into a data class
    class Inner(val x: Int, val y: Int) {
        override fun equals(other: Any?): Boolean = x == other
        override fun hashCode(): Int = y
    }
}

class Outer(val a: Int) {
    class Inner(val x: Int, val y: Int) {
        override fun equals(other: Any?): Boolean = x == other
        override fun hashCode(): Int = y
    }

    fun f() {
        class Local(val x: Int, val y: Int) {
            override fun equals(other: Any?): Boolean = x == other
            override fun hashCode(): Int = y
        }
    }
}

object Obj {
    val x = 1
    val y = 2
    override fun equals(other: Any?): Boolean = x == other
    override fun hashCode(): Int = y
}

interface Iface {
    val x: Int
    val y: Int
    override fun equals(other: Any?): Boolean
    override fun hashCode(): Int
}

abstract class NoBodies(val x: Int) {
    abstract override fun equals(other: Any?): Boolean
    override fun hashCode(): Int = x
}

enum class E(val x: Int) {
    A(1) {
        val p = 1
        val q = 2
        override fun equals(other: Any?): Boolean = p == other
        override fun hashCode(): Int = q
    };

    val y = 2
    override fun equals(other: Any?): Boolean = x == other
    override fun hashCode(): Int = y
}

class References(val name: String, val type: Int, val call: Int, val arg: Int, val tmpl: Int, val ref: Int, val label: Int, val infix: Int, val local: Int, val param: Int, val Any: Int, val it: Int, val other: Int, val field: Int) {
    override fun equals(other: Any?): Boolean {
        // a type name, a call's name, a named argument, a template, a callable reference are all name references
        val x: type? = null
        call()
        foo(arg = 1)
        val s = "$tmpl"
        val r = ::ref
        label@ for (i in 1..2) { break@label }
        1 infix 2
        val local = 3
        listOf(1).forEach { param -> println(it) }
        return true
    }
    override fun hashCode(): Int = name.hashCode()
}

class FirstFunctionWins(val a: Int, val b: Int, val c: Int) {
    fun equals(x: Int): Boolean = c == x
    override fun equals(other: Any?): Boolean = a == other
    override fun equals(other: Any?): Boolean = b == other
    override fun hashCode(): Int = a
    override fun hashCode(): Int = b
}

class ExtensionReceiver(val a: Int, val b: Int) {
    override fun ExtensionReceiver.equals(other: Any?): Boolean = a == other
    override fun hashCode(): Int = b
}

class SecondaryCtor {
    val a: Int
    val b: Int
    constructor(a: Int, b: Int) {
        this.a = a
        this.b = b
    }
    override fun equals(other: Any?): Boolean = other is SecondaryCtor && this.a == other.a
    override fun hashCode(): Int = b.hashCode()
}

class ThisProp(val `this`: Int, val z: Int) {
    override fun equals(other: Any?): Boolean = this === other
    override fun hashCode(): Int = z
}

class SuperProp(val `super`: Int, val z: Int) {
    override fun equals(other: Any?): Boolean = super.equals(other)
    override fun hashCode(): Int = z + super.hashCode()
}

class BodyIsName(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean = a
    override fun hashCode(): Int = b
}

class InCompanion(val a: Int, val b: Int) {
    companion object {
        val c = 1
    }
    override fun equals(other: Any?): Boolean = a == other && c == other
    override fun hashCode(): Int = b
}

class NestedDecls(val a: Int, val b: Int) {
    override fun equals(other: Any?): Boolean {
        val o = object {
            fun g() = a
        }
        return true
    }
    override fun hashCode(): Int {
        fun h() = b
        return h()
    }
}

class Annotated(val a: Int, val b: Int, val Suppress: Int) {
    override fun equals(other: Any?): Boolean {
        @Suppress("x")
        val q = a
        return true
    }
    override fun hashCode(): Int = a + b
}

class QualifiedType(val kotlin: Int, val collections: Int, val List: Int, val b: Int) {
    override fun equals(other: Any?): Boolean {
        val l: kotlin.collections.List<Int>? = null
        return other is kotlin.collections.List<*>
    }
    override fun hashCode(): Int = b
}
