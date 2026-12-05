package c15

import kotlinx.coroutines.MainScope
import kotlinx.coroutines.launch

fun suspendBlock(lambda: (suspend (Long) -> Unit)) {
    MainScope().launch {
        lambda(1000)
    }
}

fun test1() {
    suspendBlock(lambda = Thread::sleep)
}
