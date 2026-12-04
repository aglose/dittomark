package inheritance

class A : Any()
class B : Object()
class C : An()
class D : Any (), Comparable<D> {
    override fun compareTo(other: D) = 0
}
class E : kotlin.Any()
class F : Runnable, Any() {
    override fun run() {}
}
class G : Any(), Object()
interface I
class H : I, Any(/* nothing */)
object O : Any()
/** Documented. */
class Documented : Any()

@Suppress("UnnecessaryInheritance")
class Suppressed : Any()

class Outer : Any() {
    class Nested : Object()
    companion object : Any()
    /** A named companion would be here. */
    object Inner : Any()
    val literal = object : Any() {}
    fun local() {
        class Local : Any()
        val x = object : Object() {}
    }
}

class WithCompanion {
    // comment above the companion
    companion object : Any()
}

class WithDocCompanion {
    /** Doc above the companion. */
    private companion object : Object()
}

class WithAnnotatedCompanion {
    @JvmStatic
    companion object : Any()
}

enum class En { Any(), Object() }
class J : Any by delegate
class K : Any
class `Any`() : `Any`()
data class L(val x: Int) : Any()
class M<T> : Any() where T : Any

fun topLevelFunction() {
    class LocalInTopLevel : Any()
    val x = object : Object() {}
    val y = object : Any() {
        val z = object : Any() {}
    }
    fun inner() {
        class Deeper : Object()
    }
}

val topLevelLiteral = object : Any() {}
val topLevelLambda = {
    class InLambda : Any()
    /** doc */ object : Any() {}
}

/** Doc on a top-level object without a body. */
@Deprecated("x") internal object Annotated : Object()

enum class WithBody {
    A {
        val o = object : Any() {}
    };
}

interface WithNested {
    class InInterface : Any()
}
