package case50

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

sealed interface UiState
object Loading : UiState

@Composable
fun Content(state: UiState) {
    Column {
        if (state is Loading) {
            Text("loading")
        }
    }
}
