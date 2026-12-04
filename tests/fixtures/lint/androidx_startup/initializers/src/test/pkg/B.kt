package test.pkg

import android.content.Context
import androidx.startup.Initializer as Init

/** Doc. */
@Suppress("Unused")
class Dep2(x: Int) : Init<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Init<*>>> = emptyList()
}

// comment
private class P2(x: Int) : androidx.startup.Initializer<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Init<*>>> = listOf(Dep2::class.java, test.pkg.Q2::class.java, Q2::class)
}

class Q2 : Init<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Init<*>>> {
        val l = mutableListOf<Class<out Init<*>>>()
        run { l.add(R2::class.java) }
        return l
    }
}

class R2 : Init<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Init<*>>> = emptyList()
    fun other() = Q2::class.java
}

class S2 : Init<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Init<*>>> = emptyList()
    fun dependencies(x: Int) = listOf(Unreached2::class.java)
}

class Unreached2 : Init<Unit> {
    override fun create(context: Context) {}
    override fun dependencies(): List<Class<out Init<*>>> = emptyList()
}
