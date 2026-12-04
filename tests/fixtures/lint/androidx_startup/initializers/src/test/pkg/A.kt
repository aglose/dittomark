package test.pkg

import android.content.Context
import androidx.startup.Initializer

class InManifest : Initializer<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Initializer<*>>> = listOf(Dep::class.java, Outer.NestedDep::class.java)
}

class ViaString : Initializer<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Initializer<*>>> = emptyList()
}

class WrongValue : Initializer<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Initializer<*>>> = emptyList()
}

class Relative : Initializer<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Initializer<*>>> = emptyList()
}

/** Doc. */
@Suppress("Unused")
class Dep(x: Int) : Initializer<Unit> {
    constructor() : this(1)
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Initializer<*>>> = emptyList()
}

class Outer {
    internal class NestedDep private constructor() : Initializer<Unit> {
        override fun create(context: Context) {}
        override fun dependencies(): List<Class<out Initializer<*>>> = emptyList()
    }
    class NestedUnreached(val a: Int, val b: String = "") : Initializer<Unit> {
        override fun create(context: Context) {}
        override fun dependencies(): List<Class<out Initializer<*>>> = emptyList()
    }
}

object ObjInit : Initializer<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Initializer<*>>> = emptyList()
}

abstract class AbstractInit : Initializer<Unit> {
    override fun dependencies(): List<Class<out Initializer<*>>> = emptyList()
}

class SecondaryOnly : Initializer<Unit> {
    constructor(a: Int)
    constructor(a: Int = 1, b: Int = 2)
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Initializer<*>>> = emptyList()
}

class JvmOver @JvmOverloads constructor(a: Int = 1) : Initializer<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Initializer<*>>> = emptyList()
}

