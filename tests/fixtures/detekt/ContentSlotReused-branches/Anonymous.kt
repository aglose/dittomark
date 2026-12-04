val a = @Composable fun(content: @Composable () -> Unit) { content(); content() }
fun f() {
    @Composable fun(content: @Composable () -> Unit) { content(); content() }
    foo(@Composable fun(content: @Composable () -> Unit) { content(); content() })
}
