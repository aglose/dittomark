package cases

/** Some doc */
class TestInner {
    inner class Inner
}

/** Some doc */
class TestInnerObject {
    object Inner
}

/** Some doc */
class TestInnerInterface {
    interface Something
}

/** Some doc */
class TestNested {
    class Nested
}

/** Some doc */
class TestNestedPublic {
    public class Nested
}

/** Some doc */
class TestNestedPrivate {
    private class Nested
}

private class PrivateTop {}

internal class InternalTop {}

object o

internal class InternalOuter {
    class Nested
    inner class Inner
    interface InnerInterface
    object InnerObject
}

/**
 * Class docs not being recognized.
 */
object Main {
    /**
     * The entry point for the application.
     *
     * @param args The list of process arguments.
     */
    @JvmStatic
    fun main(args: Array<String>) {
    }
}

fun anonymous(args: Array<String>) {
    val value = object : Iterator<Int> {
        override fun hasNext() = true
        override fun next() = 1
    }
}

/**
 * This interface is an example
 */
fun interface Example {
    /**
     * Trigger when done
     */
    fun onComplete()
}

fun interface Interface {
    /**
    * This method has a comment but
    * the parent interface does not
    */
    fun abstractMethod()
}

/**
 * Sample KDoc for parent class.
 */
open class Test {
    protected class ProtectedClass
    protected inner class ProtectedInner
    protected interface ProtectedInterface
    protected object ProtectedObject
    protected companion object { }
    protected class WithNested {
        class NestedInProtected
        object ObjectInProtected
    }
}

public object PublicObject
public class PublicClass {
    public companion object
}

/** Some doc */
public class PublicWithContent {
    public companion object {
        public val x: String = ""
    }
}
/** Some doc */
public class DefaultPublicWithContent {
    companion object {
        public val x: String = ""
    }
}
/** Some doc */
public class PublicEmpty {
    public companion object
}
/** Some doc */
public class DefaultPublicEmpty {
    companion object
}

/** Some doc */
public class ContentClass {
    public companion object Companion {
        public val x: String = ""
    }
}
/** Some doc */
public class EmptyPublic {
    public companion object Companion
}
/** Some doc */
public class EmptyDefaultPublic {
    companion object Companion
}
/** Some doc */
public class ContentDefaultPublic {
    companion object Companion{
        public val x: String = ""
    }
}
/** Some doc */
public class BacktickCompanion {
    companion object `Companion`
}

/** Some doc */
public class NamedContentClass {
    public companion object Content {
        public val x: String = ""
    }
}
/** Some doc */
public class BracesClass {
    public companion object Braces {}
}
/** Some doc */
public class EmptyClass {
    public companion object Empty
}

public class PublicObject2 {
    internal companion object
}
public class PublicClass2 {
    private companion object
}

/**
* This is PublicEnum
*/
enum class PublicEnum {
    Foo,
    Bar,
}

enum class UndocumentedEnum {
    Foo,
    Bar {
        class InEntry
        object ObjectInEntry
    },
}

private enum class PrivateEnum {
    Foo,
    Bar,
}
internal enum class InternalEnum {
    Foo,
    Bar,
}

// --- beyond the Spec -------------------------------------------------------------------------

// a plain comment is not documentation
class PlainComment

/* neither is a block comment */
class BlockComment

/** Some doc */
class CommentedCompanion {
    // a comment above a companion without a name: the finding is at the comment
    companion object {
        const val X = 1
    }

    /* block */ companion object Named
}

@Deprecated("x")
/** The doc comment after the annotation still documents the class. */
class DocAfterAnnotation

@Deprecated("x") /** Same, between annotation and modifier. */ public class DocInsideModifiers

class /** A doc comment anywhere among the class's parts counts. */ DocAfterKeyword

class DocBeforeBody /** Before the body. */ {
    class Inside
}

/** First. */
/** Second: only this one is the class's, but that is enough. */
class TwoDocs

/** Doc separated by a blank line still binds. */

class DocThenBlankLine

/** Doc with a comment in between. */
// comment
class DocThenComment

fun localDeclarations() {
    class Local
    object LocalObject
    interface LocalInterface
    val lambda = {
        class InLambda
    }
}

val topLevelProperty = object {
    inner class InObjectLiteral
    class NestedInObjectLiteral
    object ObjectInObjectLiteral
}

/** Some doc */
class WithInit(val delegate: Any = object { class InDefault }) : Base(object { class InSuperCall }) {
    init {
        class InInit
    }

    val p = run {
        class InInitializer
        1
    }

    constructor() : this(object { class InDelegationCall })

    class Deep {
        class Deeper {
            inner class Deepest
            interface DeepInterface
            object DeepObject
            private class Hidden {
                class NotReported
            }
        }
    }

    internal object InternalObject {
        class NotReportedEither
    }

    annotation class Ann
    data class Data(val x: Int)
    sealed class Sealed
    value class Value(val v: Int)
    enum class Nested { A }
    sealed interface SealedInterface
    data object DataObject
    public inner class ExplicitInner
    abstract class `backticked name`
}

open class Base(x: Any)

typealias Alias = Base

interface TopInterface {
    class InInterface
    interface NestedInterface
    companion object
}

internal interface InternalInterface {
    class InInternalInterface
}

annotation class TopAnnotation

expect class Expected

actual class Actual

external class External
