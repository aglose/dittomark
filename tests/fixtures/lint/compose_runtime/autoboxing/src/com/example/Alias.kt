package com.example

import androidx.compose.runtime.mutableStateOf as msf
import androidx.compose.runtime.structuralEqualityPolicy as sep

val aliased = msf(0)
val aliasedPolicy = msf(0, sep())
