package c4

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers

class MyRepository(dispatcher: CoroutineDispatcher) {
    constructor() : this(Dispatchers.IO)
}
