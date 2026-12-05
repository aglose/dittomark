package c1

import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.Dispatchers

fun useDispatchers() {
    runBlocking {
        launch(Dispatchers.IO) { }
    }
}
