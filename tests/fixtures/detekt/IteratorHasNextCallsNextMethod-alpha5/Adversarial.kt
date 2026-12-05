package cases

import kotlin.collections.Iterator as `Iter`
import kotlin.collections.`Iterator` as It2

annotation class Ann

/** Doc on the class. */
class A1 : Iterator<Int> {
    override fun hasNext(): Boolean = next() > 0
    override fun next(): Int = 1
}

@Ann
class A2 : @Ann Iterator<Int> {
    override fun hasNext() = this.next() > 0
    override fun next(): Int = throw NoSuchElementException()
}

class A3 : `Iterator`<Int> {
    override fun hasNext(): Boolean { return `next`() > 0 }
    override fun next(): Int = throw NoSuchElementException()
}

class A4 : Iter<Int> {
    override fun hasNext(): Boolean = run { next() > 0 }
    override fun next(): Int = throw NoSuchElementException()
}

class A5 : It2<Int> {
    override fun hasNext(): Boolean = next<Int>() > 0
    override fun next(): Int = throw NoSuchElementException()
    fun <T> next(): T = TODO()
}

class A6(private val d: Iterator<Int>) : Iterator<Int> by d {
    override fun hasNext(): Boolean = d.next() > 0
}

class A7 : Iterator<Int>? {
    override fun hasNext(): Boolean = next() > 0
    override fun next(): Int = throw NoSuchElementException()
}

class A8 : java.util.Iterator<Int> {
    override fun hasNext(): Boolean {
        val f = fun() = next()
        return f() > 0
    }
    override fun next(): Int = throw NoSuchElementException()
}

class Outer {
    /**
     * Doc.
     */
    @Ann
    companion object : Iterator<Int> {
        override fun hasNext(): Boolean = next() > 0
        override fun next(): Int = throw NoSuchElementException()
    }

    inner class In : Iterator<Int> {
        override fun hasNext(): Boolean = next() > 0
        override fun next(): Int = throw NoSuchElementException()
    }

    fun local() {
        // plain comment
        class Local : Iterator<Int> {
            override fun hasNext(): Boolean = next() > 0
            override fun next(): Int = throw NoSuchElementException()
        }
        val o = @Ann object : Iterator<Int> {
            override fun hasNext(): Boolean = next() > 0
            override fun next(): Int = throw NoSuchElementException()
        }
        val o2 = /* c */ object : Iterator<Int> {
            override fun hasNext(): Boolean = next() > 0
            override fun next(): Int = throw NoSuchElementException()
        }
    }
}

enum class En : Iterator<Int> {
    /** doc */
    X {
        override fun hasNext(): Boolean = next() > 0
    },
    Y;

    override fun hasNext(): Boolean = next() > 0
    override fun next(): Int = throw NoSuchElementException()
}

enum class Iterator2(val v: Int) : Iterator<Int> {
    Q(1) {
        override fun hasNext(): Boolean = next() > 0
    };
    override fun next(): Int = throw NoSuchElementException()
}

interface I : Iterator<Int> {
    override fun hasNext(): Boolean = next() > 0
}

object O : Iterator<Int> {
    override fun hasNext(): Boolean = next(); override fun next(): Int = throw NoSuchElementException()
}

@Suppress("IteratorHasNextCallsNextMethod")
class Sup1 : Iterator<Int> {
    override fun hasNext(): Boolean = next() > 0
    override fun next(): Int = throw NoSuchElementException()
}

class Sup2 : Iterator<Int> {
    @Suppress("IteratorHasNextCallsNextMethod")
    override fun hasNext(): Boolean = next() > 0
    override fun next(): Int = throw NoSuchElementException()
}

val é = "😀"; class Uni : Iterator<Int> { override fun hasNext() = next() > 0; override fun next(): Int = throw NoSuchElementException() }
