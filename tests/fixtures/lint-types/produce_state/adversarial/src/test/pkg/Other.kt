package test.pkg

import androidx.compose.runtime.MutableState
import androidx.compose.runtime.ProduceStateScope

fun anotherFile(s: ProduceStateScope<Int>) {}
fun anotherFileMs(s: MutableState<Int>?) {}
