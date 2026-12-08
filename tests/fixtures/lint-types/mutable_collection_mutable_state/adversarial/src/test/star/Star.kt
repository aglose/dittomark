package test.star

import androidx.compose.runtime.*
import test.other.mutableStateOf as otherOf

val s1 = mutableStateOf(mutableListOf(1))
val s2 = otherOf(mutableListOf(1))
val s3 = mutableStateOf(listOf(1))
