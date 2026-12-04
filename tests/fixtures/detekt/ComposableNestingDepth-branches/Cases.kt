package a

@Composable
fun ExpressionBody() = Column {
    Box {
        Text("a")
    }
}

@Composable
fun ExpressionBodyShallow() = Column {
    Text("a")
}

@Composable
fun BlockDeep() {
    Column {
        Box {
            Card {
                Text("a")
            }
        }
    }
}

@Composable
fun DenylistedMiddle() {
    Column {
        Row {
            Box {
                Text("a")
            }
        }
    }
}

@Composable
fun CustomEmitter() {
    Potato {
        Potato {
            Potato {
                Spacer()
            }
        }
    }
}

@Composable
fun ModifierArgument() {
    Custom(modifier = Modifier) {
        Other(Modifier.size(1.dp)) {
            Third(Modifier) {
                Text("x")
            }
        }
    }
}

@Composable
fun LocalFunctionsIgnored() {
    Column {
        fun local() {
            Box { Box { Box { Text("a") } } }
        }
        val o = object {
            fun f() { Box { Box { Box { Text("a") } } } }
        }
    }
}

@Composable
fun LambdasAndConditionals(show: Boolean) {
    Column {
        if (show) {
            items.forEach {
                Box {
                    Card {
                        Text("a")
                    }
                }
            }
        }
    }
}

@Composable
fun DialogDoesNotCount() {
    Dialog {
        Box {
            Card {
                Text("a")
            }
        }
    }
}

@Composable
fun NoBody()

fun NotComposable() {
    Column { Box { Card { Text("a") } } }
}

@Composable
fun ParameterDefault(content: @Composable () -> Unit = { Column { Box { Card { Text("a") } } } }) {
    Text("x")
}
