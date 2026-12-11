package case25

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

@Composable
fun Example(onDismiss: (() -> Unit)?) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    val holder = remember {
        val enabled = onDismiss.takeIf { latestOnDismiss != null }
        val disabled = onDismiss.takeUnless { latestOnDismiss != null }
        Holder(enabled, disabled)
    }
}

class Holder(val enabled: (() -> Unit)?, val disabled: (() -> Unit)?)
