package c22

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

@Suppress("RedundantSuspendModifier")
suspend fun test() {
    GlobalScope.launch {
        listOf(1L, 2L, 3L).map {
            @Suppress("UNUSED_VARIABLE")
            val temp: (Long) -> Unit = Thread::sleep
        }
    }
}
