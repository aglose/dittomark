package c23

import java.util.Date
class Foo {
    val bla: Date = Date(System.currentTimeMillis()) + 300L
    companion object {
        private operator fun Date.plus(diff: Long): Date = Date(this.time + diff)
    }
}
