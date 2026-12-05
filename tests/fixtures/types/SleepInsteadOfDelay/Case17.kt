package c17

import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch

inline fun suspendBlock(crossinline lambda: suspend () -> Unit) {
    MainScope().launch {
        lambda()
    }
}

fun test() {
    suspendBlock {
        Thread.sleep(1000L)
    }
}
