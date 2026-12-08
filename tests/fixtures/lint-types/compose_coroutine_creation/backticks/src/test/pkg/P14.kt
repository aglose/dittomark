package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.`launchIn`

@Composable
fun P14(scope: CoroutineScope, flow: Flow<Int>) {
    flow.launchIn(scope)
}
