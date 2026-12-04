package fixtures.redundantconstructorkeyword

annotation class Ann

// --- must report ---

data class DataFoo constructor(val foo: Int)

abstract class AbstractFoo constructor(val foo: Int)

class AnnotatedParam constructor(@Ann x: Double) {
    val y = x
}

annotation class AnnotationFoo constructor(val foo: Int)

class Generic<T> constructor(val foo: T)

class Spaced    constructor   (val foo: Int)

class NextLine
constructor(val foo: Int)

class NoParams constructor()

class WithSuper constructor(val foo: Int) : Any()

class Outer {
    class Nested constructor(val foo: Int)
    inner class Inner constructor(val foo: Int)
    companion object {
        class InCompanion constructor(val foo: Int)
    }
}

object Holder {
    class InObject constructor(val foo: Int)
}

fun local() {
    class Local constructor(val foo: Int)
}

enum class Colour constructor(val rgb: Int) {
    RED(0xFF0000),
}

sealed class Sealed constructor(val foo: Int)

value class Wrapped constructor(val foo: Int)

class `Back Ticked` constructor(val foo: Int)

class CommentAfter constructor /* after */ (val foo: Int)

/** KDoc on the class. */
class WithKdoc constructor(val foo: Int)

// --- must not report ---

data class Plain(val foo: Int)

class WithComments
// my comment
constructor(val foo: Int)

class WithBlockComment /* why */ constructor(val foo: Int)

class WithTwoComments
// one
/* two */
constructor(val foo: Int)

class PrivateFoo private constructor(val foo: Int)

class InternalFoo internal constructor(val foo: Int)

class AnnotatedFoo @Ann constructor(val foo: Int)

class Secondary {
    constructor(foo: Int)
}

class NoConstructor

class WithDocComment
/** Documented. */
constructor(val foo: Int)

class WithInlineDocComment /** Documented. */ constructor(val foo: Int)

object Obj {
    class DeepObject constructor()
}

val literal = object {
    fun f() {
        class DeepLocal constructor()
    }
}
