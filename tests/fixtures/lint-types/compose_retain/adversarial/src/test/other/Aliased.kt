package test.alias

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.runtime.retain.retain as keep
import test.other.retain

// `retain` is the other package's here; the runtime's is `keep`.
@Composable
fun Aliased(ctx: Context) {
    retain { ctx }
    keep { ctx }
    keep(ctx) { 1 }
}
