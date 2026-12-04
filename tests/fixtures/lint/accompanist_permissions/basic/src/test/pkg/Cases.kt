package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import com.google.accompanist.permissions.MultiplePermissionsState
import com.google.accompanist.permissions.PermissionState
import com.google.accompanist.permissions.rememberMultiplePermissionsState
import com.google.accompanist.permissions.rememberPermissionState

@Composable
fun Direct(state: PermissionState, multi: MultiplePermissionsState) {
    state.launchPermissionRequest()
    multi.launchMultiplePermissionRequest()
    if (true) {
        state.launchPermissionRequest()
    }
    val x = state.launchPermissionRequest()
    state?.launchPermissionRequest()
    (state as PermissionState).launchPermissionRequest()
}

@Composable
fun Remembered() {
    val camera = rememberPermissionState("android.permission.CAMERA")
    camera.launchPermissionRequest()
    val both = rememberMultiplePermissionsState(listOf("a", "b"))
    both.launchMultiplePermissionRequest()
    LaunchedEffect(Unit) {
        camera.launchPermissionRequest()
    }
    val onClick = { camera.launchPermissionRequest() }
    val composableLambda = @Composable { camera.launchPermissionRequest() }
    val typedLambda: @Composable () -> Unit = { camera.launchPermissionRequest() }
    @Composable
    fun localComposable() {
        camera.launchPermissionRequest()
    }
    fun localPlain() {
        camera.launchPermissionRequest()
    }
    val anon = object {
        val p = camera.launchPermissionRequest()
        fun m() {
            camera.launchPermissionRequest()
        }
    }
}

fun NotComposable(state: PermissionState) {
    state.launchPermissionRequest()
}

@Composable
fun Wrapper(content: @Composable () -> Unit) {}

fun plain(block: () -> Unit) {}

@Composable
fun WithTrailing(state: PermissionState) {
    plain { state.launchPermissionRequest() }
    plain(block = { state.launchPermissionRequest() })
}

@Composable
fun DefaultParam(
    state: PermissionState,
    content: @Composable () -> Unit = { state.launchPermissionRequest() },
    plain: () -> Unit = { state.launchPermissionRequest() },
) {}

class Holder(val state: PermissionState) {
    val prop = state.launchPermissionRequest()

    val composableGetter: Int
        @Composable get() {
            state.launchPermissionRequest()
            return 1
        }

    @Composable
    fun Member() {
        state.launchPermissionRequest()
    }

    val field: @Composable () -> Unit = { state.launchPermissionRequest() }
}

interface MyState {
    fun launchPermissionRequest()
}

@Composable
fun OwnType(state: MyState) {
    state.launchPermissionRequest()
}

@Composable
fun Mismatched(multi: MultiplePermissionsState, single: PermissionState?) {
    multi.launchPermissionRequest()
    single!!.launchPermissionRequest()
    single?.launchMultiplePermissionRequest()
}

@Composable
fun Fq(state: com.google.accompanist.permissions.PermissionState) {
    state.launchPermissionRequest()
}

@Composable
fun Shadowed(state: PermissionState) {
    val state = Other()
    state.launchPermissionRequest()
}

class Other {
    fun launchPermissionRequest() {}
}

@Composable
fun WithScope(state: PermissionState) {
    with(state) {
        launchPermissionRequest()
    }
    state.run { launchPermissionRequest() }
    state.let { it.launchPermissionRequest() }
}
