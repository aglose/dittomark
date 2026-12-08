package test.pkg

import androidx.compose.runtime.annotation.FrequentlyChangingValue

class MyState {
    @get:FrequentlyChangingValue val a: Int get() = 1
    val b: Int @FrequentlyChangingValue get() = 2
    @FrequentlyChangingValue fun c(): Int = 3
    var d: Int = 0
        @FrequentlyChangingValue get
    @get:FrequentlyChangingValue var e = 0
    @set:FrequentlyChangingValue var s = 0
        set(v) { field = v }
    val plain = 0
    fun plainFun() = 0
    @FrequentlyChangingValue fun withArgs(x: Int, y: String = ""): Int = x
    @FrequentlyChangingValue operator fun get(i: Int): Int = i
    @FrequentlyChangingValue operator fun invoke(): Int = 0
    @FrequentlyChangingValue operator fun plus(o: MyState): MyState = this
}

open class Base {
    @FrequentlyChangingValue open fun f(): Int = 1
    @get:FrequentlyChangingValue open val g: Int = 1
    open fun h(): Int = 1
}

open class Mid : Base() {
    override fun f(): Int = 2
    override val g: Int = 2
}

class Leaf : Mid() {
    override fun f(): Int = 3
    override val g: Int = 3
}

interface Iface {
    @FrequentlyChangingValue fun i(): Int
    @get:FrequentlyChangingValue val j: Int
}

class Impl : Iface {
    override fun i(): Int = 0
    override val j: Int = 0
}

@get:FrequentlyChangingValue val top: Int get() = 1

@FrequentlyChangingValue fun topFun(): Int = 1

@FrequentlyChangingValue fun MyState.extFun(): Int = 1

val MyState.extProp: Int @FrequentlyChangingValue get() = 1

object Obj {
    @get:FrequentlyChangingValue val o: Int get() = 1
    @FrequentlyChangingValue fun of(): Int = 1
}

class WithCompanion {
    companion object {
        @get:FrequentlyChangingValue val co: Int get() = 1
    }
}
