package cases

class EmptyConstructor()

class EmptyPrimaryConstructor constructor()

class EmptyPublicPrimaryConstructor public constructor()

class PrimaryConstructorWithParameter constructor(x: Int)

class PrimaryConstructorWithAnnotation @SafeVarargs constructor()

class PrimaryConstructorWithAnnotationList @[SafeVarargs] constructor()

class PrivatePrimaryConstructor private constructor()

class ProtectedPrimaryConstructor protected constructor()

class InternalPrimaryConstructor internal constructor()

class EmptyConstructorIsCalled() {

    constructor(i: Int) : this()
}

class EmptyConstructorIsNotCalled() {

    constructor(i: Int) : this(i, 1)

    constructor(i: Int, j: Int)
}

open class Base

class SuperIsCalled() : Base() {
    constructor(i: Int) : super()
}

expect class NeedsConstructor()

actual class NeedsConstructor2 actual constructor()

expect annotation class NeedsConstructor3()

actual annotation class NeedsConstructor4 actual constructor()

class ActualConstructorOnly actual constructor()

annotation class Ann()

object Obj

enum class E() { A, B }

data class D(val x: Int)

class WithBody() { val x = 1 }

class Generic<T>()

class WithSuper() : Base()

class Outer() {
    class Nested()
    inner class Inner()
    class NestedCalled() { constructor(x: Int) : this() }
    companion object
}

class CalledInNestedOnly() {
    class N { constructor(x: Int) : this(); constructor() }
}

fun local() {
    class Local()
    val o = object { inner class InLiteral() }
}

class InParameter(val x: Any = object { inner class Hidden() })

class InParameterLambda(val f: () -> Unit = { class InLambda() })

class NoParameters() { val f = { class Seen() } }

sealed class S()

abstract class A()

open class O()

class Multi
    ()

class PublicPrivate public private constructor()

class PrivatePublic private public constructor()

class PublicInternal public internal constructor()

class InternalPublic internal public constructor()

class ProtectedPublic protected public constructor()

class PublicProtected public protected constructor()

class /* c */ Commented /* d */ ()

/** doc */
class Doc()

class Spaced public
constructor()

interface I

value class V(val x: Int)
