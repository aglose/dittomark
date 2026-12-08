package test.pkg

import androidx.compose.runtime.*
import other.mutableStateOf
import other.OtherState
import other.AliasOfState
import androidx.compose.runtime.derivedStateOf as dso
import androidx.compose.runtime.mutableIntStateOf as mutableStateOf2

@Composable
fun ExplicitImportWins() {
    val a = mutableStateOf(1)
    val b = derivedStateOf { 1 }
    val c = androidx.compose.runtime.mutableStateOf(2)
    val d = dso { 3 }
    val e = mutableStateOf2(4)
    val f = OtherState()
    val g = other.OtherState()
}

@Composable
fun LocalShadow() {
    fun mutableStateListOf(): Int = 1
    val a = mutableStateListOf()
    class MyLocalState : State<Int> {
        override val value = 0
    }
    val b = MyLocalState()
    val c = mutableStateMapOf<Int, Int>()
}

@Composable
fun TypealiasObject() {
    val a = object : AliasOfState<Int> {
        override val value = 0
    }
    val b = object : OtherState(), Runnable {
        override fun run() {}
    }
}

@Composable
fun Erroneous() {
    val a = mutableStateOf()
    val b = mutableStateListOf<Int>(1, "x")
    val c = unknownFactory()
    val d = UnknownClass()
}

@Composable
fun Generics() {
    val a = androidx.compose.runtime.mutableStateOf<String?>(null)
    val b = androidx.compose.runtime.mutableStateOf<List<Int>>(emptyList())
    val c: State<Int>? = mutableStateSetOf<Int>().let { null }
}
