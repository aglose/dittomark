package case04

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

val Content
    @Composable get() = Column {
        if (showText()) {
            Text("Hello")
        }
    }

fun showText(): Boolean = true
