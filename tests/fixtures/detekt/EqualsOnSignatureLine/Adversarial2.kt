package cases

enum class E {
    A {
        override fun f()
            = 1
    };

    abstract fun f(): Int
}

class Ctor {
    constructor() {
        fun inSecondaryConstructor()
            = 1
    }

    val withSetter: Int = 0
        set(value) {
            fun inSetter()
                = 1
        }

    companion object {
        fun inCompanion()
            = 1
    }
}

interface I {
    fun inInterface()
        = 1
}

object O {
    fun inObject()
        = 1
}

fun docBetween() /** doc */
    = 1

fun docBetweenAfterBreak()
    /** doc */ = 1

fun docMultiline() /** a
    b */ = 1

fun twoComments() /* a */ // b
    = 1

fun <T> generic(): T where T : Any, T : Comparable<T>
    = TODO()

context(a: Int)
fun withContext()
    = a

fun String.ext()
    = this

val lambdaHolder = listOf(1).map {
    fun inLambdaTopLevel()
        = it
}

val objectHolder = object {
    val p: Int
        get() {
            fun inGetterOfObject()
                = 1
            return inGetterOfObject()
        }
}

class WithAnonymousDefault(val f: () -> Int = fun()
    = 1)

annotation class Ann

@Ann fun annotated()
    = 1

@Suppress("EqualsOnSignatureLine") class SuppressedClass {
    fun member()
        = 1
}

fun onOneLine() = 1; fun onTheNext()
    = 2
