package case27

import androidx.compose.runtime.*
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable

class Scheduler {
    fun run(block: () -> Unit) {}
}

@Composable
fun Example(onDismiss: () -> Unit, scheduler: Scheduler) {
    val latestOnDismiss by rememberUpdatedState(onDismiss)
    val holder = remember {
        scheduler.run {
            latestOnDismiss()
        }
        Holder(onDismiss)
    }
}

class Holder(val onDismiss: () -> Unit)
