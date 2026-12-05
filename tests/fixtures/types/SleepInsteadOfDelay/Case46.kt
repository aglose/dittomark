package c46

import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.launch

val t = GlobalScope.launch {
    Thread.sleep(1000L)
}
