package extra

@Composable
fun Basic(modifier: Modifier = Modifier) {
    Column {
        Text("a", modifier)
        Text("b", modifier = modifier.padding(1.dp))
        Text("c", (modifier))
    }
}

@Composable
fun NotNamedModifier(other: Modifier = Modifier) {
    Column {
        Text("a", other)
    }
}

@Composable
fun SecondIsMain(first: Modifier = Modifier, modifier: Modifier = Modifier) {
    Column {
        Text("a", modifier)
        Text("a", first)
    }
}

@Composable
fun Aliases(modifier: Modifier = Modifier) {
    val alias = modifier.padding(1.dp)
    val template = "$modifier"
    val other = if (x) modifier else Modifier
    Column {
        Text("a", alias)
        Text("b", template)
        Text("c", other)
        val inner = modifier
        Row { Text("d", inner) }
    }
}

@Composable
fun Shadowing(modifier: Modifier = Modifier) {
    Column {
        Items { modifier ->
            Text("a", modifier)
        }
        Items { (modifier, b) ->
            Text("b", modifier)
        }
        Items { modifier ->
            Text("c", modifier, modifier.then(Modifier))
        }
        Items { m ->
            Text("d", m)
        }
    }
}

@Composable
fun FirstUnshadowed(modifier: Modifier = Modifier, other: Modifier = Modifier) {
    val alias = modifier
    Column {
        Items { alias ->
            Text("a", alias, modifier)
        }
    }
}

@Composable
fun Denylist(modifier: Modifier = Modifier) {
    Box(Modifier) {
        Dialog {
            Text("a", modifier)
        }
        Apple {
            Text("b", modifier)
        }
        Popup {
            Box(Modifier) { Text("c", modifier) }
        }
    }
}

@Composable
fun CustomEmitters(modifier: Modifier = Modifier) {
    Potato {
        Text("a", modifier)
    }
    Wrapper(modifier = Modifier) {
        Text("b", modifier)
    }
    Wrapper(Modifier.padding(1.dp)) {
        Text("c", modifier)
    }
    Wrapper(something) {
        Text("d", modifier)
    }
}

@Composable
fun ThenChains(modifier: Modifier = Modifier) {
    Column {
        Text("a", Modifier.then(modifier))
        Text("b", Modifier.padding(1.dp).then(modifier.padding(2.dp)))
        Text("c", other.then(modifier))
        Text("d", GlanceModifier.then(modifier))
    }
}

@Composable
fun LocalFunctions(modifier: Modifier = Modifier) {
    Column {
        @Composable
        fun Inner(modifier: Modifier) {
            Text("a", modifier)
        }
        fun helper() = Text("b", modifier)
    }
}

@Composable
fun Lowercase(modifier: Modifier = Modifier) {
    Column {
        text("a", modifier)
    }
}

@Composable
fun ExpressionBody(modifier: Modifier = Modifier) = Column { Text("a", modifier) }
