package c9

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

class MyRepository(dispatchers: Dispatchers) {
    init {
        runBlocking { launch(dispatchers.IO) { } }
    }
}
