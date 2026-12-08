package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable

class Lz {
    val a: MutableState<List<Int>> by lazy { mutableStateOf(mutableListOf(1)) }
    val b by lazy { mutableStateOf(mutableListOf(1)) }
}

@Composable
fun R1(k: Int) {
    val a: State<List<Int>> = remember(k) { remember { mutableStateOf(mutableListOf(1)) } }
    val b: MutableState<List<Int>> = rememberSaveable { mutableStateOf(arrayListOf(1)) }
    val c: Any = rememberSaveable { mutableStateOf(arrayListOf(1)) }
    val d: MutableState<List<Int>> = remember { mutableStateOf(mutableListOf(1))!! }
    val e: Any = remember { l@{ mutableStateOf(mutableListOf(1)) }() }
    val g: MutableState<List<Int>> = (remember { mutableStateOf(mutableListOf(1)) })
    val h: Any = remember { return@remember mutableStateOf(mutableListOf(1)) }
    println(a to b to c to d to e to g to h)
}

fun mutableStateOf(value: Int) = value
val ov1 = mutableStateOf(1)
val ov2 = mutableStateOf(mutableListOf(1))
