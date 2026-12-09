package test.pkg

import androidx.compose.runtime.Composable
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch as `beginB`

@Composable
fun P5(scope: CoroutineScope, flow: Flow<Int>) {
    scope.beginB { }
}
