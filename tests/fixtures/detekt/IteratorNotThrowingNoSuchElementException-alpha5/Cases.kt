package cases

import java.util.NoSuchElementException
import kotlin.collections.Iterator as It
import kotlin.collections.List as Iterator2
import kotlin.collections.MutableIterator as Mut

// reports IteratorNotThrowingNoSuchElementException, IteratorHasNextCallsNextMethod
class IteratorImpl2 : Iterator<String> {
    override fun hasNext(): Boolean {
        next()
        return true
    }

    override fun next(): String {
        return ""
    }
}

class IteratorImplContainer {
    // reports IteratorNotThrowingNoSuchElementException, IteratorHasNextCallsNextMethod
    object IteratorImplNegative3 : Iterator<String> {
        override fun hasNext(): Boolean {
            next()
            return true
        }

        override fun next(): String {
            throw IllegalStateException()
        }
    }
}

// reports IteratorNotThrowingNoSuchElementException, IteratorHasNextCallsNextMethod
interface InterfaceIterator : Iterator<String> {
    override fun hasNext(): Boolean {
        next()
        return true
    }

    override fun next(): String {
        return ""
    }
}

// reports IteratorNotThrowingNoSuchElementException, IteratorHasNextCallsNextMethod
abstract class AbstractIterator : Iterator<String> {
    override fun hasNext(): Boolean {
        if (true) {
            next()
        }
        return true
    }

    override fun next(): String {
        return ""
    }
}

class IteratorImplOk : Iterator<String> {

    override fun hasNext(): Boolean {
        return true
    }

    override fun next(): String {
        if (!hasNext()) throw NoSuchElementException()
        return ""
    }

    // next method overload should not be reported
    private fun next(i: Int) {
    }
}

class NoIteratorImpl

abstract class AbstractIteratorNotOverridden : Iterator<String>

// The first function of the name is the one looked at, whatever its parameters.
class OverloadFirst : Iterator<String> {
    private fun hasNext(i: Int): Boolean {
        return next().isEmpty()
    }

    private fun next(i: Int) {
    }

    override fun hasNext(): Boolean = true

    override fun next(): String {
        if (!hasNext()) throw NoSuchElementException()
        return ""
    }
}

class QualifiedSuper : kotlin.collections.Iterator<String> {
    override fun hasNext(): Boolean = this.next() != ""
    override fun next(): String = throw java.util.NoSuchElementException()
}

class OtherReceiver(private val other: Iterator<String>) : Iterator<String> {
    override fun hasNext(): Boolean = other.next() != ""
    override fun next(): String = other.next()
}

class Aliased : It<String> {
    override fun hasNext(): Boolean = next() != ""
    override fun next(): String = ""
}

class AliasedToSomethingElse : Iterator2<String> {
    override fun hasNext(): Boolean = next() != ""
    override fun next(): String = ""
}

class AliasedMutable : Mut<String> {
    override fun hasNext(): Boolean = next() != ""
    override fun next(): String = ""
    override fun remove() {}
}

class MutableOne : MutableIterator<String> {
    override fun hasNext(): Boolean = next() != ""
    override fun next(): String = ""
    override fun remove() {}
}

class Delegated(inner: Iterator<String>) : Iterator<String> by inner {
    override fun hasNext(): Boolean = next() != ""
}

open class Base
class WithConstructorCall : Base(), Iterator<String> {
    override fun hasNext(): Boolean = next() != ""
    override fun next(): String = ""
}

open class Iterator3<T>
class CallEntryNamedIterator : cases.sub.Iterator<String>() {
    fun hasNext(): Boolean = next() != ""
    fun next(): String = ""
}

class NotACall : Iterator<String> {
    val next = ""
    override fun hasNext(): Boolean = next != "" && ::next.name != ""
    override fun next(): String = if (hasNext()) "" else throw NoSuchElementException("none")
}

class NestedInLambda : Iterator<String> {
    override fun hasNext(): Boolean = listOf(1).any { next() != "" }
    override fun next(): String {
        listOf(1).forEach { _ -> throw NoSuchElementException() }
        return ""
    }
}

class ThrowsVariable : Iterator<String> {
    override fun hasNext(): Boolean = false
    override fun next(): String {
        val e = NoSuchElementException()
        throw e
    }
}

class ThrowsParenthesized : Iterator<String> {
    override fun hasNext(): Boolean = false
    override fun next(): String {
        throw (NoSuchElementException())
    }
}

class Backticked : `Iterator`<String> {
    override fun `hasNext`(): Boolean = next() != ""
    override fun `next`(): String = ""
}

class PropertyNamedHasNext : Iterator<String> {
    val hasNext: () -> Boolean = { next() != "" }
    override fun hasNext(): Boolean = false
    override fun next(): String = ""
}

class Outer {
    companion object : Iterator<String> {
        override fun hasNext(): Boolean = next() != ""
        override fun next(): String = ""
    }

    inner class Inner : Iterator<String> {
        override fun hasNext(): Boolean = next() != ""
        override fun next(): String = ""
    }
}

class Outer2 {
    /** A doc comment. */
    private companion object : Iterator<String> {
        override fun hasNext(): Boolean = next() != ""
        override fun next(): String = ""
    }
}

class Outer3 {
    companion object Named : Iterator<String> {
        override fun hasNext(): Boolean = next() != ""
        override fun next(): String = ""
    }
}

fun literal(): Any {
    val a = object : Iterator<String> {
        override fun hasNext(): Boolean = next() != ""
        override fun next(): String = ""
    }
    val b = object : Iterator<String> {
        override fun hasNext(): Boolean = false
        override fun next(): String = throw NoSuchElementException()
    }
    class Local : Iterator<String> {
        override fun hasNext(): Boolean = next() != ""
        override fun next(): String = ""
    }
    return listOf(a, b, Local())
}

fun Iterator<String>.hasNext(): Boolean = next() != ""

enum class Iterator(val n: Int) {
    WithArguments(1) {
        override fun hasNext(): Boolean = next() != ""
        override fun next(): String = ""
    },
    WithEmptyArguments() {
        override fun hasNext(): Boolean = next() != ""
        override fun next(): String = ""
    },
    Fine(2) {
        override fun hasNext(): Boolean = false
        override fun next(): String = throw NoSuchElementException()
    };

    abstract fun hasNext(): Boolean
    abstract fun next(): String
}

enum class NotNamedIterator(val n: Int) {
    A(1) {
        override fun hasNext(): Boolean = next() != ""
        override fun next(): String = ""
    };

    abstract fun hasNext(): Boolean
    abstract fun next(): String
}

enum class EnumImplementing : kotlin.collections.Iterator<String> {
    A {
        override fun hasNext(): Boolean = next() != ""
        override fun next(): String = ""
    },
    B;

    override fun hasNext(): Boolean = next() != ""
    override fun next(): String = ""
}

class NullableSuper : Iterator<String>? {
    fun hasNext(): Boolean = next() != ""
    fun next(): String = ""
}

class FunctionSuper : () -> Iterator<String> {
    override fun invoke(): Iterator<String> = TODO()
    fun hasNext(): Boolean = next() != ""
    fun next(): String = ""
}

class AnnotatedSuper : @Suppress("x") Iterator<String> {
    override fun hasNext(): Boolean = next() != ""
    override fun next(): String = ""
}
