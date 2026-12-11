@file:Suppress("unused")

package fixtures.redundantvisibilitymodifier.adversarial

annotation class Ann(val v: String = "")

interface I {
    fun x()
}

open class Base(val a: Any? = null)

// ---- PublishedApi spellings ----

internal class P1 @[PublishedApi] internal constructor()

internal class P2 @PublishedApi() internal constructor()

internal class P3 @[Ann PublishedApi] internal constructor()

@PublishedApi
internal class P4 internal constructor()

internal class P5 @Ann("PublishedApi") internal constructor()

internal class P6 {
    @[Ann PublishedApi]
    internal constructor()

    @kotlin.PublishedApi
    internal constructor(a: Int)

    @Ann /* c */ internal constructor(a: String)
}

internal class `Back Ticked` internal constructor()

internal class GenericInternal<T> internal constructor(val t: T)

internal sealed class SealedInternal internal constructor() {
    internal class Sub internal constructor() : SealedInternal()
    internal object Obj : SealedInternal()
}

internal abstract class AbstractInternal protected constructor() {
    internal constructor(a: Int) : this()
}

internal object InternalObj {
    internal class InObj internal constructor()
}

internal interface InternalIface {
    internal class InIface internal constructor()
    internal companion object {
        internal class InCompanionOfIface internal constructor()
    }
}

// ---- local-ness of the containing class ----

class Delegated : I by object : I {
    override fun x() {}
    internal fun inDelegate() {}
}

class DelegatedParen : I by (object : I {
    override fun x() {}
    internal fun inParenDelegate() {}
})

class SuperArg : Base(object {
    internal fun inSuperArg() {}
})

class SuperLambda : Base({
    class InSuperLambda {
        internal fun inSuperLambda() {}
    }
})

enum class WithArgs(val a: Any) {
    ONE(object {
        internal fun inEntryArg() {}
    }),
    TWO(1) {
        internal fun inEntryBody() {}
        val o = object {
            internal fun inEntryLiteral() {}
        }
        inner class InEntry {
            internal fun inEntryClass() {}
        }
    };

    private class PrivInEnum {
        internal fun inPrivInEnum() {}
    }
}

class Secondary : Base {
    constructor() : super(object {
        internal fun inDelegationArg() {}
    })

    constructor(a: Int) : super() {
        class InCtorBody {
            internal fun inCtorBody() {}
        }
    }
}

class Members(val p: Any = object {
    internal fun inCtorDefault() {}
}) {
    val a = object {
        internal val nested = object {
            internal fun twoDeep() {}
        }
        internal fun oneDeep() {}
    }

    val b: Any
        get() = object {
            internal fun inGetterExpr() {}
        }

    var c: Any = 1
        set(value) {
            class InSetter {
                internal fun inSetter() {}
            }
            field = value
        }

    init {
        class InInit {
            internal fun inInit() {}
            internal companion object {
                internal fun inLocalCompanion() {}
            }
        }
    }

    fun f() = object {
        internal fun inExprBody() {}
    }

    companion object {
        internal fun inCompanion() {}
        private class PrivInCompanion internal constructor(internal val a: Int) {
            internal object Deep {
                internal fun notPrivateOwner() {}
            }
        }
    }

    private companion object Named2 {
        internal fun inPrivateCompanion() {}
    }

    private inner class PrivInner {
        internal fun inPrivInner() {}
        internal override fun toString() = ""
        override internal fun hashCode() = 0
        internal abstract fun abs()
        internal lateinit var late: String
        internal const val C = 1
        internal suspend fun sus() {}
        internal inline fun <reified T> inl() {}
        internal operator fun plus(o: Any) = this
        internal infix fun inf(o: Any) = this
        internal tailrec fun tail() {}
        internal external fun ext()
        internal fun String.extFun() {}
        internal val String.extProp get() = 1
        internal var withAccessors = 1
            internal get
            internal set
        @Ann internal @Ann("x") fun betweenAnnotations() {}
        internal
        fun onNextLine() {}
    }
}

@Ann("internal")
private class AnnotatedPrivate {
    @Ann("internal") fun notInternal() {}
    @Suppress("RedundantVisibilityModifier") internal fun suppressed() {}
    @Ann(v = "internal") internal fun annotatedInternal() {}
}

@Suppress("RedundantVisibilityModifier")
private class SuppressedOwner internal constructor(internal val a: Int) {
    internal fun f() {}
    public fun g() {}
    public class C
}

private class TypeParams<internal T> {
    fun <internal U> f() {}
    fun g(internal a: Int) {}
    fun h() {
        internal val local = 1
        internal fun localFun() {}
        internal class LocalClass
    }
    val lambda = { internal: Int -> internal }
}

private fun interface PrivFun {
    internal fun run()
}

private typealias PrivAlias = String

private val privateProp = object {
    internal fun inPrivateProp() {}
}

private fun privateFun() {
    class InPrivateFun {
        internal fun inPrivateFun() {}
    }
}

// ---- comments around the declaration ----

private class Comments {
    // far away

    internal fun blankLineAfterComment() {}

    // one
    // two
    internal fun twoComments() {}

    /* block */ internal fun blockSameLine() {}

    /* block */
    internal fun blockAbove() {}

    /** doc */

    internal fun docWithBlank() {}

    /** doc */
    // then plain
    internal fun docThenPlain() {}

    // plain
    /** then doc */
    internal fun plainThenDoc() {}

    fun before() {} // trailing of before
    internal fun afterTrailing() {}

    fun before2() {} /* trailing block */ internal fun sameLineAfterBlock() {}

    @Ann // annotation comment
    internal fun commentAfterAnnotation() {}

    /** doc */ @Ann internal fun docAnnotated() {}

    internal /* inside */ fun commentInsideModifiers() {}

    // before class
    internal class CommentedClass

    // before init
    internal init {}

    // before ctor
    internal constructor()

    /** doc on object */
    internal object CommentedObject

    // before alias
    internal typealias CommentedAlias = String

    // before property
    internal val commentedProperty = 1
}

private class FirstMember { // trailing on brace
    internal fun firstAfterTrailing() {}
}

private class FirstMember2 {/* glued */ internal fun gluedComment() {}
}

private enum class CommentedEntries {
    // before entry
    internal A,

    /** doc entry */
    internal B,
    internal C
}

private class CommentedParams(
    /** doc */ internal val a: Int,
    /* block */
    internal val b: Int,
    // line
    /** doc after line */
    internal val c: Int, // trailing
    internal val d: Int,
    @Ann
    internal val e: Int,
    internal
    val f: Int,
    internal vararg val g: Int,
)

private class CtorComments /* c */ internal constructor()

private class CtorComments2 // c
internal constructor()

private class CtorComments3 @Ann /* c */ internal constructor()

// ---- public ----

public class Pub<T> public constructor(public val a: T) {
    public val (x, y) = Pair(1, 2)
    public var v: Int = 0
        public set
    public fun f(public a: Int) {
        public val local = 1
        public var localVar = 2
        public val (d1, d2) = Pair(1, 2)
        public class Local {
            public fun inLocal() {}
        }
        public object LocalObj
        val lambda = {
            public fun inLambda() {}
            public val inLambdaVal = 1
        }
    }
    public inner class Inner
    public annotation class AnnClass
    public enum class En { public X }
    public data object DataObj
    public companion object
    public override fun toString() = ""
    public final override fun hashCode() = 0
    public abstract fun abs()
    public open fun open() {}
    public init {}
}

public
class NextLinePub

public /* c */ class CommentPub

@Ann public class AnnPub

public @Ann class AnnPub2

public fun <T> T.topLevelGeneric() {
    public fun nested() {}
}

public val topLevelWithGetter: Int
    get() {
        public val inGetter = 1
        public fun inGetterFun() {}
        return inGetter
    }

public var topLevelDelegated by lazy {
    public val inDelegate = 1
    inDelegate
}

public fun topLevelDefault(a: Any = object {
    public fun inDefault() {}
    public val inDefaultVal = 1
}) {}

@Suppress("RedundantVisibilityModifier")
public class SuppressedPub {
    public fun f() {}
}

class SuppressedMember {
    @Suppress("RedundantVisibilityModifier")
    public fun f() {
        public fun nested() {}
    }

    @Suppress("RedundantVisibilityModifier")
    public val p = 1

    @Suppress("RedundantVisibilityModifier")
    public class C
}

public expect class ExpectPub

public actual class ActualPub

public value class ValuePub(val a: Int)

public external class ExternalPub

object Holder2 {
    public fun inObject() {}
    public val inObjectVal = 1
    public var inObjectVar = 1
    public const val CONST = 1
    public lateinit var late: String
    public val String.ext get() = 1
    public fun `back ticked name`() {}
    public val `back ticked val` = 1
    public class `Back Ticked Class`
}

// ---- which comments the parser binds to a member ----

private class Glue {
    fun a() {}/* glued trailing */ internal fun afterGluedTrailing() {}
    fun b() {};/* after semicolon */ internal fun afterSemicolon() {}
    fun c() {} /** doc trailing */ internal fun afterDocTrailing() {}
    fun d() {} /* x */ // y
    internal fun afterTwoTrailing() {}
    fun e() {} /* x */
    // y
    internal fun afterTrailingThenLine() {}
}

private class Glue2 { /* x */ // y
    internal fun afterTwoOnBrace() {}
}

private class Glue3 { /* x */
    // y
    internal fun afterBraceThenLine() {}
}

private class Glue4 {
    /* x */ /* y */
    internal fun twoBlocksOneLine() {}

    /* x */ /* y */ internal fun twoBlocksSameLine() {}

    // a

    // b
    internal fun gapBetweenComments() {}

    val p = 1 // trailing p
    // above
    internal val afterTrailingAndAbove = 1
}

private enum class Glue5 {
    A,/* glued */ internal B, /* spaced */ internal C,
    // above
    internal D;/* glued after semicolon */ internal fun f() {}
}

private class Glue6(/* glued */ internal val a: Int,/** glued doc */ internal val b: Int, internal val c: Int /* trailing */, internal val d: Int)
