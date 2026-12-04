package com.example

import com.example.compose.fake.Composable
import com.example.compose.fake.Column
import com.example.compose.fake.Text

data class Item(val name: String, val visible: Boolean)

@Composable
fun Content(items: List<Item>) {
    Column {
        items.forEach { item ->
            if (item.visible) {
                Text(item.name)
            }
        }
    }
}
