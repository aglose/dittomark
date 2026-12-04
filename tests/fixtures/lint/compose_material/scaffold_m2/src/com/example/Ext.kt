package com.example

import androidx.compose.runtime.Composable

@Composable
fun Any.Scaffold(content: @Composable (Int) -> Unit) {
    content(1)
}
