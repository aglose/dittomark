package cases

import kotlin.collections.Iterator as Iter
import java.util.NoSuchElementException as NSEE
import kotlin.collections.Iterator as `Iter2`

annotation class Ann

/** Doc on the class. */
class B1 : Iterator<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int = 1
}

@Ann
class B2 : Iter<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int = throw NSEE()
}

class B3 : Iterator<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int = throw `NoSuchElementException`()
}

class B4 : Iterator<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int = throw NoSuchElementException("x")
}

class B5 : Iterator<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int {
        val f = { throw NoSuchElementException() }
        return f()
    }
}

class B6 : Iterator<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int = throw NoSuchElementException<Int>()
}

class B7 : Iterator<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int = throw @Ann NoSuchElementException()
}

class B8 : Iterator<Int> {
    override fun hasNext(): Boolean = true
    /** doc */
    override fun next(): Int = TODO() // throw NoSuchElementException()
}

class B9 : Iterator<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int = throw java.util.NoSuchElementException()
}

class Outer {
    /** Doc */
    companion object : Iterator<Int> {
        override fun hasNext(): Boolean = true
        override fun next(): Int = 0
    }

    fun local() {
        val o = object : Iterator<Int> {
            override fun hasNext(): Boolean = true
            override fun next(): Int = 0
        }
    }
}

enum class En : Iterator<Int> {
    /** doc */
    X {
        override fun next(): Int = 0
    },
    Y;

    override fun hasNext(): Boolean = true
    override fun next(): Int = throw NoSuchElementException()
}

enum class Iterator(val v: Int) {
    P(1) {
        fun next(): Int = 0
    },
    Q(2),
    R {
        fun next(): Int = 0
    };
}

object O : Iterator<Int> { override fun hasNext() = true; override fun next() = 0 }

@Suppress("IteratorNotThrowingNoSuchElementException")
class Sup1 : Iterator<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int = 0
}

class Sup2 : Iterator<Int> {
    override fun hasNext(): Boolean = true
    @Suppress("IteratorNotThrowingNoSuchElementException")
    override fun next(): Int = 0
}

class B10 : Iter2<Int> {
    override fun hasNext(): Boolean = true
    override fun next(): Int = 0
}

val é = "😀"; class Uni : Iterator<Int> { override fun hasNext() = true; override fun next(): Int = 0 }

enum class Foo(val v: Int) {
    Iterator(1) {
        fun next(): Int = 0
    },
}

class Paren : (Iterator<Int>) {
    override fun hasNext(): Boolean = true
    override fun next(): Int = 0
}
