// Own cases: local function values, references and receivers.
package own004

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

fun update(value: Any?) = Unit

fun register(callback: () -> Unit) = Unit

fun CoroutineScope.scoped() = Unit

@Composable
fun Example(list: List<Int>, state: MutableState<Int>, scope: CoroutineScope) {
    LaunchedEffect("lambdalaunch") {
        val cb = { launch { update(1) } }
        cb()
    }
    LaunchedEffect("lambdascoped") {
        val cb = { scoped() }
        cb()
    }
    LaunchedEffect("deferredscoped") { register { scoped() } }
    LaunchedEffect("localref") {
        fun helper(x: Int) {
            update(x)
        }
        list.forEach(::helper)
    }
    LaunchedEffect("localrefscoped") {
        fun helper(x: Int) {
            scoped()
        }
        list.forEach(::helper)
    }
    LaunchedEffect("localrefregistered") {
        fun helper() {
            scoped()
        }
        register(::helper)
    }
    LaunchedEffect("literal") { ({ update(1) })() }
    LaunchedEffect("literalscoped") { ({ scoped() })() }
    LaunchedEffect("anon") {
        val cb = fun() { update(1) }
        cb()
    }
    LaunchedEffect("neglitparen") { update(-(1)) }
    LaunchedEffect("buildListThis") { update(buildList { this.add(1) }) }
    LaunchedEffect("applyThis") { state.apply { value = 1 } }
    LaunchedEffect("withUnit") { with(Unit) { update(toString()) } }
    LaunchedEffect("withScopeLabel") { with(scope) { update(this@LaunchedEffect) } }
    LaunchedEffect("withScopeThis") { with(scope) { update(this) } }
    LaunchedEffect("withScopeScoped") { with(scope) { scoped() } }
    LaunchedEffect("letScope") { scope.let { it.scoped() } }
    LaunchedEffect("localfunthis") {
        fun helper() {
            update(this)
        }
        helper()
    }
    LaunchedEffect("localfunscoped") {
        fun helper() {
            scoped()
        }
        helper()
    }
    LaunchedEffect("objectscoped") {
        val r = object : Runnable {
            override fun run() {
                scoped()
            }
        }
        r.run()
    }
}
