package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.snapshots.StateFactoryMarker

open class StateFromAnotherFile : State<Int> {
    override val value = 0
}

class Factories {
    @StateFactoryMarker
    fun make(): State<Int> = mutableStateOf(0)

    companion object {
        @StateFactoryMarker
        fun create(): State<Int> = mutableStateOf(0)
    }
}

@StateFactoryMarker
fun <T> T.toState(): State<T> = mutableStateOf(this)

class Delegating(s: MutableState<Int>) : MutableState<Int> by s

@Composable
fun More2(f: Factories, m: MutableState<Int>) {
    val a = f.make()
    val b = Factories.create()
    val c = 1.toState()
    val d = Delegating(m)
    val e = f?.make()
    val g = object : State<Int> by m {}
    val h = Factories::create
    val i = with(f) { make() }
    val j = arrayOf(mutableStateOf(1))
    val k = (mutableStateOf(2))
    val l = mutableStateOf(3)!!
}
