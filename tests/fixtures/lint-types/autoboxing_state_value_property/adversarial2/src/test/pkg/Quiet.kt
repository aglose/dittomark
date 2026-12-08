@file:Suppress("AutoboxingStateValueProperty")

package test.pkg

import androidx.compose.runtime.MutableIntState

fun fileSuppressed(s: MutableIntState) {
    s.value = 1
    println(s.value)
}
