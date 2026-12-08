package test.pkg

import androidx.compose.runtime.*
import androidx.compose.runtime.snapshots.SnapshotStateList
import androidx.compose.runtime.snapshots.SnapshotStateMap

class Outer {
    class Nested : State<Int> {
        override val value = 0
    }
    inner class Inner : State<Int> {
        override val value = 0
    }
}

interface Invokable : State<Int> {
    companion object {
        operator fun invoke(): Invokable = object : Invokable {
            override val value = 0
        }
    }
}

class lowercase : State<Int> {
    override val value = 0
}

fun MyFactoryFun(): State<Int> = mutableStateOf(0)

class Overloaded : State<Int> {
    constructor()
    constructor(s: String)
    override val value = 0
}

fun Overloaded(i: Int): State<Int> = Overloaded()

abstract class AbstractState : State<Int>

@androidx.compose.runtime.Composable
fun More(outer: Outer, cond: Boolean, x: Any?) {
    val a = Outer.Nested()
    val b = outer.Inner()
    val c = Invokable()
    val d = lowercase()
    val e = MyFactoryFun()
    val f = Overloaded()
    val g = Overloaded("")
    val h = Overloaded(1)
    val i = when {
        cond -> mutableStateOf(1)
        else -> null
    }
    val j = x as? State<Int> ?: mutableStateOf(2)
    val k = "${mutableStateOf(3)}"
    val l = mutableStateOf(4).also { }
    val m = with(outer) { mutableStateOf(5) }
    class LocalClass {
        val s = mutableStateOf(6)
        fun method() = mutableStateOf(7)
    }
    val n = object : AbstractState() {
        override val value = 1
        val inner = object : State<Int> {
            override val value = 2
        }
    }
    val o = mutableStateOf(8)?.value
    val p = ::mutableStateOf
    val q = p(9, structuralEqualityPolicy())
    val r = SnapshotStateList<Int>()
    val s = derivedStateOf { mutableStateOf(10) }
    val t = Outer().let { mutableStateOf(11) }
    val u = remember(a) { mutableStateOf(12) }
    val v = remember { { mutableStateOf(13) } }
    val w = mutableStateOf(mutableStateOf(14))
}

@Composable
fun Int.Ext() {
    mutableStateOf(this)
}

interface WithDefault {
    @Composable
    fun Default() {
        mutableStateOf(1)
    }
}

class Prop {
    val composableProp: State<Int>
        @Composable get() {
            return mutableStateOf(1)
        }
    val composableLambdaProp: @Composable () -> State<Int> = { mutableStateOf(2) }
}

@Composable
fun ProduceAndSideEffects() {
    SideEffect { mutableStateOf(1) }
    DisposableEffect(Unit) {
        mutableStateOf(2)
        onDispose { mutableStateOf(3) }
    }
    val s = produceState(0) { mutableStateOf(4) }
    CompositionLocalProvider { mutableStateOf(5) }
    key(1) { mutableStateOf(6) }
}
