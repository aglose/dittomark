package test.imp

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.runtime.retain.*
import test.other.retain

// An explicit import of another `retain` beats the runtime's star import.
@Composable
fun ImportedOther(ctx: Context) {
    retain { ctx }
    retain(ctx) { 1 }
}
