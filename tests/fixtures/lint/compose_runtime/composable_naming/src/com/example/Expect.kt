package com.example

import androidx.compose.runtime.Composable

@Composable
expect fun expectLower()

@Composable
expect fun ExpectUpperInt(): Int

@Composable
expect fun ExpectFine()

@Composable
actual fun actualLower() {}

@Composable
actual fun ActualUpperInt(): Int = 1

@Composable
external fun externalLower()
