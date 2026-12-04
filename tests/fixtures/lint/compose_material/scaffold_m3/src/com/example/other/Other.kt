package com.example.other

import androidx.compose.material3.Text
import androidx.compose.runtime.Composable

@Composable
fun Scaffold(content: @Composable (Int) -> Unit) {
    content(1)
}

@Composable
fun UsesItsOwnScaffold() {
    Scaffold { Text("a") }
}
