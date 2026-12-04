// does not report override composable getter

val LocalCount = compositionLocalOf { 0 }

abstract class Base {
    abstract val currentValue: Int
        @Composable get
}

class Child : Base() {
    override val currentValue: Int
        @Composable get() = LocalCount.current
}
