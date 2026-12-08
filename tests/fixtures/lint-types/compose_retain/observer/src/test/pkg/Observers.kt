package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.RememberObserver
import androidx.compose.runtime.retain.RetainObserver
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.retain.retain as keep

class Remembers : RememberObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

class Both : RememberObserver, RetainObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
    override fun onRetained() {}
    override fun onEnteredComposition() {}
    override fun onExitedComposition() {}
    override fun onRetired() {}
    override fun onUnused() {}
}

open class Base : RememberObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

class Derived : Base()

interface MyObserver : RememberObserver

class Impl : MyObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

class Generic<T> : RememberObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

class Plain

object Singleton : RememberObserver {
    override fun onRemembered() {}
    override fun onForgotten() {}
    override fun onAbandoned() {}
}

class Outer {
    class Nested : RememberObserver {
        override fun onRemembered() {}
        override fun onForgotten() {}
        override fun onAbandoned() {}
    }
}

fun makeRemembers(): Remembers = Remembers()
fun makeAny(): Any = Remembers()
fun <T> id(t: T): T = t

@Composable
fun Use(flag: Boolean, b: Base) {
    retain { Remembers() }
    retain { Both() }
    retain { Base() }
    retain { Derived() }
    retain { Impl() }
    retain<MyObserver> { Impl() }
    retain { Generic<String>() }
    retain { Generic<Int>() }
    retain { Plain() }
    retain { Singleton }
    retain { Outer.Nested() }
    retain { makeRemembers() }
    retain { makeAny() }
    retain { id(Remembers()) }
    retain<Any> { Remembers() }
    retain<RememberObserver> { Remembers() }
    keep { Remembers() }
    androidx.compose.runtime.retain.retain { Remembers() }
    retain(1, "a") { Remembers() }
    retain(calculation = { Remembers() })
    retain { if (flag) Remembers() else null }
    retain { if (flag) Remembers() else Derived() }
    retain { b }
    val x: Base = retain { Derived() }
    val y: RememberObserver = retain { Remembers() }
    retain { listOf(Remembers()) }
    retain { arrayOf(Remembers()) }
    retain { object : RememberObserver {
        override fun onRemembered() {}
        override fun onForgotten() {}
        override fun onAbandoned() {}
    } }
    retain { val r = Remembers(); r }
    retain { run { Remembers() } }
    retain(Remembers()) { 1 }
}

@Composable
fun Local() {
    class LocalObs : RememberObserver {
        override fun onRemembered() {}
        override fun onForgotten() {}
        override fun onAbandoned() {}
    }
    retain { LocalObs() }
}

@Composable
fun <T : RememberObserver> Typed(make: () -> T) {
    retain { make() }
}

@Suppress("RetainRememberObserver")
@Composable
fun Suppressed() {
    retain { Remembers() }
}
