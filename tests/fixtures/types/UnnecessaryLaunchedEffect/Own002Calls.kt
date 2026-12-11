// Own cases: calls, receivers, lambdas, and the real kotlinx-coroutines.
package own002

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

fun update(value: Any?) = Unit

class Presenter {
    var counter = 0

    fun doIt() = Unit

    @Composable
    fun Ui(onEvent: (String) -> Unit, onSuspend: suspend () -> Unit, scope: CoroutineScope, flow: Flow<Int>) {
        LaunchedEffect("member") { doIt() }
        LaunchedEffect("memberprop") { update(counter) }
        LaunchedEffect("this") { update(this@Presenter) }
        LaunchedEffect("lambdaparam") { onEvent("x") }
        LaunchedEffect("suspendparam") { onSuspend() }
        LaunchedEffect("delay") { delay(10) }
        LaunchedEffect("launch") { launch { update(1) } }
        LaunchedEffect("scopelaunch") { scope.launch { delay(10) } }
        LaunchedEffect("collect") { flow.collect { update(it) } }
        LaunchedEffect("isActive") { update(isActive) }
        LaunchedEffect("coroutineContext") { update(coroutineContext) }
        LaunchedEffect("let") { counter.let { update(it) } }
        LaunchedEffect("safelet") { onEvent.let { it("y") } }
        LaunchedEffect("forEach") { listOf(1, 2).forEach { update(it) } }
        LaunchedEffect("run") { run { update(1) } }
        LaunchedEffect("apply") { apply { update(1) } }
        LaunchedEffect("also") { counter.also { update(it) } }
        LaunchedEffect("toString") { update(toString()) }
        LaunchedEffect("thisplain") { update(this) }
        LaunchedEffect("ifelse") {
            if (counter > 1) {
                doIt()
            } else {
                update(null)
            }
        }
        LaunchedEffect("when") {
            when (counter) {
                1 -> doIt()
                else -> update(2)
            }
        }
        LaunchedEffect("try") {
            try {
                doIt()
            } catch (e: IllegalStateException) {
                update(e)
            }
        }
        LaunchedEffect("objectliteral") {
            val r = object : Runnable {
                override fun run() {
                    doIt()
                }
            }
            update(r)
        }
        LaunchedEffect("ctor") { update(StringBuilder().append(1)) }
        LaunchedEffect("callable") { listOf(1).forEach(::update) }
        LaunchedEffect("boundcallable") { listOf(1).forEach(this@Presenter::update2) }
        LaunchedEffect("return") {
            if (counter == 0) return@LaunchedEffect
            doIt()
        }
        LaunchedEffect(counter, onEvent) { doIt() }
        LaunchedEffect(counter, onEvent, scope) { doIt() }
        LaunchedEffect(counter, onEvent, scope, flow) { doIt() }
        LaunchedEffect(key1 = counter) { doIt() }
    }

    fun update2(value: Int) = Unit
}

class ScopedPresenter(private val scope: CoroutineScope) : CoroutineScope by scope {
    fun doIt() = Unit

    @Composable
    fun Ui() {
        LaunchedEffect("scopedmember") { doIt() }
        LaunchedEffect("scopedlaunch") { this@ScopedPresenter.launch { doIt() } }
    }
}

@Composable
fun StateCases(state: MutableState<Int>) {
    LaunchedEffect("statevalue") { state.value = 1 }
    LaunchedEffect("stateread") { update(state.value) }
    val current by rememberUpdatedState(state)
    LaunchedEffect("delegated") { update(current) }
}
