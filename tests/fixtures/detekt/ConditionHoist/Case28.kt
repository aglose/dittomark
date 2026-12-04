package com.example

import com.example.compose.fake.Column
import com.example.compose.fake.Text

fun Content(showText: Boolean) {
    Column {
        if (showText) {
            Text("Hello")
        }
    }
}
