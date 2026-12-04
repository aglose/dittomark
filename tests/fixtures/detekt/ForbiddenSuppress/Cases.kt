@file:Suppress("ARule")
@file:SuppressWarnings("UNCHECKED_CAST", "BRule")

package config

import kotlin.Suppress as Quiet

@SuppressWarnings("ARule")
class Foo

@Suppress("ARule")
fun foo() { }

fun line() {
    @Suppress("ARule")
    println("bar")
}

@Suppress("UNCHECKED_CAST")
fun notForbidden() { }

@Suppress("UNCHECKED_CAST", "ARule")
fun mixed() { }

@Suppress
fun noArguments() { }

@Suppress()
fun emptyArguments() { }

@Suppress("ARule", "BRule")
fun both() { }

@Suppress("BRule", "ARule", "ARule")
fun order() { }

@Suppress("ForbiddenSuppress")
class Self

@Suppress("ForbiddenSuppress", "ARule")
class SelfAndAnother

@Suppress("all", "ARule")
class AllAndAnother

@Suppress("style", "ARule")
class SetAndAnother

@Suppress("ForbiddenSuppress")
class Enclosing {
    @Suppress("ARule")
    fun inner() = Unit
}

@Suppress("all")
class EnclosingAll {
    @Suppress("BRule")
    val inner = 1
}

@kotlin.Suppress("ARule")
fun qualified() { }

@java.lang.SuppressWarnings("ARule")
fun qualifiedJava() { }

@`Suppress`("ARule")
fun backticked() { }

@Quiet("ARule")
fun aliased() { }

@[Suppress("ARule") JvmName("x")]
fun bracketed() { }

@[JvmName("y") Suppress("UNCHECKED_CAST") SuppressWarnings("BRule")]
fun bracketedSeveral() { }

@Suppress(names = ["ARule", "BRule"])
fun named() { }

@Suppress(*["BRule", "ARule"])
fun spread() { }

@Suppress(names = arrayOf("UNCHECKED_CAST", "ARule"))
fun namedArrayOf() { }

@Suppress("A" + "Rule")
fun concatenated() { }

@Suppress("ARule" + "x")
fun concatenatedAfter() { }

const val NAME = "ARule"

@Suppress(NAME)
fun constant() { }

@Suppress("""ARule""")
fun raw() { }

@Suppress("ARule ")
fun trailingSpace() { }

@Suppress("detekt:ARule")
fun prefixed() { }

@Suppress("arule")
fun lowerCase() { }

@Suppress("${NAME}ARule")
fun template() { }

@Suppress("ARule$NAME")
fun templateAfter() { }

@Suppress("MagicNumber")
fun magic() = 42

@Deprecated("ARule")
fun otherAnnotation() { }

@Suppressed("ARule")
fun otherName() { }

annotation class Suppressed(val name: String)

class Members(@Suppress("ARule") val a: Int, @param:Suppress("BRule") val b: Int) {
    @Suppress("ARule")
    val p: Int
        @Suppress("BRule") get() = 1

    @get:Suppress("ARule")
    val q = 1

    @Suppress("ARule")
    constructor() : this(1, 2)

    @Suppress("ARule")
    companion object

    fun f(@Suppress("ARule") x: Int) {
        val y = @Suppress("BRule") x
        val l = @Suppress("ARule") { z: Int -> z }
        for (@Suppress("ARule") i in 0..1) println(i + y + l(1))
    }
}

@Suppress("ARule")
typealias Alias = @Suppress("BRule") Int

fun <@Suppress("ARule") T> typeParameter() { }

// An annotation inside another annotation's arguments is not visited.
@Suppress(@Suppress("ARule") "UNCHECKED_CAST")
fun nested() { }

@Deprecated(@Suppress("BRule") "x")
fun nestedInOther() { }
