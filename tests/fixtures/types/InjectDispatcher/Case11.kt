package c11

import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.CoroutineDispatcher

interface IDispatchers {
    val IO: CoroutineDispatcher
}

@Suppress("InjectDispatcher")
object Dispatchers : IDispatchers {
    override val IO = kotlinx.coroutines.Dispatchers.IO
}

class DispatcherUser(private val dispatchers: Dispatchers) {
    fun dispatch() {
        runBlocking { launch(dispatchers.IO) { } }
    }
}
