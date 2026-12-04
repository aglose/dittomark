package adv

@Composable fun One() { Text("a") }
@Composable fun Two() { Column { Text("a") } }
@Composable fun Expression() = Text("a")
@Composable fun ExpressionTwo() = Column { Text("a") }
@Composable fun ExpressionNone() = foo { Text("a") }
