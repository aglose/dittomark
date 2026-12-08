package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.annotation.RememberInComposition
import kotlin.reflect.KProperty

class Box {
    @get:RememberInComposition
    val value: Int get() = 1

    @get:RememberInComposition
    val action: () -> Unit get() = {}

    @RememberInComposition
    operator fun invoke(): Int = 1

    @RememberInComposition
    operator fun plus(other: Box): Box = this

    @RememberInComposition
    operator fun get(i: Int): Int = i

    @RememberInComposition
    infix fun with(other: Box): Box = this

    @RememberInComposition
    operator fun getValue(thisRef: Any?, property: KProperty<*>): Int = 1
}

class Shadow {
    val value: Int = 2
}

@RememberInComposition
fun Box.extension(): Int = 1

@Composable
fun Shapes(box: Box, other: Box?, shadow: Shadow) {
    "${box.value}"
    "$box"
    box.value.toString()
    other?.value ?: 0
    box.action()
    box()
    box + box
    box[1]
    box with box
    box.extension()
    val d by box
    val ref = box::value
    val ref2 = Box::value
    shadow.value
    val value = 3
    value
    run { box.value }
    if (box.value > 0) Unit
    box.apply { value }
    box.also { it.value }
}

open class Parent {
    @RememberInComposition
    open fun build(): Int = 1
}

class Child : Parent() {
    override fun build(): Int = super.build()

    @Composable
    fun Content() {
        build()
        this.build()
        super.build()
    }
}

class Nested {
    inner class Inner {
        @Composable
        fun Content(box: Box) {
            box.value
            this@Nested.hashCode()
        }
    }
}

data class Pair2(val a: Int, val b: Int)

@RememberInComposition
fun makePair(): Pair2 = Pair2(1, 2)

@Composable
fun Synthetic(box: Box, other: Box?) {
    val x = other?.value ?: box.value
    val y = makePair().a ?: 0
    val (a, b) = makePair()
    when (val v = makePair()) {
        else -> {}
    }
    when (makePair()) {
        else -> {}
    }
    for (i in 0..box.value) {}
    val z = (other ?: box).value
    val w = other?.let { it.value } ?: 0
    val q = null ?: makePair()
    makePair() to makePair()
}
