package com.example

import com.example.compose.fake.BoxWithConstraints
import com.example.compose.fake.Composable
import com.example.compose.fake.Text

@Composable
fun Content() {
    BoxWithConstraints {
        if (maxWidth > 600) {
            Text("Wide")
        }
    }
}
