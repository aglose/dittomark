package test.pkg

import androidx.compose.runtime.annotation.FrequentlyChangingValue

@get:FrequentlyChangingValue val top: Int get() = 1

@FrequentlyChangingValue fun topFun(): Int = 1

@get:FrequentlyChangingValue val top2: Int get() = 1

@FrequentlyChangingValue fun topFun2(): Int = 1

class St {
    @get:FrequentlyChangingValue val a: Int get() = 1
    @get:FrequentlyChangingValue val n: Int? get() = null
    @get:FrequentlyChangingValue val pair: Pair<Int, Int> get() = 1 to 2
    @get:FrequentlyChangingValue val lam: () -> Int get() = { 1 }
    @get:FrequentlyChangingValue val arr: IntArray get() = IntArray(1)
    @get:FrequentlyChangingValue var v: Int = 0
    @FrequentlyChangingValue fun c(): Int = 3
    @FrequentlyChangingValue fun ov(x: Int): Int = x
    fun ov(x: String): Int = 0
    @FrequentlyChangingValue operator fun component1(): Int = 1
    operator fun component2(): Int = 2
    @FrequentlyChangingValue operator fun iterator(): Iterator<Int> = emptyList<Int>().iterator()
    @FrequentlyChangingValue operator fun getValue(t: Any?, p: kotlin.reflect.KProperty<*>): Int = 1
    @FrequentlyChangingValue operator fun contains(x: Int): Boolean = true
    @FrequentlyChangingValue operator fun unaryMinus(): St = this
    @FrequentlyChangingValue operator fun compareTo(o: St): Int = 0
    @FrequentlyChangingValue infix fun inf(o: St): Int = 0
}

class Box<T>(t: T) {
    @get:FrequentlyChangingValue val value: T = t
    @FrequentlyChangingValue fun get(): T = value
}

typealias Alias = St

class Ctor(@get:FrequentlyChangingValue val cp: Int, @FrequentlyChangingValue val untargeted: Int)

open class Base {
    @get:FrequentlyChangingValue open val g: Int = 1
    @FrequentlyChangingValue open fun f(): Int = 1
}

class ByCtor(override val g: Int) : Base()

class NoOverride : Base()

interface Iface {
    @FrequentlyChangingValue fun i(): Int
    @get:FrequentlyChangingValue val j: Int
}

class Delegating(d: Iface) : Iface by d

open class Gen<T> {
    @FrequentlyChangingValue open fun gen(t: T): Int = 1
}

class GenImpl : Gen<String>() {
    override fun gen(t: String): Int = 2
}

class Sub : Base() {
    override val g: Int get() = 2
    @androidx.compose.runtime.Composable
    fun Content() {
        super.g
        super.f()
        g
        f()
    }
}
