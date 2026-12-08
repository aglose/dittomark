package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember

@Composable
fun Wrapper(content: @Composable () -> Unit) {
    content()
}

fun plain(block: () -> Unit) = block()

inline fun inl(block: () -> Unit) = block()

inline fun inlNo(noinline block: () -> Unit) = block()

inline fun inlCross(crossinline block: () -> Unit) = block()

@Composable
inline fun composableInline(block: () -> Unit) = block()

@Composable
fun Lambdas() {
    Wrapper {
        val a = mutableStateOf(0)
    }
    plain {
        val b = mutableStateOf(1)
    }
    inl {
        val c = mutableStateOf(2)
    }
    inlNo {
        val d = mutableStateOf(3)
    }
    inlCross {
        val e = mutableStateOf(4)
    }
    composableInline {
        val f = mutableStateOf(5)
    }
    run {
        val g = mutableStateOf(6)
    }
    listOf(1).forEach {
        val h = mutableStateOf(it)
    }
    LaunchedEffect(Unit) {
        val i = mutableStateOf(7)
    }
    val lazyState by lazy { mutableStateOf(8) }
    val j = 1.let { mutableStateOf(it) }
    inl {
        inl {
            val k = mutableStateOf(9)
        }
        plain {
            val l = mutableStateOf(10)
        }
    }
    val lam = { mutableStateOf(11) }
    val clam = @Composable { mutableStateOf(12) }
    val tlam: @Composable () -> Unit = { mutableStateOf(13) }
    val anon = fun() { mutableStateOf(14) }
    val canon = @Composable fun() { mutableStateOf(15) }
    fun local() {
        mutableStateOf(16)
    }
    @Composable
    fun localComposable() {
        mutableStateOf(17)
    }
    remember {
        inl { mutableStateOf(18) }
    }
    Wrapper(content = { mutableStateOf(19) })
    Wrapper(content = label@{ mutableStateOf(20) })
}

fun outer() {
    Wrapper2 {
        mutableStateOf(21)
    }
}

fun Wrapper2(content: @Composable () -> Unit) {}

val composableLambda: @Composable () -> Unit = {
    mutableStateOf(22)
}

val getterState
    @Composable get() = mutableStateOf(23)

val plainGetter
    get() = mutableStateOf(24)
