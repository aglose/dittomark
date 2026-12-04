package cases

val a = 1

object Test {
    val a = 1
}

class Test1 {
    object NestedTest {
        val a = 1
    }
}

class Test2 {
    companion object {
        val a = 1
        public val b = 1
    }
}

interface Test3 {
    val a: Int
}

class Test4(val a: Int)

/* comment */ class Test5(val a: Int)

/**
 * Comment
 */
val documented = 1

class Test6 {
    /**
     * Comment
     */
    val a = 1
}

interface I {
    /**
     * Comment
     */
    val a: Int
}

class Test7 : I {
    override val a = 1
}

class Test8 {
    internal val a = 1
    private val b = 1
}

fun commented(x: Int) {
    var a = x
}

internal class NoComments {
    public val a = 1
    val b = 1
}

private class NoComments2 {
    public val a = 1
    val b = 1
}

class Test9() {
    constructor(a: Int) : this()
}

class Test10(internal val a: Int)
class Test11(b: Int)

internal class Test12(val a: Int)

/**
 * @property a int1
 * [b] int2
 * @property [c] int3
 * @param d int4
 */
class Test13(
    val a: Int,
    val b: Int,
    val c: Int,
    val d: Int,
    /**
     * Some docs.
     */
    val e: Int
)

private object Test14 {
    val a = 1
}

open class Test15 {
    protected val a = 1
}

/**
 * Class description
 *
 * @property bar Property description
 */
class Foo {
    val bar = 2
}

/**
 * Class description
 *
 * @property bar Property description
 */
object FooObject {
    val bar = 2
}

class Outer {
    class Inner {
        val i = 0

        class InnerInner {
            val ii = 0
        }
    }
}

class Outer2 {
    inner class Inner {
        val i = 0
    }
}

object Outer3 {
    class Inner {
        val i = 0
    }
}

/**
 * Class description
 *
 * @property bar Property description
 */
class Foo2 {
    val bar: Int = 0
    class inner {
        val bar: Int = 0
    }
}

class Foo3 {
    val bar: Int = 0
    /**
     * Class description
     *
     * @property bar Property description
     */
    class inner {
        val bar: Int = 0
    }
}

internal class Outer4 {
    class Inner {
        val i = 0
    }
}

internal class Outer5 {
    inner class Inner {
        val i = 0
    }
}

class Outer6(val a: Int) {
    class Inner(val b: Int) {
        class InnerInner(val c: Int)
    }
}

class Outer7(val a: Int) {
    inner class Inner(val b: Int)
}

object Outer8 {
    class Inner(val a: Int)
}

internal class Outer9(val a: Int) {
    class Inner(val b: Int)
}

internal class Outer10(val a: Int) {
    inner class Inner(val b: Int)
}

/**
* This is PublicEnum
*/
enum class PublicEnum {
    Foo,
    Bar,
}

/**
* This is PublicEnum
*/
enum class DocumentedEnum {
    /**
    * This is For
    */
    Foo,
    /**
    * This is Bar
    */
    Bar,
}

/**
* This is PrivateEnum
*/
private enum class PrivateEnum {
    Foo,
    Bar,
}
/**
* This is InternalEnum
*/
internal enum class InternalEnum {
    Foo,
    Bar,
}

// --- beyond the Spec -------------------------------------------------------------------------

/**
 * The references are plain substring tests on the comment's text:
 * @property names documents `name` too, and so does @param values for `value`.
 * A [linked] name counts, [linkedNot]x and [ spaced ] do not; neither does @property  twoSpaces
 * nor
 * @property
 * nextLine
 */
class Substrings(
    val name: Int,
    val value: Int,
    val linked: Int,
    val linkedNot: Int,
    val spaced: Int,
    val twoSpaces: Int,
    val nextLine: Int,
    val `quoted name`: Int,
    private val hidden: Int,
    protected val guarded: Int,
    override val overridden: Int,
    vararg val many: Int,
    plain: Int,
    @Deprecated("x") /** Documented in place. */ val inPlace: Int,
    // a plain comment is not documentation
    val commented: Int,
) : WithOverridden {
    val name2 = 1
    val value = 1
    val names = 1
    var linked = 1
    val unlinked = 1

    /** Documented in place. */
    val inPlace2 = 1

    @Deprecated("x")
    /** Documented after the annotation. */
    val afterAnnotation = 1

    val beforeInitializer = /** Before the initializer: the property's doc comment. */ 1

    val withGetter: Int
        /** The getter's doc comment is not the property's. */
        get() = 1

    lateinit var late: String
    const val constant = 1
    val delegated by lazy { 1 }
    val String.extension: Int get() = 1
    val <T> T.generic: Int get() = 2
    protected val guardedMember = 1
    override val fromInterface = 1
    public override val publicOverride = 1
    val `backticked member` = 1

    fun member() {
        val local = 1
        val o = object {
            val inLocalObject = 1
        }
    }

    val literal = object {
        val inObjectLiteral = 1
    }

    init {
        val inInit = 1
    }
}

interface WithOverridden {
    val overridden: Int
    val fromInterface: Int
    val publicOverride: Int
}

open class ProtectedHolder {
    protected class InProtected(val ctorProperty: Int) {
        val memberProperty = 1
        protected val protectedMember = 1
    }

    protected object ProtectedObject {
        val inProtectedObject = 1
    }

    protected enum class ProtectedEnum { A, B }

    protected val guarded = 1

    private class Hidden(val ctorProperty: Int) {
        val memberProperty = 1
        enum class E { A }
    }
}

class PrivateConstructor private constructor(val stillPublic: Int)

class InternalConstructor internal constructor(val alsoPublic: Int)

class AnnotatedConstructor @JvmOverloads constructor(val annotated: Int = 1)

data class Data(val x: Int, var y: Int)

value class Wrapper(val wrapped: Int)

annotation class Ann(val parameter: String)

enum class WithValues(val number: Int) {
    A(1),

    /** Documented entry. */
    B(2),

    // a plain comment is not documentation
    C(3) {
        val inEntry = 1
        override val abstractOne = 1
    },
    ;

    open val abstractOne = 0
}

val (first, second) = 1 to 2

var topLevelVar = 1

const val TOP_CONST = 1

private val topPrivate = 1

internal val topInternal = 1

protected val topProtected = 1

val String.topExtension: Int get() = 1

fun outer() {
    class Local(val inLocalClass: Int) {
        val member = 1
    }
    enum class LocalEnum { A }
}

val holder = object {
    val inTopLevelObjectLiteral = 1
}

class Delegating(base: Any = object { val inDefault = 1 }) : Base(object { val inSuperCall = 1 }) {
    constructor(a: Int) : this(object { val inDelegation = 1 })
}

open class Base(x: Any)
