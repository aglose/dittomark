package com.example

import com.example.compose.fake.Composable
import com.example.compose.fake.Column
import com.example.compose.fake.Text

@Composable
fun Content(showText: Boolean) {
    Column {
        val label = "Hello"
        if (showText) {
            Text(label)
        }
    }
}
