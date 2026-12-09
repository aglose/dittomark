package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before15() {
    remember(doSomething()) { 1 }
}

open class Base(val x: Int)
class Derived : Base(remember(doSomething()) { 1 })

@Composable
fun After15() {
    remember(doSomething()) { 1 }
}
