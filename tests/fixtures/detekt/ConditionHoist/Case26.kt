package com.example

import com.example.compose.fake.Composable
import com.example.compose.fake.Column
import com.example.compose.fake.Modifier
import com.example.compose.fake.Text

@Composable
fun Content(showText: Boolean, modifier: Modifier) {
    Column(modifier = modifier) {
        if (showText) {
            Text("Hello")
        }
    }
}
