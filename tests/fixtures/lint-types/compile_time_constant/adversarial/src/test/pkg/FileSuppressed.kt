@file:Suppress("CompileTimeConstant")

package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant

class FileSuppressed(@CompileTimeConstant var fs: String) {
    @CompileTimeConstant var x = "x"
    fun f(q: String) = lg(q)
}
