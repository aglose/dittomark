package adv2

typealias A1 = @Composable (() -> Unit)?
typealias A2 = (@Composable () -> Unit)?
typealias A3 = @Composable () -> Int
typealias A4 = @Foo (@Composable () -> Unit)
typealias A5 = A6
typealias A6 = @Composable () -> Unit

@Composable fun U1(content: A1, x: Int) {}
@Composable fun U2(content: A2, x: Int) {}
@Composable fun U3(content: A3, x: Int) {}
@Composable fun U4(content: A4, x: Int) {}
@Composable fun U5(content: A5, x: Int) {}
@Composable fun U6(content: A6, x: Int) {}
@Composable fun U7(@Suppress("ContentTrailingLambda") content: A6, x: Int) {}

class Outer {
    typealias Nested = @Composable () -> Unit
}

typealias UsesNested = Nested

@Composable fun U8(content: UsesNested, x: Int) {}
@Composable fun U9(content: Nested, x: Int) {}
