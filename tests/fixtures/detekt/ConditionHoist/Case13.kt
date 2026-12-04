package com.example

import com.example.compose.fake.Composable
import com.example.compose.fake.DesignColumn
import com.example.compose.fake.Text

@Composable
fun Content(showText: Boolean) {
    DesignColumn {
        if (showText) {
            Text("Hello")
        }
    }
}
