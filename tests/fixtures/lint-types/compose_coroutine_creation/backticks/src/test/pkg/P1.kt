package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.launchIn as `attachX`

@Composable
fun P1(scope: CoroutineScope, flow: Flow<Int>) {
    flow.`attachX`(scope)
}
