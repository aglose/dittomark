package adv

@Composable fun L1(a: Fn, b: Gn?, c: Hn) { LaunchedEffect(Unit) { a(); b(); c() } }
