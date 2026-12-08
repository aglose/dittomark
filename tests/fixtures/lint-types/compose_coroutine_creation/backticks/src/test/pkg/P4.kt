package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch as `begin`

@Composable
fun P4(scope: CoroutineScope, flow: Flow<Int>) {
    scope.`begin` { }
}
