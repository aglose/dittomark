package c25

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

fun test() {
    GlobalScope.launch {
        listOf(emptyList<Long>()).map { delays ->
            delays.map {
                Thread.sleep(it)
            }
        }
    }
}
