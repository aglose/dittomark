package c13

import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.Dispatchers

fun useDispatchers() {
    runBlocking {
        launch(Dispatchers.Main) { }
    }
}
