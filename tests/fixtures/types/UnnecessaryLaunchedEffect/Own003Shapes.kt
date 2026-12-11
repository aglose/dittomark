// Own cases: shapes real code has.
package own003

import androidx.compose.runtime.*
import kotlinx.coroutines.CoroutineScope

fun update(value: Any?) = Unit

suspend fun fetch() = Unit

fun register(callback: () -> Unit) = Unit

object Analytics {
    fun track(name: String) = Unit
}

class Tracker {
    fun track(name: String) = Unit

    companion object {
        fun create() = Tracker()
    }
}

@Composable
fun Example(list: List<Int>, state: MutableState<Int>, tracker: Tracker?, scope: CoroutineScope) {
    LaunchedEffect("neglit") { update(-1) }
    LaunchedEffect("notlit") { update(!true) }
    LaunchedEffect("empty") {}
    LaunchedEffect("comment") {
        // nothing
    }
    LaunchedEffect("println") { println("x") }
    LaunchedEffect("error") { error("x") }
    LaunchedEffect("localval") {
        val x = 1
        update(x)
    }
    LaunchedEffect("locallambda") {
        val cb = { update(1) }
        cb()
    }
    LaunchedEffect("locallambdasuspend") {
        val cb = { register { } }
        cb()
    }
    LaunchedEffect("deferredsuspend") { register { scope.toString() } }
    LaunchedEffect("thread") { Thread { update(1) }.start() }
    LaunchedEffect("mapchain") { list.map { it + 1 }.forEach { update(it) } }
    LaunchedEffect("buildList") { update(buildList { add(1) }) }
    LaunchedEffect("withstate") { with(state) { value = 1 } }
    LaunchedEffect("concat") { update("a" + 1) }
    LaunchedEffect("object") { Analytics.track("x") }
    LaunchedEffect("companion") { Tracker.create().track("y") }
    LaunchedEffect("safecall") { tracker?.track("z") }
    LaunchedEffect("elvisreturn") {
        val t = tracker ?: return@LaunchedEffect
        t.track("w")
    }
    LaunchedEffect("firstOrNull") { list.firstOrNull { it > 1 }?.let { update(it) } }
    LaunchedEffect("localfunsuspend") {
        suspend fun helper() {
            fetch()
        }
        update(1)
    }
    LaunchedEffect("localfuncalled") {
        fun helper() {
            update(2)
        }
        helper()
    }
    LaunchedEffect("anonfun") { register(fun() { update(3) }) }
    LaunchedEffect("lambdavalue") { register({ update(4) }) }
    LaunchedEffect("generic") { update(listOf(1).first()) }
    LaunchedEffect("statevaluethis") { state.value = state.value + 1 }
    LaunchedEffect("ifexpr") { update(if (list.isEmpty()) 0 else list.size) }
    LaunchedEffect("whenexpr") {
        when {
            list.isEmpty() -> update(0)
            list.size > 3 -> fetch()
        }
    }
    LaunchedEffect("trycatchsuspend") {
        try {
            fetch()
        } finally {
            update(1)
        }
    }
}

@Suppress("UnnecessaryLaunchedEffect")
@Composable
fun Suppressed() {
    LaunchedEffect("suppressed") { update(1) }
}

@Composable
fun Labeled() {
    LaunchedEffect("labeled") label@{ update(1) }
    LaunchedEffect("annotated") @Suppress("UNUSED") { update(1) }
}
