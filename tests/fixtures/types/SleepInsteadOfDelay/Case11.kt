package c11

import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch

fun suspendBlock(lambda: (suspend () -> Unit)) {
    MainScope().launch { 
        lambda()
    }
}

fun test() {
    suspendBlock { 
        Thread.sleep(1000L)
    }
}
