package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch as `launch`

@Composable
fun P7(scope: CoroutineScope, flow: Flow<Int>) {
    scope.`launch` { }
}
