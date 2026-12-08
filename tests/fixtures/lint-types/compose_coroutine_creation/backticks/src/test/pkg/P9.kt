package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.launchIn as attachZ

@Composable
fun P9(scope: CoroutineScope, flow: Flow<Int>) {
    flow.attachZ(scope)
}
