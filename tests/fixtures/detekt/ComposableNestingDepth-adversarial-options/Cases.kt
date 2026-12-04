package adv

@Composable fun One() { Text("a") }
@Composable fun None() { foo() }
@Composable fun DeniedBox() { Box() }
@Composable fun CustomOne() { Custom() }
@Composable fun Expression() = Text("a")
