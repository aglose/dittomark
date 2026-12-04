package adv

@Composable
fun InAnonymousFunction() {
    Column {
        Row {
            items.forEach(fun(x: Int) {
                Box {
                    Card {
                        Text("a")
                    }
                }
            })
        }
    }
}

@Composable
fun InObjectLiteral() {
    Column {
        Row {
            val o = object : Foo {
                override fun x() {
                    Box { Card { Text("a") } }
                }
            }
        }
    }
}

@Composable
fun InLocalClass() {
    Column {
        class Local {
            fun x() = Box { Row { Card { Text("a") } } }
        }
    }
}

@Composable
fun ParenthesizedBody() = (Column {
    Row {
        Box {
            Card {
                Text("a")
            }
        }
    }
})

@Composable
fun AnnotatedBody() = @Suppress("x") Column {
    Row {
        Box {
            Card {
                Text("a")
            }
        }
    }
}

@Composable
fun ParenthesizedBodyShallow() = (Column {
    Row {
        Box {
            Text("a")
        }
    }
})

@Composable
fun QualifiedBody() = Modifier.let {
    Column {
        Row {
            Box {
                Text("a")
            }
        }
    }
}

@Composable
fun DotQualifiedCalls() {
    Column {
        foo.Row {
            bar.Box {
                baz.Card {
                    Text("a")
                }
            }
        }
    }
}

@Composable
fun InDefaultValue(
    content: @Composable () -> Unit = {
        Column { Row { Box { Card { Text("a") } } } }
    },
) {}

@Composable
fun InIfAndWhen(x: Int) {
    Column {
        if (x > 0) {
            Row {
                when (x) {
                    1 -> Box { Card { Text("a") } }
                    else -> {}
                }
            }
        }
    }
}

@Composable
fun ModifierChainArgs() {
    Custom(Modifier.padding(1.dp)) {
        Other(Modifier) {
            Another(modifier = Modifier) {
                Last(Modifier.size(1.dp))
            }
        }
    }
}

@Composable
fun BacktickedModifierArg() {
    Custom(`modifier` = Modifier) {
        Other(`modifier` = Modifier) {
            Another(`modifier` = Modifier) {
                Last(`modifier` = Modifier)
            }
        }
    }
}

@Composable
fun LambdaArgModifier() {
    Custom({ Modifier.x() }) {
        Other(content = { Text("a") }) {
            Another {
                Last(Modifier.size(1.dp))
            }
        }
    }
}

@Composable
fun DialogInside() {
    Column {
        Dialog {
            Row {
                Box {
                    Card {
                        Text("a")
                    }
                }
            }
        }
    }
}

class Screen {
    @Composable
    constructor() {
        Column { Row { Box { Card { Text("a") } } } }
    }
}

val anonymous = @Composable fun() {
    Column { Row { Box { Card { Text("a") } } } }
}

@Composable
fun GenericCalls() {
    Column<Int> {
        Row<Int> {
            Box<Int> {
                Card<Int> {
                    Text("a")
                }
            }
        }
    }
}

@Composable
fun StringTemplate() {
    Column {
        Row {
            Box {
                Text("${Card { Text("b") }}")
            }
        }
    }
}
