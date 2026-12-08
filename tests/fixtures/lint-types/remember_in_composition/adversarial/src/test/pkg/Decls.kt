package test.pkg

import androidx.compose.runtime.annotation.RememberInComposition
import androidx.compose.ui.focus.FocusRequester

typealias FR = FocusRequester
typealias RIC = RememberInComposition

class Gen<T> @RememberInComposition constructor(val t: T)

@RIC
fun viaAlias(): Int = 1

@RememberInComposition
fun over(x: Any): Int = 1
fun over(x: String): Int = 2

@RememberInComposition
fun num(x: Int): Int = 1
fun num(x: Long): Int = 2

class Member {
    fun f(): Int = 1
}

@RememberInComposition
fun Member.f(): Int = 2

@RememberInComposition
fun make(): Int = 1

interface A {
    @RememberInComposition
    fun f(): Int
    @RememberInComposition
    fun g(x: Int): Int
}

abstract class B : A

class C : B() {
    override fun f(): Int = 1
    override fun g(x: Int): Int = 1
    fun g(s: String): Int = 2
}

interface G<T> {
    @RememberInComposition
    fun build(t: T): Int
}

class S : G<String> {
    override fun build(t: String): Int = 1
}

interface P {
    @get:RememberInComposition
    val v: Int
}

abstract class M : P {
    abstract override val v: Int
}

class N : M() {
    override val v: Int get() = 2
}

class K(override val v: Int) : P

class Q : P {
    override val v = 3
}

open class Counter {
    @get:RememberInComposition
    open val count: Int = 0
    val plain: Int = 0
}

class SubCounter : Counter() {
    override val count: Int = 1
}

class Annotated {
    val count: Int
        @RIC get() = 1
}

@get:RememberInComposition
val topProp: Int get() = 1

class Token

class Overloaded @RememberInComposition constructor(x: Int) {
    constructor(s: String) : this(s.length)
}

object Singleton {
    @RememberInComposition
    operator fun invoke(): Int = 1
}

@RememberInComposition
fun <T : Any> T?.nullableExt(): Int = 1

inline fun Cross(crossinline block: () -> Unit) { block() }
inline fun NoInl(noinline block: () -> Unit) { block() }
inline fun Inl(block: () -> Unit) { block() }
