package com.example

import com.example.compose.fake.AnimatedVisibility
import com.example.compose.fake.Composable
import com.example.compose.fake.Text

@Composable
fun Content(expanded: Boolean, showHint: Boolean) {
    AnimatedVisibility(visible = expanded) {
        if (showHint) {
            Text("Hint")
        }
    }
}
