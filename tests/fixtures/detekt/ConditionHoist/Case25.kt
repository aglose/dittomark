package com.example

import com.example.compose.fake.Composable
import com.example.compose.fake.Scaffold
import com.example.compose.fake.Text

@Composable
fun Content(showText: Boolean) {
    Scaffold {
        if (showText) {
            Text("Hello")
        }
    }
}
