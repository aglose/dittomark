package com.example

import androidx.compose.runtime.Composable
import androidx.compose.runtime.saveable.autoSaver as auto
import androidx.compose.runtime.saveable.rememberSaveable as rs

@Composable
fun Aliased() {
    val a = rs(auto<Int>()) { 1 }
}
