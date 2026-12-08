package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before20() {
    remember(doSomething()) { 1 }
}

@Composable
fun LocalVar() {
    val x = remember(doSomething()) { 1 }
    var y = 0
    y += remember(doSomething()) { 1 }
    println(x + y)
}

@Composable
fun After20() {
    remember(doSomething()) { 1 }
}
