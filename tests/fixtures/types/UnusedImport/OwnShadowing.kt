package own.shadowing

import own.decl.Generic
import own.decl.named
import own.decl.refd
import own.decl.shadowed
import own.decl.shadowedVal
import own.decl.templ
import own.decl.topVal

class Shadow(val topVal: Int) {
    fun f(shadowedVal: Int): Int {
        val shadowed = 1
        val templ = "x"
        return shadowed + shadowedVal + g(named = 1) + "$templ".length + ::refd.name.length + topVal + this.topVal
    }

    fun g(named: Int) = named

    fun <Generic> h(x: Generic) = x
}
