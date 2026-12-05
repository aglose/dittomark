package c14

import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch

fun suspendBlock(lambda: suspend () -> Unit) {
    MainScope().launch { 
        lambda()
    }
}

fun test() {
    suspendBlock(lambda = ({ 
        Thread.sleep(1000L)
    }))
}
