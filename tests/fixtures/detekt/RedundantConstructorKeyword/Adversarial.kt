@file:Suppress("unused")

package fixtures.redundantconstructorkeyword.adversarial

annotation class Marker

interface WithCtor constructor()

fun interface FunWithCtor constructor() {
    fun run()
}

object ObjWithCtor constructor()

class CommentBeforeTypeParams /* c */ <T> constructor(val t: T)

class CommentInsideTypeParams<T /* c */> constructor(val t: T)

class CommentAfterTypeParams<T> /* c */ constructor(val t: T)

class LineCommentAfterName // why
    constructor(val t: Int)

class Where<T> constructor(val t: T) where T : Any

class Multi
    constructor(
        val a: Int,
        val b: Int,
    ) {
    class Inner
        constructor()
}

@Marker class Annotated constructor()

@Suppress("RedundantConstructorKeyword")
class Suppressed constructor()

class SuppressedInner {
    @Suppress("RedundantConstructorKeyword")
    class Inner constructor()
    class NotSuppressed constructor()
}

class Delegating constructor(r: Runnable) : Runnable by r

class WithBody constructor() {
    constructor(a: Int) : this()

    val o = object : Runnable {
        override fun run() {
            class InLiteral constructor(val a: Int)
        }
    }

    val l = {
        class InLambda constructor()
        data class DataInLambda constructor(val x: Int)
    }

    init {
        class InInit constructor()
    }

    val p: Int
        get() {
            class InGetter constructor()
            return 1
        }

    companion object {
        class InCompanion constructor()
    }
}

enum class E {
    A {
        inner class InEntry constructor()
    };

    class InEnum constructor()
}

class constructor constructor()

class Tabbed	constructor	()

class `constructor`<T> constructor()

inner class TopInner constructor()

private class PrivateClass constructor()

internal class InternalClass constructor()

expect class Expect constructor()

actual class Actual actual constructor()

class Protected protected constructor()

class Public public constructor()

class EmptyKdoc /***/ constructor()

class EmptyBlock /**/ constructor()

class ContextAnn @Marker() constructor()

class ConstructorOnly
constructor

class AfterConstructorOnly constructor()

fun withDefault(a: Any = object {
    fun f() {
        class InDefault constructor()
    }
}) {}
