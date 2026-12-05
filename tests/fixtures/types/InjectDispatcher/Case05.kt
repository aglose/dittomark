package c5

import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers

class MyRepository(private val dispatcher: CoroutineDispatcher = Dispatchers.IO)
