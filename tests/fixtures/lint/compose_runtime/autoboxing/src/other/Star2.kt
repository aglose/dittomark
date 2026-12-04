package other2

import androidx.compose.runtime.*

val viaStar = mutableStateOf(0)
val viaStarPolicy = mutableStateOf(0, structuralEqualityPolicy())
