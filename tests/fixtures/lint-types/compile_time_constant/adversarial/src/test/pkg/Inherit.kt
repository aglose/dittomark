package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant

open class Base {
    open fun log(@CompileTimeConstant msg: String) {}
    open fun plain(msg: String) {}
}

class Derived : Base() {
    override fun log(msg: String) {}
    override fun plain(@CompileTimeConstant msg: String) {}
}

interface Api {
    fun send(@CompileTimeConstant msg: String)
}

class Impl : Api {
    override fun send(msg: String) {}
}

fun inheritance(p: String, b: Base, d: Derived, a: Api, i: Impl) {
    b.log(p)
    d.log(p)
    b.plain(p)
    d.plain(p)
    a.send(p)
    i.send(p)
    (d as Base).log(p)
}

class Generic<T> {
    fun <R> tag(@CompileTimeConstant name: String, value: R): R = value
    fun take(@CompileTimeConstant t: T) {}
}

fun generics(p: String, g: Generic<String>, n: String?) {
    g.tag(p, 1)
    g.tag("x", p)
    g.take(p)
    g.take("k")
    g.tag(n!!, 2)
    g.tag(n ?: "d", 3)
    g.tag(name = p, value = 4)
}

fun String.ext(@CompileTimeConstant suffix: String): String = this + suffix

fun extensions(p: String) {
    "a".ext(p)
    p.ext("b")
    p.ext(p.ext("c"))
    with(p) { ext(this) }
}
