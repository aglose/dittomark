package p

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun Alias(modifier: Modifier = Modifier) {
    val `m2` = modifier.padding(1.dp)
    val m3 = `m2`
    val m4 = m2
    Column(modifier = Modifier) {
        Text("a", modifier = m3)
        Text("b", modifier = m4)
        Text("c", modifier = `m2`)
    }
}

@Composable
fun AliasInLambda(modifier: Modifier = Modifier) {
    Column {
        val inner = modifier.fillMaxWidth()
        Row(inner) {
            Text("x", inner)
        }
    }
}

@Composable
fun ShadowLambda(modifier: Modifier = Modifier) {
    Box(modifier) {
        Scoped { modifier ->
            Text("x", modifier = modifier)
            Text("y", modifier = modifier)
        }
        Scoped { (modifier, _) ->
            Text("x", modifier = modifier)
        }
    }
}

@Composable
fun LocalFunShadow(modifier: Modifier = Modifier) {
    Box(modifier) {
        @Composable
        fun Inner(modifier: Modifier) {
            Text("x", modifier = modifier)
        }
    }
}

@Composable
fun ThenChains(modifier: Modifier = Modifier) {
    Column(Modifier) {
        Text("a", Modifier.padding(1.dp).then(modifier))
        Text("b", Modifier.then((modifier.fillMaxWidth())))
        Text("c", GlanceModifier.then(modifier))
        Text("d", (modifier))
        Text("e", modifier = (modifier).padding(2.dp))
    }
}

@Composable
fun Template(modifier: Modifier = Modifier) {
    val s = "$modifier"
    val t = "${modifier}"
    Column(Modifier) {
        Text(s, modifier = Modifier)
        Text(t, modifier = t)
        Text(s, modifier = s)
    }
}

@Composable
fun Clickable(modifier: Modifier = Modifier) {
    Box(modifier.clickable { }.clip(CircleShape))
    Box(Modifier.selectable(true) {}.background(Color.Red, RoundedCornerShape(4.dp)))
    Box(Modifier.toggleable(true) {}.border(1.dp, Color.Red, shape = x))
    Box(Modifier.combinedClickable {}.shadow(1.dp, shape))
    Box(Modifier.combinedClickable {}.shadow(0.dp, shape))
    Box(Modifier.combinedClickable {}.shadow(elevation = 0.dp, shape = CircleShape, clip = true))
    Box(Modifier.combinedClickable {}.shadow(1.dp, shape, false))
    Box(Modifier.combinedClickable {}.shadow(1.dp, shape, `clip` = false))
    Box(Modifier.clickable {}.then(if (x) Modifier.clip(CircleShape).padding(1.dp) else Modifier))
    Box(Modifier.clickable {}.then(if (x) clip(CircleShape) else Modifier))
    Box(Modifier.clickable {}.then(if (x) { Modifier.clip(CircleShape) } else Modifier))
    Box(Modifier.clickable {}.then((if (x) Modifier.clip(CircleShape) else Modifier)))
    Box(Modifier.clickable {}.background(color, if (x) CircleShape else RectangleShape))
    Box(Modifier.clickable {}.background(color, MaterialTheme.shapes.small))
    Box(Modifier.clickable {}.background(color, shapes[0]))
    Box(Modifier.clickable {}.background(color, LocalShapes.current.x))
    Box(Modifier.clickable {}.background(color, shape = (CircleShape)))
    Box(Modifier.clickable {}.background(brush) { CircleShape })
    Box(Modifier.clickable {}.border(BorderStroke(1.dp, c), CutCornerShape(2)))
    Box(Modifier.triStateToggleable {}.clip(x).clickable {}.clip(y))
    Box((Modifier.clickable {}.clip(x)))
    Box(modifier = GlanceModifier.clickable {}.clip(x))
    Box(m = CustomModifier.clickable {}.clip(x))
    box(Modifier.clickable {}.clip(x))
    Box { Modifier.clickable {}.clip(x) }
    Box(Modifier?.clickable {}.clip(x))
    Box(Modifier.clickable {}?.clip(x))
}

@Composable
fun ReuseBranches(modifier: Modifier = Modifier) {
    if (x) {
        Text("a", modifier)
    } else {
        Text("b", modifier)
    }
    when {
        a -> Text("a", modifier)
        else -> { Text("b", modifier); Icon(modifier) }
    }
    try { Text("t", modifier) } catch (e: Exception) { Text("c", modifier) }
}

@Composable
fun ReuseEarlyReturn(modifier: Modifier = Modifier) {
    if (x) {
        Text("a", modifier)
        return
    }
    Text("b", modifier)
}

@Composable
fun ReuseNotUpper(modifier: Modifier = Modifier) {
    Column {
        text(modifier)
        Text("b", modifier)
    }
}

@Composable
fun ReuseDefault(modifier: Modifier = Modifier, x: Unit = Text("a", modifier)) {
    Text("b", modifier)
}

@Composable
fun TwoModifiers(modifier: Modifier = Modifier, other: Modifier = Modifier) {
    Column(modifier) {
        Text("a", other)
        Text("b", other)
        Text("c", modifier = modifier, other = other)
    }
}

@Composable
fun NotRootDenied(modifier: Modifier = Modifier) {
    Column {
        Dialog {
            Text("x", modifier)
        }
        AlertDialog(text = { Text("y", modifier) })
        Surface(onClick = { Text("z", modifier) })
    }
}

class C {
    @Composable
    constructor(modifier: Modifier = Modifier) {
        Column {
            Text("a", modifier)
            Text("b", modifier)
        }
    }
}
