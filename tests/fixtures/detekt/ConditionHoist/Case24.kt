package com.example

import com.example.compose.fake.Composable
import com.example.compose.fake.Items
import com.example.compose.fake.Text

@Composable
fun Content(showText: Boolean) {
    Items(listOf("Hello")) { item ->
        if (showText) {
            Text(item)
        }
    }
}
