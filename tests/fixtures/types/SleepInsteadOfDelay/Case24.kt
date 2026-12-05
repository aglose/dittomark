package c24

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

fun test() {
    GlobalScope.launch {
        listOf(1L, 2L, 3L).map {
            Thread.sleep(it)
        }
    }
}
