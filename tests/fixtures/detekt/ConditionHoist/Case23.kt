package com.example

import com.example.compose.fake.Composable
import com.example.compose.fake.ScopedColumn
import com.example.compose.fake.Text

@Composable
fun Content(showText: Boolean) {
    ScopedColumn {
        if (showText) {
            Text("Hello")
        }
    }
}
