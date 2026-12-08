package test.pkg

import android.annotation.SuppressLint
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.key
import androidx.compose.runtime.rememberCoroutineScope
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.async as go
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.launchIn as attach
import kotlinx.coroutines.launch

fun CoroutineScope.async(block: () -> Unit) {}
fun Flow<Int>.launchIn(x: Int) {}

class Mine {
    fun launch(block: () -> Unit) {}
}

inline fun inl(block: () -> Unit) = block()
inline fun noinl(noinline block: () -> Unit) = block()
inline fun crossinl(crossinline block: () -> Unit) = block()

@Composable
fun Aliases(flow: Flow<Int>) {
    val scope = rememberCoroutineScope()
    scope.go { }
    flow.attach(scope)
    scope.async { }
    flow.launchIn(1)
    Mine().launch { }
    with(scope) { kotlinx.coroutines.launch { } }
}

@Composable
fun Enclosing(scope: CoroutineScope) {
    inl { scope.launch { } }
    noinl { scope.launch { } }
    crossinl { scope.launch { } }
    key(1) { scope.launch { } }
    CompositionLocalProvider { scope.launch { } }
    val c: @Composable () -> Unit = { scope.launch { } }
    val d = @Composable { scope.launch { } }
    val e = @Composable fun() { scope.launch { } }
    val f = fun() { scope.launch { } }
    @Composable
    fun Local() { scope.launch { } }
    fun local() { scope.launch { } }
    val obj = object : Runnable {
        override fun run() { scope.launch { } }
    }
    val local = scope.launch { }
}

val Prop: Int
    @Composable get() {
        rememberCoroutineScope().launch { }
        return 1
    }

val Prop2: Int
    get() {
        GlobalScopeHolder.scope.launch { }
        return 1
    }

object GlobalScopeHolder { lateinit var scope: CoroutineScope }

@Composable
fun Suppressed(scope: CoroutineScope) {
    @SuppressLint("CoroutineCreationDuringComposition")
    val a = scope.launch { }
    @Suppress("CoroutineCreationDuringComposition")
    val b = scope.launch { }
}

@SuppressLint("CoroutineCreationDuringComposition")
@Composable
fun SuppressedFun(scope: CoroutineScope) {
    scope.launch { }
}

@Composable
fun Defaults(scope: CoroutineScope, j: Any = scope.launch { }) {}
