@file:Suppress("unused")
package fixture

import javax.inject.Inject

annotation class A(val v: Int = 0)

annotation class B(val v: Int = 0)

annotation class C

@Target(AnnotationTarget.TYPE)
annotation class T(val v: Int = 0)

@A(1) @B(2)
fun twoWithArgs() {}

@A(1) fun argsSameLine() {}

@C @C
fun twoPlain() {}

@C
@C @C
fun mixedLines() {}

@C @C fun allOnOneLine() {}

@[C C] @C
fun groupThenEntry() {}

@C
@[C C]
fun entryThenGroup() {}

@C @[C C]
fun entryGroupSameLine() {}

@A(1)
@B(2)
fun fine() {}

@A() fun emptyArgs() {}

class Injected @Inject constructor()

class InjectedArgs @A(1) constructor()

fun params(@A(1) x: Int, @C @C y: Int) = x + y

fun receiver(@receiver:A(1) s: String) = s

fun String.ext() = this

val annotatedExpression = @A(1) listOf(1)

val annotatedPlain = @C listOf(1)

fun locals() {
    @A(1) val x = 1
    @Suppress("UNUSED_VARIABLE") val y = 2
    println(x + y)
    val z = @A(1) x + 1
    println(z)
}

val typeArgs: List<@T(1) Int> = emptyList()

val typeArgsMulti: Map<@T(1) String, Int> = emptyMap()

open class Base

class Params(
    val x: Int,
) : @A(1) Base()

class ParamsSameLine(val x: Int) : @A(1) Base()

@A(1) /* comment */ fun commentAfter() {}

@A(1)
// comment
fun commentBetween() {}

@A(1) @C
val property = 1

class Members {
    @A(1) val a = 1

    @C @C var b = 2

    @A(1)
    @C
    fun c() {}
}

@foo.A(1) fun qualified() {}
