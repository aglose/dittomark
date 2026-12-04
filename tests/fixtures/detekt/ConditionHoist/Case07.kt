package com.example

import com.example.compose.fake.BasicTextField
import com.example.compose.fake.Composable
import com.example.compose.fake.Column
import com.example.compose.fake.Text

@Composable
fun Content(showText: Boolean) {
    BasicTextField { innerTextField ->
        Column {
            if (showText) {
                Text("Hint")
            } else {
                innerTextField()
            }
        }
    }
}
