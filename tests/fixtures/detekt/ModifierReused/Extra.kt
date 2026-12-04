package extra

@Composable
fun TwoParams(modifier: Modifier = Modifier, other: Modifier = Modifier) {
    Column(modifier.then(other)) {
        Text("a", modifier, other)
        Text("b", other)
    }
}

@Composable
fun Template(modifier: Modifier = Modifier) {
    val label = "$modifier"
    Column(modifier) {
        Text("a", label)
    }
}

@Composable
fun Aliases(modifier: Modifier = Modifier) {
    Column {
        val inner = modifier.padding(1.dp)
        Text("a", inner)
        Items { modifier ->
            val shadowedAlias = modifier
            Text("b", shadowedAlias)
        }
        Text("c", modifier)
    }
}

@Composable
fun Branches(modifier: Modifier = Modifier) {
    if (x) {
        Text("a", modifier)
    } else {
        Text("b", modifier)
    }
    when (y) {
        1 -> Text("c", modifier)
        else -> Box(modifier) { Text("d", modifier) }
    }
}

@Composable
fun Sequential(modifier: Modifier = Modifier) {
    Text("a", modifier)
    if (x) Text("b", modifier)
    foo(modifier)
    Text("c", modifier)
}

@Composable
fun LowercaseHit(modifier: Modifier = Modifier) {
    foo(modifier)
    Text("a", modifier)
}

@Composable
fun EarlyReturn(modifier: Modifier = Modifier) {
    if (x) {
        Text("a", modifier = modifier)
        return
    }
    Text("b", modifier = modifier)
}

@Composable
fun NoEmission(modifier: Modifier = Modifier) {
    Foo(modifier)
    Foo(modifier)
}

@Composable
fun DialogOnly(modifier: Modifier = Modifier) {
    Dialog {
        Foo(modifier)
        Foo(modifier)
    }
}

@Composable
fun GlanceParam(modifier: GlanceModifier = GlanceModifier) {
    Column(modifier) {
        Text("a", modifier)
    }
}

@Composable
fun ThenUse(modifier: Modifier = Modifier) {
    Column(Modifier.then(modifier)) {
        Text("a", GlanceModifier.padding(1.dp).then(modifier))
        Text("b", other.then(modifier))
    }
}

@Composable
fun Nested(modifier: Modifier = Modifier) {
    Column(modifier) {
        Row {
            Box(modifier) {
                Text("a", modifier)
            }
        }
    }
}
