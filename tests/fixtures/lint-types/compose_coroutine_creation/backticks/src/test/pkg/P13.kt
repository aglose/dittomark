package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.async as asyncA
import kotlinx.coroutines.async as `asyncA`

@Composable
fun P13(scope: CoroutineScope, flow: Flow<Int>) {
    scope.asyncA { }
}
