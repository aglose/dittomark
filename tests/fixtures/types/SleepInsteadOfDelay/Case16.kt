package c16

import kotlinx.coroutines.MainScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

fun suspendBlock(lambda: (suspend (Long) -> Unit)) {
    MainScope().launch {
        lambda(1000)
    }
}

fun test1() {
    suspendBlock(lambda = ::delay)
}
