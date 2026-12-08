package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant
import kotlin.jvm.JvmField as JF

class Docs(
    /** doc */
    @CompileTimeConstant val documented: String,
    @param:CompileTimeConstant val paramTarget: String,
    @get:CompileTimeConstant val getTarget: String,
) {
    /**
     * KDoc before.
     */
    @CompileTimeConstant val withDoc = "d"

    // line comment
    @CompileTimeConstant val withComment = "c"

    @CompileTimeConstant lateinit var late: String

    @CompileTimeConstant val withGetter = "g"
        get() = field + "x"

    @get:CompileTimeConstant val getterTargeted = "t"

    @CompileTimeConstant @JF val aliased = "a"

    @com.google.errorprone.annotations.CompileTimeConstant val qualified = "q"
}

private class PrivateClass {
    @CompileTimeConstant val inPrivate = "p"
}

enum class E(@CompileTimeConstant val label: String) { A("a") }

data class D(@CompileTimeConstant val x: String)

interface I {
    val y: String
}

class Impl(@CompileTimeConstant override val y: String) : I
