package adv

@Composable fun Custom(a: Int = 1, m: MyModifier = MyModifier, b: Int) {}
@Composable fun TrailingFn(a: Int = 1, b: Int, f: Fn) {}
@Composable fun TrailingGn(a: Int = 1, b: Int, f: Gn?) {}
@Composable fun LenientFn(f: Fn = {}, b: Int) {}
@Composable fun NotLenientSlot(f: Slot = {}, b: Int) {}
@Composable fun NotLenientComposableFn(f: @Composable Fn = {}, b: Int) {}
@Composable fun Ordered(b: Int, m: MyModifier = MyModifier, a: Int = 1, f: Fn) {}
