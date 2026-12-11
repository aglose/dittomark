package fixtures.redundantvisibilitymodifier

import java.io.Serializable

abstract class A {
    abstract protected fun f()
    abstract val test: String
}

class OverridePublic : A() {
    override public fun f() {}
    override public val test: String = "valid"
}

class PublicOverride : A() {
    public override fun f() {}
    public override val test: String = "valid"
}

class Test1 {
    public fun f() {}
    fun g() {}
    public val str: String = "test"
    val str2: String = "test"
    public var both: Int = 0
        public get
        public set
    public lateinit var late: String

    /** Documented. */
    public fun documented() {}

    // commented
    @Suppress("unused") public fun annotated() {}

    public fun String.extension() {}
    public val String.extensionProperty: Int get() = 0
    public fun <T> generic(t: T) {}
    public fun `back ticked`() {}

    public constructor(a: Int)

    public companion object {
        public fun inCompanion() {}
        public const val CONSTANT = 1
    }

    public object PublicNestedObject {
        public fun inObject() {}
    }

    public class PublicNested {
        public fun deep() {
            public fun localFun() {}
        }
    }

    public interface PublicNestedInterface

    public typealias Alias = String
}

public class PublicClass {
    fun f() {}
}

public interface PublicInterface {
    public fun f()
    public val p: Int
}

public object PublicObject {
    public fun inPublicObject() {}
}

public enum class PublicEnum {
    public ONE,
    TWO {
        public fun inEntry() {}
    },
}

public annotation class PublicAnnotation

public data class PublicData(public val a: Int, val b: Int)

public sealed class PublicSealed

public abstract class PublicAbstract

public fun interface PublicFunInterface {
    public fun run()
}

@Suppress("unused")
public class PublicAnnotated

/** Kdoc. */
public class PublicDocumented

public class `Public Back Ticked`

// top-level functions and properties are not looked at
public fun topLevelPublic() {
    public class LocalPublic
    val o = object : Runnable {
        public override fun run() {}
        public fun other() {}
        public val p = 1
    }
}

public val topLevelPublicProperty = 1

public val topLevelWithAccessor: Int
    get() {
        public class InGetter
        return 1
    }

public val topLevelLambda = {
    public class InLambda {
        public fun inLambdaClass() {}
    }
}

public typealias PublicAlias = String

val literal = object : Runnable {
    public override fun run() {}
    public fun other() {}
}

fun withLocal() {
    public fun localPublic() {}
    val x = fun() {}
}

// ---------------- internal ----------------

private object PrivateObject {
    internal class InternalClass
    internal fun internalFunction() {}
    internal val internalProperty = 1
    internal object InternalObject
    internal interface InternalInterface
    internal typealias InternalAlias = String
    internal var withSetter = 1
        internal set

    /** Documented. */
    internal fun documentedInternal() {}

    // commented
    internal fun commentedInternal() {}

    @Suppress("unused")
    internal fun annotatedInternal() {}

    internal companion object
    internal enum class InternalEnum { internal A, B }
    internal fun `back ticked`() {}
    public internal fun both() {}
}

private class PrivateClass internal constructor(internal val a: Int, internal var b: Int, internal c: Int) {
    internal constructor() : this(0, 0, 0)
    internal companion object Named
    internal init {}
    internal val (x, y) = Pair(1, 2)
    class NotPrivateNested {
        internal fun notReported() {}
    }
}

private class PrivateWithDocumentedParam(
    /** Documented. */
    internal val a: Int,
    // commented
    internal val b: Int,
    /* block */ internal val c: Int,
    @Deprecated("") internal val d: Int,
)

private class PrivateCommentedConstructor
/** Documented. */
internal constructor()

private class PrivateAnnotatedConstructor @Deprecated("") internal constructor()

private class PrivateWithSecondary {
    /** Documented. */
    internal constructor()

    // commented
    internal constructor(a: Int)

    @Deprecated("")
    internal constructor(a: String)
}

private enum class PrivateEnum {
    internal ONE,
    TWO {
        internal fun inEntry() {}
    };

    internal fun member() {}
}

private interface PrivateInterface {
    internal fun f()
}

private data class PrivateData(internal val a: Int)

private annotation class PrivateAnnotation(internal val a: Int)

internal class InternalPrimary internal constructor(val a: Int)

internal class InternalSecondary(val a: Int) {
    internal constructor() : this(0)

    /** Documented. */
    internal constructor(a: String) : this(0)
}

internal class InternalOuter {
    internal class B internal constructor()
    class C internal constructor()
    internal val a: Int = 0
    internal fun f() {}
}

internal class NoModifier constructor(val a: Int) {
    constructor() : this(0)
}

class PublicWithInternal internal constructor(val a: Int) {
    internal constructor() : this(0)
}

internal class InternalPrivate private constructor()

@PublishedApi
internal class Published @PublishedApi internal constructor()

internal class PublishedQualified @kotlin.PublishedApi internal constructor()

internal class PublishedSecondary {
    @PublishedApi
    internal constructor()

    @Deprecated("")
    internal constructor(a: Int)
}

internal class Deprecated1 @Deprecated("") internal constructor()

internal class InternalWithParams internal constructor(internal val a: Int)

internal object InternalObjectHolder {
    internal fun f() {}
}

internal enum class InternalEnumClass internal constructor(val a: Int) {
    ONE(1),
}

internal class A1
internal fun f1() {}

fun localHolder() {
    class Local internal constructor(internal val a: Int) {
        internal fun f() {}
        internal val p = 1
        internal class Nested {
            internal fun g() {}
        }
        internal inner class Inner
    }
    internal class InternalLocal
    val o = object : Runnable {
        override fun run() {}
        internal fun other() {}
    }
    val lambda = {
        class InLambda {
            internal fun inLambda() {}
        }
    }
}

val topLevelObject = object : Runnable {
    override fun run() {}
    internal fun inTopLevelLiteral() {}
}

val topLevelLazy by lazy {
    object : Runnable {
        override fun run() {}
        internal fun inLazyLiteral() {}
    }
}

val topLevelCall = listOf(object : Runnable {
    override fun run() {}
    internal fun inArgumentLiteral() {}
})

val topLevelLambdaInternal = {
    class InLambda2 {
        internal fun inLambda2() {}
    }
}

fun expressionBody() = object : Runnable {
    override fun run() {}
    internal fun inExpressionBody() {}
}

fun defaultParam(r: Runnable = object : Runnable {
    override fun run() {}
    internal fun inDefault() {}
}) {}

class Holder {
    val memberObject = object : Runnable {
        override fun run() {}
        internal fun inMemberLiteral() {}
    }

    val withGetter: Runnable
        get() = object : Runnable {
            override fun run() {}
            internal fun inGetterLiteral() {}
        }

    init {
        class InInit {
            internal fun inInit() {}
        }
    }

    fun member() {
        class InMember {
            internal fun inMember() {}
        }
    }

    class SuperArg : Base(object : Runnable {
        override fun run() {}
        internal fun inSuperArg() {}
    })

    class Delegating : Runnable by object : Runnable {
        override fun run() {}
        internal fun inDelegate() {}
    }
}

open class Base(val r: Runnable)

class WithSerializable : Serializable

private class PrivateUnnamedCompanion {
    internal companion object {
        internal fun inPrivateCompanion() {}
    }
}

private class PrivateOuter {
    class PublicInPrivate {
        internal companion object
    }
    private class PrivateInPrivate {
        internal companion object
    }
}

enum class WithArgs(val r: Runnable) {
    ONE(object : Runnable {
        override fun run() {}
        internal fun inEnumArg() {}
    }),
}

class DefaultInPrimary(
    val r: Runnable = object : Runnable {
        override fun run() {}
        internal fun inPrimaryDefault() {}
    },
)

internal class InternalWithBlockComment /* why */ internal constructor()

internal class InternalAnnotationGroup @[Deprecated("") PublishedApi] internal constructor()

internal class InternalNotPublished @[Deprecated("")] internal constructor()

internal object InternalObjectWithCtor {
    internal class Inside internal constructor()
}

fun typeModifiers(block: suspend () -> Unit, list: List<out Any>) {}

internal inline fun <reified T> inlineInternal() {}

private typealias PrivateAlias = String
