package c20

import java.util.concurrent.Callable
val a = object : Callable<Int> {
    override fun call(): Int {
        return 1
    }
}
