package com.example

import com.example.compose.fake.Composable
import com.example.compose.fake.Icon
import com.example.compose.fake.ListItem
import com.example.compose.fake.Text

@Composable
fun Content(showIcon: Boolean) {
    ListItem(
        headlineContent = {
            Text("Title")
        },
        trailingContent = {
            if (showIcon) {
                Icon()
            }
        },
    )
}
