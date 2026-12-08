package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch as `x`
import kotlinx.coroutines.launch

@Composable
fun P11(scope: CoroutineScope, flow: Flow<Int>) {
    scope.launch { }
}
