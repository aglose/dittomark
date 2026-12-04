package a

val anonymous = @Composable fun(a: String = "", b: Int) {}

val annotatedTwice = @Other @Composable fun(a: String = "", b: Int) {}

val notComposable = @Other fun(a: String = "", b: Int) {}
