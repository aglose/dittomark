package com.example

import com.example.compose.fake.BoxWithConstraints
import com.example.compose.fake.BoxWithConstraintsScope
import com.example.compose.fake.Composable
import com.example.compose.fake.Text

fun BoxWithConstraintsScope.isExpanded(): Boolean = maxWidth > 600

@Composable
fun Content() {
    BoxWithConstraints {
        if (isExpanded()) {
            Text("Visible")
        }
    }
}
