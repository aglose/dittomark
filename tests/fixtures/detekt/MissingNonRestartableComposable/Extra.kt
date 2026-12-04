package com.example

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.ui.Modifier

@Composable
fun Content(value: String) {}

@Composable
fun Wrapper(value: String) = Content(value)

@Composable
fun BlockWrapper(value: String) {
    Content(value)
}

@Composable
@ReadOnlyComposable
fun ro(): String = "x"

@Composable
fun notRo(): String = ro()

@Composable
fun Branch(modifier: Modifier = Modifier, flag: Boolean) {
    if (flag) {
        Content2(modifier = modifier)
    } else {
        Content2()
    }
}

@Composable
fun Content2(modifier: Modifier = Modifier) {}
