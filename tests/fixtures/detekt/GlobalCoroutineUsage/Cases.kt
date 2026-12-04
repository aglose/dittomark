package cases

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

fun bar(scope: CoroutineScope) = Unit

fun launchIt() {
    GlobalScope.launch { delay(1_000L) }
}

fun asyncIt() {
    GlobalScope.async { delay(1_000L) }
}

fun asArgument() {
    bar(GlobalScope)
}

fun asValue() {
    val scope = GlobalScope
    bar(scope)
    scope.launch { }
}

fun shapes(dispatcher: kotlin.coroutines.CoroutineContext) {
    GlobalScope.launch(dispatcher) { delay(1) }
    GlobalScope.launch<Unit> { delay(1) }
    GlobalScope.async(dispatcher) { 1 }.invokeOnCompletion { }
    val job = GlobalScope.launch { }
    val deferred = GlobalScope.async { 1 }
    kotlinx.coroutines.GlobalScope.launch { }
    kotlinx.coroutines.GlobalScope.async { 1 }
    GlobalScope?.launch { }
    (GlobalScope).launch { }
    GlobalScope
        .launch { }
    GlobalScope.
        async { }
    GlobalScope . launch { }
    GlobalScope.coroutineContext
    GlobalScope.run { launch { } }
    GlobalScope.apply { async { 1 } }
    GlobalScope.launch
    GlobalScope.async
    GlobalScope.launch.toString()
    GlobalScope.launch { }.cancel()
    GlobalScope.launch { GlobalScope.async { 1 } }
    GlobalScope.`launch` { }
    `GlobalScope`.launch { }
    GlobalScope.launchIn(1)
    GlobalScope.produce { }
    val ref = GlobalScope::launch
    bar(GlobalScope.also { it.launch { } })
    with(GlobalScope) { launch { } }
    GlobalScope/* comment */.launch { }
    GlobalScope.launch()
    GlobalScope.launch(block = { })
    GlobalScope.async.await()
    Other.GlobalScope.launch { }
    GlobalScope.Other.launch { }
}

object Other {
    val GlobalScope = kotlinx.coroutines.GlobalScope
}

@Suppress("GlobalCoroutineUsage")
fun suppressed() {
    GlobalScope.launch { }
}

class Service {
    private val job = GlobalScope.launch { }

    init {
        GlobalScope.async { }
    }

    fun start() = GlobalScope.launch { }
}
