package test.pkg

import androidx.compose.runtime.mutableStateOf as mutableStateOfAlias
import test.other.mutableStateOf as ms
import test.other.mutableStateOf

val al1 = mutableStateOfAlias(mutableListOf(1))
val al2 = ms(mutableListOf(1))
val al3 = mutableStateOf(mutableListOf(1))
