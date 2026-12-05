package own05

// Same package, other file: shadows the default import of kotlin.collections.LinkedHashMap.
fun samePackageClass() {
    var a = LinkedHashMap<String, Int>()
}

// A function of this package shadows the default import.
fun <T> mutableSetOf(): List<T> = emptyList()

fun samePackageFunction() {
    var a = mutableSetOf<Int>()
}

class Member {
    fun copy(): List<Int> = emptyList()
}

fun Member.copy(): MutableList<Int> = mutableListOf()

fun memberWins() {
    var a = Member().copy()
}

fun make(x: Int): MutableList<Int> = mutableListOf(x)
fun make(x: String): List<String> = listOf(x)

fun overloads() {
    var a = make(1)
    var b = make("a")
}

fun localShadow() {
    fun make(x: Int): List<Int> = listOf(x)
    var a = make(1)
}

open class A {
    open fun items(): List<Int> = emptyList()
}

class B : A() {
    override fun items(): MutableList<Int> = mutableListOf()
    fun viaSuper() {
        var a = super.items()
        var b = items()
    }
}

fun overriding() {
    var a = B().items()
    var b = (B() as A).items()
}

fun smartCast(c: Collection<Int>) {
    if (c is MutableList<Int>) {
        var a = c
    }
}

class Box<T>(val v: T)

fun generics(m: MutableMap<String, MutableList<Int>>) {
    var a = Box(mutableListOf(1)).v
    var b = m.getOrPut("k") { mutableListOf() }
    var c = m["k"]
    var d = m.getValue("k")
    var e = m.values.first()
}

class Outer {
    class HashSet<T>
    fun nested() {
        var a = HashSet<Int>()
    }
}
