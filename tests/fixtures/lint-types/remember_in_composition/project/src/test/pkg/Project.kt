package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.annotation.RememberInComposition
import androidx.compose.runtime.annotation.RememberInComposition as RIC

class Thing @RememberInComposition constructor() {
    @RememberInComposition
    constructor(x: Int) : this()
}

class Plain(val x: Int)

@RememberInComposition
fun makeThing(): Thing = Thing()

@RIC
fun aliased(): Thing = Thing()

@androidx.compose.runtime.annotation.RememberInComposition
fun qualified(): Thing = Thing()

fun notAnnotated(): Thing = Thing()

open class Base {
    @RememberInComposition
    open fun make(): Thing = Thing()

    open fun other(): Thing = Thing()

    @get:RememberInComposition
    open val prop: Thing get() = Thing()

    open val prop2: Thing
        @RememberInComposition get() = Thing()

    val plainProp: Int = 1
}

open class Mid : Base() {
    override fun make(): Thing = Thing()

    override val prop: Thing get() = Thing()
}

class Leaf : Mid() {
    override fun make(): Thing = Thing()

    override val prop: Thing get() = Thing()
}

class Leaf2 : Base() {
    override fun make(): Thing = Thing()
    override val prop2: Thing get() = Thing()
}

@get:RememberInComposition
val topProp: Thing get() = Thing()

var topVar: Thing
    @RememberInComposition get() = Thing()
    set(value) {}

@Composable
fun Calls(base: Base, mid: Mid, leaf: Leaf, leaf2: Leaf2) {
    Thing()
    Thing(1)
    Plain(1)
    makeThing()
    aliased()
    qualified()
    notAnnotated()
    base.make()
    base.other()
    mid.make()
    leaf.make()
    leaf2.make()
    base.prop
    base.prop2
    mid.prop
    leaf.prop
    leaf2.prop2
    base.plainProp
    topProp
    topVar
    topVar = Thing()
    val r = ::makeThing
    with(base) {
        prop
        make()
    }
}

class Inside : Base() {
    @Composable
    fun Content() {
        prop
        this.prop
        make()
        super.make()
    }
}

fun outside(base: Base) {
    makeThing()
    base.prop
}
