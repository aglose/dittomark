package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.mutableStateOf

@Composable
fun Slot(content: @Composable () -> Unit) {
    content()
}

fun plainSlot(content: @Composable () -> Unit) {}

inline fun inl(block: () -> Unit) = block()

@Composable
fun Labels() {
    Slot label@{
        mutableStateOf(1)
    }
    Slot(label@{ mutableStateOf(2) })
    inl label@{
        mutableStateOf(3)
    }
    inl(label@{ mutableStateOf(4) })
    Slot(@Composable { mutableStateOf(5) })
    Slot @Composable { mutableStateOf(6) }
    plainSlot(@Composable { mutableStateOf(7) })
    val a: @Composable () -> Unit = label@{ mutableStateOf(8) }
    val b = @Composable label@{ mutableStateOf(9) }
    Slot(content = (({ mutableStateOf(10) })))
    inl((({ mutableStateOf(11) })))
    Slot(fun() { mutableStateOf(12) })
    inl(fun() { mutableStateOf(13) })
    Slot { inl label@{ mutableStateOf(14) } }
    inl(@Composable { mutableStateOf(17) })
    inl @Composable { mutableStateOf(18) }
    Slot(@Composable fun() { mutableStateOf(19) })
    Slot(content = @Composable { mutableStateOf(20) })
    inl(content@{ mutableStateOf(21) })
    val c: @Composable () -> Unit = @Composable { mutableStateOf(22) }
    val d: @Composable () -> Unit = ({ mutableStateOf(23) })
    val e = (@Composable { mutableStateOf(24) })
}

fun notComposable() {
    plainSlot label@{
        mutableStateOf(15)
    }
    plainSlot(@Composable { mutableStateOf(16) })
}
