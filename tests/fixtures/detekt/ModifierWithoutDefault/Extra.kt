package extra

interface Iface {
    @Composable
    fun InInterface(modifier: Modifier)
}

abstract class Base {
    @Composable
    abstract fun Abstract(modifier: Modifier)

    @Composable
    open fun Open(modifier: Modifier) {}
}

class Impl : Base() {
    @Composable
    override fun Abstract(modifier: Modifier) {}
}

@Composable
actual fun Actual(modifier: Modifier) {}

@Composable
expect fun Expect(modifier: Modifier)

@Composable
fun Modifier.Receiver(modifier: Modifier) {}

@Composable
fun GlanceModifier.GlanceReceiver(modifier: Modifier) {}

@Composable
fun Glance(modifier: GlanceModifier, other: Modifier = Modifier, nullable: Modifier?) {}

class Holder @Composable constructor(modifier: Modifier)

@androidx.compose.runtime.Composable
fun Qualified(modifier: Modifier) {}

@Composable
fun Vararg(vararg modifier: Modifier) {}
