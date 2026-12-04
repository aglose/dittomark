package a

internal object ButtonDefaults { val x = 1 }

@Composable
fun Button(x: Int = ButtonDefaults.x) {}

private object CardDefaults { val x = 1 }

@Composable
internal fun Card() {
    val y = CardDefaults.x
}

private object ChipDefaults

@Composable
fun Chip() = ChipDefaults.toString()

private object SliderDefaults

@Composable
fun Slider(x: Int = 1) {
    Text("$SliderDefaults")
}

private object SwitchDefaults

@Composable
fun Switch() {
    foo(SwitchDefaults = 1)
}

protected object TabDefaults

@Composable
internal fun Tab() {
    TabDefaults
}

private class IconDefaults

@Composable
protected fun Icon() {
    IconDefaults()
}

internal object PublicMatchDefaults

@Composable
internal fun PublicMatch() {
    PublicMatchDefaults
}

object Defaults

private object NoComposableDefaults

fun NoComposable() {
    NoComposableDefaults
}

private object UnusedDefaults

@Composable
fun Unused() {}

private object TwoDefaults

@Composable
private fun Two() { TwoDefaults }

@Composable
fun Two(x: Any = TwoDefaults) {}

class Outer {
    private companion object OuterThingDefaults

    @Composable
    fun OuterThing() { OuterThingDefaults }
}

fun local() {
    val o = object {}
    class LocalDefaults

    @Composable
    fun Local() { LocalDefaults() }
}

private object TypeOnlyDefaults

@Composable
fun TypeOnly(x: TypeOnlyDefaults? = null) {}

private object BodyTypeDefaults

@Composable
fun BodyType() {
    val x: BodyTypeDefaults? = null
}

private enum class EnumHolder { ThingDefaults }

@Composable
fun Thing() { ThingDefaults }
