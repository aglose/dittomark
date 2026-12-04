package com.example

// No imports: only names written in full resolve.
@androidx.compose.runtime.Composable
fun qualifiedLower() {}

@androidx.compose.runtime.Composable
fun QualifiedParams(body: @androidx.compose.runtime.Composable () -> Unit, text: String) {}

@Composable
fun unresolvedLower() {}

@androidx.compose.Composable
fun otherQualifiedLower() {}

@runtime.Composable
fun partlyQualifiedLower() {}

val qualifiedBad = androidx.compose.runtime.compositionLocalOf { 0 }
val qualifiedTyped: androidx.compose.runtime.CompositionLocal<Int> = qualifiedBad
val unresolvedBad = compositionLocalOf { 0 }
val unresolvedTyped: CompositionLocal<Int> = qualifiedBad
val otherQualified = androidx.compose.compositionLocalOf { 0 }
