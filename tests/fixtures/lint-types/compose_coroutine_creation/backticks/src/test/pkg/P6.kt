package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.async as `async`

@Composable
fun P6(scope: CoroutineScope, flow: Flow<Int>) {
    scope.async { }
}
