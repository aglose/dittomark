package test.other

import androidx.compose.runtime.Composable as C
import com.google.accompanist.permissions.PermissionState as PS
import com.google.accompanist.permissions.rememberPermissionState as remember1
import com.google.accompanist.permissions.*

@C
fun Aliased(state: PS) {
    state.launchPermissionRequest()
    remember1("x").launchPermissionRequest()
    com.google.accompanist.permissions.rememberPermissionState("y").launchPermissionRequest()
    val m = rememberMultiplePermissionsState(emptyList())
    m.launchMultiplePermissionRequest()
}

@C
fun StarTyped(state: MultiplePermissionsState) {
    state.launchMultiplePermissionRequest()
}

@androidx.compose.runtime.Composable
fun FqAnnotation(state: PS) {
    state.launchPermissionRequest()
}

@Composable
fun NotComposableAnnotation(state: PS) {
    state.launchPermissionRequest()
}
