package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.mutableDoubleStateOf
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.mutableStateSetOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.structuralEqualityPolicy
import androidx.compose.runtime.snapshots.SnapshotStateList
import androidx.compose.runtime.mutableStateOf as msf

@Composable
fun Positives() {
    val a = mutableStateOf(0)
    val b = mutableStateListOf<Int>()
    val c = mutableStateMapOf<Int, Int>()
    val d = derivedStateOf { a.value }
    val e = mutableIntStateOf(0)
    val f = mutableFloatStateOf(0f)
    val g = mutableLongStateOf(0L)
    val h = mutableDoubleStateOf(0.0)
    val i = mutableStateSetOf<Int>()
    val j = mutableStateListOf(1, 2)
    val k = androidx.compose.runtime.mutableStateOf(1)
    val l = msf(2)
    val m = mutableStateOf(0, structuralEqualityPolicy())
    val n = derivedStateOf(structuralEqualityPolicy()) { 1 }
    val o = mutableStateMapOf(1 to 2)
    mutableStateOf(3)
    println(mutableStateOf(4))
    val p = if (a.value > 0) mutableStateOf(5) else mutableStateOf(6)
    val q = SnapshotStateList<Int>()
    val r: State<Int> = mutableStateOf(7)
}

@Composable
fun Negatives(key: Int) {
    val a = remember { mutableStateOf(0) }
    val b = remember(key) { mutableStateListOf<Int>() }
    val c = remember { derivedStateOf { a.value } }
    val d = androidx.compose.runtime.remember { mutableIntStateOf(0) }
}

fun notComposable() {
    val a = mutableStateOf(0)
    val b = derivedStateOf { a.value }
}

val topLevel = mutableStateOf(0)

class Holder {
    val member = mutableStateOf(0)
    init {
        mutableStateOf(1)
    }
    @Composable
    fun Member() {
        val x = mutableStateOf(2)
    }
}

@Composable
@Suppress("UnrememberedMutableState")
fun Suppressed() {
    val a = mutableStateOf(0)
}

@Composable
fun SuppressedLocal() {
    @Suppress("UnrememberedMutableState")
    val a = mutableStateOf(0)
    val b = mutableStateOf(1)
}
