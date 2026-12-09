package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.ui.focus.FocusRequester

@Composable
fun Unresolved() {
    Unknown()
    FocusRequester(1)
    make(1)
}

