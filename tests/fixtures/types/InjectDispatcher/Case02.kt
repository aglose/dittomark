package c2

import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers

fun useDispatchers(dispatcher: CoroutineDispatcher = Dispatchers.IO) {
    runBlocking {
        launch(dispatcher) { }
    }
}
