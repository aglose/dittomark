package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch as go2

@Composable
fun P8(scope: CoroutineScope, flow: Flow<Int>) {
    scope.`go2` { }
}
