package c18

import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch

inline fun suspendBlock(noinline lambda: suspend () -> Unit) {
    MainScope().launch {
        lambda()
    }
}

fun test() {
    suspendBlock {
        Thread.sleep(1000L)
    }
}
