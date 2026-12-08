package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.remember

class MyState : State<Int> {
    override val value: Int = 0
}

class MyMutable(override var value: Int) : MutableState<Int> {
    override fun component1() = value
    override fun component2(): (Int) -> Unit = { value = it }
}

interface MyStateIface : State<String>

class Deep : MyStateIface {
    constructor() {}
    constructor(x: Int) {}
    override val value: String = ""
}

class Gen<T>(override val value: T) : State<T>

open class Base : State<Int> {
    override val value: Int = 1
}

class Derived : Base()

class NotState

typealias MS = MyState

@Composable
fun Ctors() {
    val a = MyState()
    val b = MyMutable(1)
    val c = Deep()
    val d = Deep(1)
    val e = Gen(1)
    val f = Gen<String>("")
    val g = Derived()
    val h = NotState()
    val i = remember { MyState() }
    val j = test.pkg.MyState()
    val k = MS()
    val l = object : State<Int> {
        override val value: Int = 2
    }
    val m = object : Base() {}
    val n = object {}
    val o = remember {
        object : State<Int> {
            override val value: Int = 3
        }
    }
    val p = object : Runnable {
        override fun run() {}
    }
}

fun notComposable() {
    val a = MyState()
    val l = object : State<Int> {
        override val value: Int = 2
    }
}
