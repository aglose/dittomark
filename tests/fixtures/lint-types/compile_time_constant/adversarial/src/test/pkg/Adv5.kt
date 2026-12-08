package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant

fun noinspection(q: String) {
    //noinspection CompileTimeConstant
    lg(q)
    @Suppress("all")
    lg(q)
    @Suppress("AndroidLintCompileTimeConstant")
    lg(q)
    lg("a" + "b" + "c" + "d" + "e" + "f" + "g" + "h" + "i" + "j" + "k" + "l" + "m" + "n" + "o" + q)
}

class NoInspection {
    //noinspection CompileTimeConstant
    @CompileTimeConstant var x = "x"

    @Suppress("all")
    @CompileTimeConstant var y = "y"
}

@Suppress("AndroidLintCompileTimeConstant")
class SuppressedPrefixed(@CompileTimeConstant var sp: String)
