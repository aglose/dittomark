// passes when a Composable inside of an interface has modifiers but without default values

interface Bleh {
    @Composable
    fun Something(modifier: Modifier)
}
class BlehImpl : Bleh {
    @Composable
    override fun Something(modifier: Modifier) {}
}
@Composable
actual fun Something(modifier: Modifier) {}
