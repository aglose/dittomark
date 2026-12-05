package c32

import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch

fun test() {
    GlobalScope.launch {
        GlobalScope.launch { 
            Thread.sleep(1000)
         }
    }
}
