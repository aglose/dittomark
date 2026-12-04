package com.example

import com.example.compose.fake.Composable
import com.example.compose.fake.Column
import com.example.compose.fake.Text

val Content
    @Composable get() = Column {
        if (showText()) {
            Text("Hello")
        }
    }

fun showText(): Boolean = true
