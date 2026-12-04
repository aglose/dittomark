// passes when a Composable is an abstract function but without default values

abstract class Bleh {
    @Composable
    abstract fun Something(modifier: Modifier)

    @Composable
    open fun Something(modifier: Modifier) {}
}
