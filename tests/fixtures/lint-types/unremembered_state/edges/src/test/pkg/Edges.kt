package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.snapshots.StateFactoryMarker

@StateFactoryMarker
fun myFactory(): MutableState<Int> = mutableStateOf(0)

fun notMarked(): MutableState<Int> = mutableStateOf(0)

interface Factory {
    @StateFactoryMarker
    fun make(): MutableState<Int>
}

class FactoryImpl : Factory {
    override fun make(): MutableState<Int> = mutableStateOf(0)
}

object Obj {
    @StateFactoryMarker
    fun make(): State<Int> = mutableStateOf(0)
}

@Composable
fun Edges(factory: Factory, impl: FactoryImpl) {
    val a = myFactory()
    val b = notMarked()
    val c = factory.make()
    val d = impl.make()
    val e = Obj.make()
    val f = object {
        val inner = mutableStateOf(1)
        fun method() {
            mutableStateOf(2)
        }
    }
    val g = run {
        val local = mutableStateOf(3)
        local
    }
    val h: Int by mutableStateOf(4)
    val i = listOf(mutableStateOf(5))
}

class WithDefault(val s: State<Int> = mutableStateOf(0))

@Composable
fun DefaultParam(s: State<Int> = mutableStateOf(0)) {}

object Local {
    fun mutableStateOf(x: Int) = x
    @Composable
    fun Shadow() {
        val a = mutableStateOf(1)
    }
}
