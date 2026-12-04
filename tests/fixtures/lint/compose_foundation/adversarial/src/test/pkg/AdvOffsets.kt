package test.pkg

import android.graphics.Rect
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

class Member(val x: Dp) {
    @Composable
    fun f() {
        val x = remember { mutableStateOf(1.dp) }
        Modifier.offset(this.x)
        Modifier.offset(x.value)
    }
}

@Composable
fun Receivers(rect: Rect, s: State<Int>, d: State<Dp>, modifier: Modifier) {
    rect.offset(s.value, s.value)
    Modifier.offset(d.value)
    modifier.offset(d.value)
    modifier.padding(1.dp).offset(d.value)
    Modifier.padding(1.dp).absoluteOffset(y = d.value)
    modifier?.offset(d.value)
    (modifier).offset(d.value)
    modifier.then(Modifier).offset(d.value, d.value)
}

@Composable
fun WhenSubject(o: Any) {
    val d = remember { mutableStateOf(1.dp) }
    when (val d = 2.dp) {
        else -> Modifier.offset(d)
    }
    Modifier.offset(d.value)
}

@Composable
fun LambdaShadow(list: List<Dp>) {
    val d = remember { mutableStateOf(1.dp) }
    list.forEach { d -> Modifier.offset(d) }
    list.forEach { Modifier.offset(d.value) }
    Modifier.offset(run { d.value })
    Modifier.offset("$d".length.dp)
    Modifier.offset(x = d.value, y = 1.dp)
    Modifier.offset(x = 1.dp) { }
}

class Shadow {
    fun offset(x: Dp) = x
    @Composable
    fun use() {
        val d = remember { mutableStateOf(1.dp) }
        offset(d.value)
    }
}

fun Modifier.ext(d: State<Dp>) = offset(d.value)

@Composable
fun Delegated() {
    val d by remember { mutableStateOf(1.dp) }
    Modifier.offset(d)
    val e by lazy { 1.dp }
    Modifier.offset(e)
}
