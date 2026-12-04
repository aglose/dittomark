// does not report override composable function

abstract class Base {
    @Composable
    abstract fun currentValue(): Int
}

class Child : Base() {
    @Composable
    override fun currentValue(): Int = 42
}
