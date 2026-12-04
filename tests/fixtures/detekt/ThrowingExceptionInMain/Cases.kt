package cases

fun main() { throw IllegalArgumentException() }
fun main(args: Array<String>) { throw IllegalArgumentException() }
fun main(vararg args: String) { throw IllegalArgumentException() }

class A {
    companion object {
        @JvmStatic
        fun main(args: Array<String>) { throw IllegalArgumentException() }
    }
}

class B {
    companion object {
        @kotlin.jvm.JvmStatic
        fun main() { throw IllegalArgumentException() }
    }
}

object O {
    @JvmStatic
    fun main(args: Array<String>) { throw IllegalArgumentException() }
}

private fun main(args: Array<String>) { throw IllegalArgumentException() }
private fun main() { throw IllegalArgumentException() }
fun mai() { throw IllegalArgumentException() }
fun main(args: String) { throw IllegalArgumentException() }
fun main(args: Array<String>, i: Int) { throw IllegalArgumentException() }

class NoThrow {
    fun main(args: Array<String>) { }
    fun main() { }
    fun mai() { }
    fun main(args: String) { }
}

fun main(args: Array<String>) = ""
fun main() = Unit

class C {
    fun main(args: Array<String>) { throw IllegalArgumentException() }

    companion object {
        fun main(args: Array<String>) { throw IllegalArgumentException() }
    }
}

// Visibility and modifiers.
internal fun main() { throw IllegalArgumentException() }
public fun main() { throw IllegalArgumentException() }
protected fun main() { throw IllegalArgumentException() }
suspend fun main() { throw IllegalArgumentException() }
inline fun main() { throw IllegalArgumentException() }
override fun main() { throw IllegalArgumentException() }
public override fun main() { throw IllegalArgumentException() }
@Deprecated("x") fun main() { throw IllegalArgumentException() }

// Parameter types are compared as written.
fun main(args: Array< String >) { throw IllegalArgumentException() }
fun main(args: kotlin.Array<String>) { throw IllegalArgumentException() }
fun main(args: Array<kotlin.String>) { throw IllegalArgumentException() }
fun main(args: Array<String>?) { throw IllegalArgumentException() }
fun main(args: Array<out String>) { throw IllegalArgumentException() }
fun main(vararg args: kotlin.String) { throw IllegalArgumentException() }
fun main(vararg args: Int) { throw IllegalArgumentException() }
fun main(vararg args: Array<String>) { throw IllegalArgumentException() }
fun main(args: Array<String> = emptyArray()) { throw IllegalArgumentException() }
fun main(noinline args: String) { throw IllegalArgumentException() }

// Receivers, type parameters, return types, bodies.
fun String.main() { throw IllegalArgumentException() }
fun <T> main() { throw IllegalArgumentException() }
fun main(): Nothing = throw IllegalArgumentException()
fun main(): Int = if (true) 1 else throw IllegalArgumentException()
fun `main`() { throw IllegalArgumentException() }
fun main() {
    listOf(1).forEach { throw IllegalArgumentException() }
}
fun main() {
    fun helper() {
        throw IllegalArgumentException()
    }
}
fun Main() { throw IllegalArgumentException() }

object Annotations {
    @JvmStatic fun main() { throw IllegalArgumentException() }
}

object Annotations2 {
    @[JvmStatic] fun main() { throw IllegalArgumentException() }
}

object Annotations3 {
    @foo.JvmStatic fun main() { throw IllegalArgumentException() }
}

object Annotations4 {
    @JvmStatic() fun main() { throw IllegalArgumentException() }
}

object Annotations5 {
    @JvmStatical fun main() { throw IllegalArgumentException() }
}

object Annotations6 {
    @Other @[Deprecated("x") JvmStatic] fun main() { throw IllegalArgumentException() }
}

object Annotations7 {
    @Other<JvmStatic> fun main() { throw IllegalArgumentException() }
}

object Annotations8 {
    @Other(JvmStatic::class) fun main() { throw IllegalArgumentException() }
}

object Annotations9 {
    @JvmStatic private fun main() { throw IllegalArgumentException() }
}

object Annotations10 {
    @JvmStatic internal fun main() { throw IllegalArgumentException() }
}

object Annotations11 {
    @JvmStatic fun main(args: Array<String>, i: Int) { throw IllegalArgumentException() }
}

object Annotations12 {
    @JvmStatic fun main(args: Array<String>) { }
}

object Annotations13 {
    @`JvmStatic` fun main() { throw IllegalArgumentException() }
}

object Annotations14 {
    @JvmStatic<Int> fun main() { throw IllegalArgumentException() }
}

class InClass {
    @JvmStatic fun main() { throw IllegalArgumentException() }

    object Inner {
        @JvmStatic fun main() { throw IllegalArgumentException() }
    }

    class Deeper {
        @JvmStatic fun main() { throw IllegalArgumentException() }
    }
}

interface InInterface {
    @JvmStatic fun main() { throw IllegalArgumentException() }

    companion object {
        @JvmStatic fun main() { throw IllegalArgumentException() }
    }
}

enum class InEnum {
    A {
        @JvmStatic fun main() { throw IllegalArgumentException() }
    };

    @JvmStatic fun main() { throw IllegalArgumentException() }
}

val literal = object {
    @JvmStatic fun main() { throw IllegalArgumentException() }
}

val inLambda = run {
    object {
        @JvmStatic fun main() { throw IllegalArgumentException() }
    }
}

class WithInit {
    init {
        val o = object {
            @JvmStatic fun main() { throw IllegalArgumentException() }
        }
    }

    val getter: Any
        get() = object {
            @JvmStatic fun main() { throw IllegalArgumentException() }
        }
}

fun outer() {
    // Not top level; and nothing inside a function is visited.
    fun main() { throw IllegalArgumentException() }
    val o = object {
        @JvmStatic fun main() { throw IllegalArgumentException() }
    }
}

val anonymous = fun() {
    val o = object {
        @JvmStatic fun main() { throw IllegalArgumentException() }
    }
}

@Suppress("ThrowingExceptionInMain")
fun main() { throw IllegalArgumentException() }

// Members of an object literal are local, so not public, wherever the literal is, except in
// the arguments of an annotation on a class.
@Anno(object { @JvmStatic fun main() { throw IllegalArgumentException() } })
class AnnotatedWithObject

@Anno(object { @JvmStatic fun main() { throw IllegalArgumentException() } })
object AnnotatedObject

@Anno(object { @JvmStatic fun main() { throw IllegalArgumentException() } })
val annotatedProperty = 1

@Anno(run { object { @JvmStatic fun main() { throw IllegalArgumentException() } } })
class AnnotatedWithLambda

@Anno(object { val p = object { @JvmStatic fun main() { throw IllegalArgumentException() } } })
class AnnotatedWithNestedLiteral

@Anno(object { val p: Any get() = object { @JvmStatic fun main() { throw IllegalArgumentException() } } })
class AnnotatedWithNestedLiteralInGetter

@Anno(object { init { object { @JvmStatic fun main() { throw IllegalArgumentException() } } } })
class AnnotatedWithNestedLiteralInInit

@Anno(object : Base(object { @JvmStatic fun main() { throw IllegalArgumentException() } }) { })
class AnnotatedWithSuperCallOfLiteral

class AnnotatedConstructor @Anno(object { @JvmStatic fun main() { throw IllegalArgumentException() } }) constructor()

class AnnotatedParameter(@Anno(object { @JvmStatic fun main() { throw IllegalArgumentException() } }) val x: Int)

class AnnotatedMember {
    @Anno(object { @JvmStatic fun main() { throw IllegalArgumentException() } })
    class Inner

    @Anno(object { @JvmStatic fun main() { throw IllegalArgumentException() } })
    val member = 1

    @Anno(object { @JvmStatic fun main() { throw IllegalArgumentException() } })
    constructor()

    @Anno(object { @JvmStatic fun main() { throw IllegalArgumentException() } })
    fun member() = 1
}

enum class AnnotatedEntries {
    @Anno(object { @JvmStatic fun main() { throw IllegalArgumentException() } })
    A
}

@Anno(object { @JvmStatic fun main() { throw IllegalArgumentException() } })
typealias AnnotatedAlias = Int

class WithSuperCall : Base(object { @JvmStatic fun main() { throw IllegalArgumentException() } })

class WithDelegate : Base by object : Base { @JvmStatic fun main() { throw IllegalArgumentException() } }

class WithDefault(val x: Any = object { @JvmStatic fun main() { throw IllegalArgumentException() } })

class WithSecondary {
    constructor() : this(object { @JvmStatic fun main() { throw IllegalArgumentException() } })
    constructor(x: Int) {
        object { @JvmStatic fun main() { throw IllegalArgumentException() } }
    }
}

enum class WithEntryArgs(val x: Any) {
    A(object { @JvmStatic fun main() { throw IllegalArgumentException() } })
}

enum class WithEntryBody {
    A {
        object Inner { @JvmStatic fun main() { throw IllegalArgumentException() } }
    }
}

val byDelegate by object { @JvmStatic fun main() { throw IllegalArgumentException() } }

val inCall = listOf(object { @JvmStatic fun main() { throw IllegalArgumentException() } })

class Outer {
    class Mid {
        object Deep { @JvmStatic fun main() { throw IllegalArgumentException() } }
    }

    interface I {
        companion object { @JvmStatic fun main() { throw IllegalArgumentException() } }
    }

    init {
        class Local {
            companion object { @JvmStatic fun main() { throw IllegalArgumentException() } }
        }
    }
}

object Visibility {
    @JvmStatic private public fun main() { throw IllegalArgumentException() }
}

object Visibility2 {
    @JvmStatic public private fun main() { throw IllegalArgumentException() }
}

object Visibility3 {
    public @JvmStatic fun main() { throw IllegalArgumentException() }
}

object Visibility4 {
    @JvmStatic protected fun main() { throw IllegalArgumentException() }
}

object Visibility5 {
    @JvmStatic public internal fun main() { throw IllegalArgumentException() }
}

object Visibility6 {
    @JvmStatic internal public fun main() { throw IllegalArgumentException() }
}

object Visibility7 {
    @JvmStatic protected public fun main() { throw IllegalArgumentException() }
}

object Visibility8 {
    @JvmStatic internal protected fun main() { throw IllegalArgumentException() }
}

public internal fun main() { throw IllegalArgumentException() }
public private fun main() { throw IllegalArgumentException() }
