package test.pkg

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationVector1D
import androidx.compose.animation.core.animateDp
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.updateTransition
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.flow.MutableStateFlow

@Composable
fun Offsets(param: State<Dp>, plain: Dp, anim: Animatable<Float, AnimationVector1D>, mutable: MutableState<Dp>?) {
    val a by animateDpAsState(1.dp)
    Box(Modifier.offset(x = a))
    Box(Modifier.offset(a, 0.dp))
    Box(Modifier.offset { IntOffset(a.roundToPx(), 0) })
    Box(Modifier.absoluteOffset(x = a + 4.dp))
    val s = remember { mutableStateOf(1.dp) }
    Box(Modifier.offset(x = s.value))
    Box(Modifier.offset(y = param.value))
    Box(Modifier.offset(x = plain))
    val marker = remember { Animatable(0f) }
    Box(Modifier.offset(x = 10.dp * marker.value))
    Box(Modifier.offset(x = 10.dp * anim.value))
    var d by remember { mutableStateOf(0.dp) }
    Box(Modifier.offset(d))
    val e by remember { derivedStateOf { 1.dp } }
    Box(Modifier.offset(e, e))
    val f = 3.dp
    Box(Modifier.offset(f))
    Box(Modifier.offset(x = run { a }))
    Box(Modifier.padding(a))
    Box(Modifier.offset())
    val t = updateTransition(true)
    val g by t.animateDp { 1.dp }
    Box(Modifier.offset(g))
    val flow = MutableStateFlow(1.dp)
    val h by flow.collectAsState()
    Box(Modifier.offset(h))
    val i = mutableFloatStateOf(1f)
    Box(Modifier.offset(i.floatValue.dp))
    Box(Modifier.offset(x = mutable!!.value))
    val j: State<Dp> = s
    Box(Modifier.offset(j.value))
    val k = s
    Box(Modifier.offset(k.value))
    Box(Modifier.offset(x = (a)))
    Box(Modifier.offset(y = 1.dp, x = a))
}

class Holder {
    val st = mutableStateOf(1.dp)
    val plainProp = 1.dp

    @Composable
    fun Content() {
        Box(Modifier.offset(st.value))
        Box(Modifier.offset(plainProp))
    }
}
