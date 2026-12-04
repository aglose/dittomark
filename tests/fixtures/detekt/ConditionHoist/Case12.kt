package com.example

import com.example.compose.fake.AppTheme
import com.example.compose.fake.Composable
import com.example.compose.fake.Text

@Composable
fun Content(showText: Boolean) {
    AppTheme {
        if (showText) {
            Text("Hello")
        }
    }
}
