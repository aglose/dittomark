package test.pkg

import androidx.compose.runtime.*

@Composable
fun Before4() {
    remember(doSomething()) { 1 }
}

@Composable
fun Subj() {
    when (val s = remember(doSomething()) { 1 }) { 1 -> println(s) }
}

@Composable
fun After4() {
    remember(doSomething()) { 1 }
}
