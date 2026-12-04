package adv

@Composable fun DenyText(): Int { Text("a"); return 1 }
@Composable fun DenyTextModifier(): Int { Text("a", modifier = Modifier); return 1 }
@Composable fun CustomFoo(): Int { Foo(); return 1 }
@Composable fun CustomBar(): Int { Bar(); return 1 }
@Composable fun CustomBaz(): Int { Baz(); return 1 }
@Composable fun CustomQux(): Int { Qux(); return 1 }
@Composable fun StillBox(): Int { Box(); return 1 }
