package adv

@Composable fun T1(content: Slot, x: Int) {}
@Composable fun T2(content: Slot?, x: Int) {}
@Composable fun T3(content: @Composable Fn, x: Int) {}
@Composable fun T4(content: Fn, x: Int) {}
@Composable fun T5(content: @Composable Fn?, x: Int) {}
