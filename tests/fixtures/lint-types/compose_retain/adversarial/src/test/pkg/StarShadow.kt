package test.pkg

import android.content.Context
import android.view.View
import androidx.compose.runtime.Composable
import androidx.compose.runtime.retain.*

// The same-package `retain`s (SamePackage.kt) beat a star import.
@Composable
fun StarLoses(ctx: Context, view: View) {
    retain { ctx }
    retain("k") { view }
    // Only the runtime's has a vararg of keys: this one is the runtime's.
    retain(view, view) { 1 }
    androidx.compose.runtime.retain.retain { ctx }
}
