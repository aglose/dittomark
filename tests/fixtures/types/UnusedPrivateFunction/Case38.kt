package c38

import java.util.Date
class Foo {
    companion object {
        private operator fun Date.minus(diff: Long): Date = Date(this.time - diff)
    }
}
