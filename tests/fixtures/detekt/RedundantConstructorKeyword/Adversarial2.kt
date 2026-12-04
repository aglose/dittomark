package adv

annotation class Ann

class Generic<T> constructor(val t: T)
class GenericComment<T> /* c */ constructor(val t: T)
class GenericInnerComment<T /* c */> constructor(val t: T)
class Where<T> constructor(val t: T) where T : Any
class LineBreak
constructor(val x: Int)
class LineBreakComment
// c
constructor(val x: Int)
class Doc /** d */ constructor(val x: Int)
annotation class AnnClass constructor(val x: Int)
@JvmInline value class V constructor(val x: Int)
enum class E constructor(val x: Int) { A(1) }
data class D constructor(val x: Int)
class `Back tick` constructor()
class Annotated @Ann constructor()
class AnnotatedComment /* c */ @Ann constructor()
sealed class Sealed constructor()
abstract class Abstract constructor() : Sealed()
class Supers constructor() : Abstract(), Runnable { override fun run() {} }
class NoParens constructor

fun locals() {
    class Local constructor(val x: Int)
    val o = object {
        inner class InObject constructor()
    }
    listOf(1).map { class InLambda constructor(); InLambda() }
}

class Outer {
    class Nested constructor()
    inner class Inner constructor()
    companion object {
        class InCompanion constructor()
    }
}

@Suppress("RedundantConstructorKeyword")
class Suppressed constructor()

class SuppressedOnConstructor @Suppress("RedundantConstructorKeyword") constructor()
