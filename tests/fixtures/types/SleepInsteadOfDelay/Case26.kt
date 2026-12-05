package c26

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlin.concurrent.thread
import kotlinx.coroutines.withContext

fun test() {
    GlobalScope.launch {
        listOf(emptyList<Long>()).map { delays ->
            thread {
                delays.map {
                    Thread.sleep(it)
                }
            }
        }
    }
}
