package com.gaps2

import androidx.compose.runtime.*

// Declared here, used in StarOther.kt: the package's own `remember` comes before the `*` import.
fun remember(block: () -> Unit) = block()

var counter2 = 0
