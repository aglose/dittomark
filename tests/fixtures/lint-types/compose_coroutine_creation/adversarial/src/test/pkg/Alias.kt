package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch as async
import kotlinx.coroutines.async as launch
import kotlinx.coroutines.flow.launchIn as `launch in`
import other.go as launchIn

@Composable
fun Swapped(scope: CoroutineScope, flow: Flow<Int>) {
    scope.async { }
    scope.launch { 1 }
    flow.`launch in`(scope)
    launchIn { }
}

@Composable
fun Local(scope: CoroutineScope) {
    class Inner {
        fun async(block: () -> Unit) {}
        @Composable
        fun Use() { async { } }
    }
    scope.async { }
}
