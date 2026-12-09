package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.launchIn as `attachY`

@Composable
fun P2(scope: CoroutineScope, flow: Flow<Int>) {
    flow.attachY(scope)
}
