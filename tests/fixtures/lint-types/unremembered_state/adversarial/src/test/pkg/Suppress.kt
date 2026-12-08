package test.pkg

import android.annotation.SuppressLint
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf

class StateInOtherFile(override val value: Int) : State<Int>

@Composable
fun Suppressions() {
    @Suppress("UnrememberedMutableState")
    val a = mutableStateOf(1)
    @SuppressLint("UnrememberedMutableState")
    val b = mutableStateOf(2)
    @Suppress("UnrememberedState")
    val c = mutableStateOf(3)
    @Suppress("all")
    val d = mutableStateOf(4)
    //noinspection UnrememberedMutableState
    val e = mutableStateOf(5)
    val f = StateInOtherFile(6)
    val g = UsesLater()
}

@Suppress("UnrememberedMutableState")
@Composable
fun SuppressedFun() {
    mutableStateOf(1)
}

class UsesLater : StateFromAnotherFile()
