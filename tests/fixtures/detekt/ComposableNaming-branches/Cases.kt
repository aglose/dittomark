package a

@Composable
fun lowercaseUnit() {}

@Composable
fun lowercaseExplicitUnit(): Unit {}

@Composable
fun lowercaseQualifiedUnit(): kotlin.Unit {}

@Composable
fun UppercaseNullableUnit(): Unit? { return null }

@Composable
fun UppercaseValue(): Int { return 1 }

@Composable
fun lowercaseValue(): Int { return 1 }

@Composable
fun UppercaseExpression(): Int = 1

@Composable
fun lowercaseExpression() = Text("a")

@Composable
fun Receiver.lowercaseWithReceiver() {}

@Composable
fun Receiver.UppercaseWithReceiverValue(): Int { return 1 }

@Composable
operator fun Thing.invoke(): Int { return 1 }

abstract class Base {
    @Composable
    abstract fun content()

    @Composable
    abstract fun Content2(): String
}

class Impl : Base() {
    @Composable
    override fun content() {}

    @Composable
    override fun Content2(): String { return "" }
}

@Suppress("ComposableNaming")
@Composable
fun suppressedLowercase() {}

@Composable
fun _underscore() {}

@Composable
fun Éclair(): Int { return 1 }

@Composable
fun éclair() {}

@Composable
fun `backticked name`() {}

@androidx.compose.runtime.Composable
fun qualifiedAnnotation() {}

@Composable
fun Outer() {
    @Composable
    fun localLowercase() {}

    val anonymous = @Composable fun() {}
}

fun notComposable() {}

@Composable
fun ProfilePresenter(): Something { }

class Holder @Composable constructor() {
    @Composable
    constructor(x: Int) : this() {}
}

class lowercaseHolder {
    @Composable
    constructor(x: Int) {}
}
