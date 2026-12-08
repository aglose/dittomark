package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch

@Composable
fun P15(scope: CoroutineScope, flow: Flow<Int>) {
    scope.`launch` { }
}
