package c21

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

fun test() {
    GlobalScope.launch { 
        Thread.sleep(1000L).also { 
            println(it)
        }
    }
}
