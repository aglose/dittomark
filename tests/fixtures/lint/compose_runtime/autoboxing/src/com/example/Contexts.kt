package com.example

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

class Holder {
    var count by mutableStateOf(0)
    private val member = mutableStateOf(1L)
    val nullable: MutableState<Int?> = mutableStateOf(0)
    var typedNullable: Int? by mutableStateOf(0)
    var flag by mutableStateOf(true)

    fun make() = mutableStateOf(1)
    fun typed(): MutableState<Long> = mutableStateOf<Long>(1)
}

@Composable
fun Screen(onState: (MutableState<Int>) -> Unit) {
    var a by remember { mutableStateOf(-1) }
    val b = remember { mutableStateOf(2.0) }
    var c by remember(1) { mutableStateOf(0f) }
    val d = remember {
        val unused = 1
        mutableStateOf(3)
    }
    var e by remember { mutableStateOf(false) }
    val local = mutableStateOf(0)
    val nullableState = remember<MutableState<Int?>> { mutableStateOf(0) }
    val notLast = remember {
        mutableStateOf(4)
        5
    }
    mutableStateOf(6)
    onState(mutableStateOf<Int>(7))
    val receiver = mutableStateOf(8).value
    val saveable = rememberSaveable { mutableStateOf(9) }
    var saveableKeyed by rememberSaveable(a) { mutableStateOf(10L) }
    val retained = retain { mutableStateOf(11) }
    val qualifiedRemember = androidx.compose.runtime.remember { mutableStateOf(12) }
    val labeled = remember l@{ mutableStateOf(13) }
    for (i in 0..1) {
        mutableStateOf(14)
    }
    if (a > 0) {
        mutableStateOf(15)
        a = 1
    }
    mutableStateOf(16)
}

class Init {
    init {
        mutableStateOf(17)
    }

    fun make2(): MutableState<Int?> = mutableStateOf(18)
}
