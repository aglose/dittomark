// Declarations and call forms the other programs do not use: a package with imports (aliases, a
// star import, members imported from an object and a companion), abstract and sealed classes, a
// nested class, top-level functions and properties, `const val`, extension functions and
// properties, member extensions, lambdas with a receiver (apply, run, with, buildString,
// buildList), class literals, string templates, raw strings and escapes, infix calls.
// Run through the real lowering and the evaluator by src/rulesrc/lang_conformance.rs.

package conf.decl

import conf.decl.Exts.wrap
import conf.decl.Exts.twice as doubled
import conf.decl.Tagger.Companion.tagged
import conf.decl.Outer.Nested as N
import conf.decl.bump as nextCount
import kotlin.collections.*

const val PREFIX = "p"
val greeting = "$PREFIX-hello"
val counter = 41

fun bump(): Int {
    return counter + 1
}

abstract class Animal(val name: String) {
    abstract fun sound(): String

    open fun intro(): String = "$name says ${sound()}"
}

class Dog(name: String) : Animal(name) {
    override fun sound() = "woof"
}

class Cat(name: String) : Animal(name) {
    override fun sound() = "meow"

    override fun intro() = "the cat: " + super.intro()
}

sealed class Shape {
    class Num(val v: Int) : Shape()

    class Sum(val l: Shape, val r: Shape) : Shape()

    object Zero : Shape()
}

fun total(e: Shape): Int = when (e) {
    is Shape.Num -> e.v
    is Shape.Sum -> total(e.l) + total(e.r)
    is Shape.Zero -> 0
}

class Outer(val x: Int) {
    class Nested(val y: Int) {
        fun show() = "nested $y"
    }

    fun make() = Nested(x + 1)
}

val String.firstChar: Char
    get() = this[0]

fun String.exclaim(times: Int = 1): String = this + "!".repeat(times)

fun Int?.orZero(): Int = this ?: 0

object Exts {
    fun String.wrap(): String = "[$this]"

    fun Int.twice(): Int = this * 2
}

class Tagger {
    companion object {
        fun String.tagged(): String = "#$this"
    }
}

class Box(val v: Int) {
    fun Int.plusV(): Int = this + v

    fun compute(n: Int): Int = n.plusV()
}

class Vec(val x: Int, val y: Int) {
    infix fun dot(o: Vec): Int = x * o.x + y * o.y
}

infix fun String.joinWith(o: String): String = "$this+$o"

class Sb {
    var parts = ""

    fun add(s: String) {
        parts += s
    }
}

fun main() {
    println(greeting)
    println(nextCount())
    println(counter)
    println(PREFIX.length)
    val animals: List<Animal> = listOf(Dog("rex"), Cat("tom"))
    for (a in animals) println(a.intro())
    println(total(Shape.Sum(Shape.Num(2), Shape.Sum(Shape.Num(3), Shape.Num(0)))))
    println(Outer(4).make().show())
    println(Outer.Nested(9).y)
    println(N(1).show())
    println("kotlin".firstChar)
    println("hey".exclaim())
    println("hey".exclaim(3))
    val none: Int? = null
    println(none.orZero())
    println(5.orZero())
    println("x".wrap())
    println(4.doubled())
    println("t".tagged())
    println(Box(10).compute(5))
    println(Vec(1, 2) dot Vec(3, 4))
    println("a" joinWith "b")
    val pair = 1 to "one"
    println(pair)
    val sb = Sb().apply {
        add("x")
        add("y")
    }
    println(sb.parts)
    println(sb.run { this.parts + "!" })
    println(with(sb) { this.parts.length })
    println(buildString {
        append("a")
        append(1)
        append('c')
    })
    println(buildList {
        add(1)
        add(2)
    })
    println(Dog::class.simpleName)
    println(Dog::class.java.simpleName)
    println(Dog("d").javaClass.simpleName)
    println(Shape.Num::class.simpleName)
    val n = 3
    println("n=$n, n+1=${n + 1}, name=${Dog("z").name}")
    println("tab\there \"q\" \\ \$n A 'x'")
    println('\t'.code)
    println('\''.code)
    println("""raw\n $n ${n * 2} "quoted"""")
    println(
        """
        |first
        |second
        """.trimMargin(),
    )
}
