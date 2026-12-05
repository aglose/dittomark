package c10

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
    constructor() : this(Dispatchers)
}
