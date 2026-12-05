package own.names.foo

import kotlin.math.max

class Names {
    private fun foo() = 1
    private fun max() = 2
    private fun String() = 3
    private fun named() = 4
    private fun label() = 5
    private fun template() = 6
    private fun prop() = 7
    private fun member() = 8
    private fun callable() = 9

    fun a(x: Any) = x is String
    fun b() = call(named = 1)
    fun c() = run label@{ return@label 1 }
    fun d(template: Int) = "$template"
    fun e(s: Other) = s.prop
    fun f(s: Other) = s.member()
    fun g() = Other::callable
    fun h() = max(1, 2)
    fun call(named: Int) = named
}

class Other {
    val prop = 1
    fun member() = 1
    fun callable() = 1
}
