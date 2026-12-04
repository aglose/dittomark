package com.example

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Composable as C
import androidx.compose.runtime.compositionLocalOf as clo
import androidx.compose.runtime.compositionLocalOf

// Imported under both names: both work.
@Composable
fun bothLower() {}

@C
fun bothAliasLower() {}

val bothBad = compositionLocalOf { 0 }
val bothAliasBad = clo { 0 }
