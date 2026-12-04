package extra

@Composable
fun NamedShape(modifier: Modifier = Modifier) {
    Box(Modifier.clickable { }.background(color = Red, shape = lowercase))
    Box(Modifier.clickable { }.border(width = 1.dp, `shape` = lowercase))
    Box(Modifier.clickable { }.background(Red))
    Box(Modifier.clickable { }.background(Red, CircleShape))
    Box(Modifier.clickable { }.background(Red, RoundedCornerShape(4.dp)))
    Box(Modifier.clickable { }.background(Red, MaterialTheme.shapes.small))
    Box(Modifier.clickable { }.background(Red, AppTheme.Shapes.small))
    Box(Modifier.clickable { }.background(Red, if (x) CircleShape else other))
    Box(Modifier.clickable { }.background(Red, if (x) { CircleShape } else other))
    Box(Modifier.clickable { }.background(Red, shapes[0]))
    Box(Modifier.clickable { }.background(Red, (CircleShape)))
}

@Composable
fun Shadows(modifier: Modifier = Modifier) {
    Box(modifier.selectable { }.shadow(4.dp))
    Box(modifier.selectable { }.shadow(4.dp, shape))
    Box(modifier.selectable { }.shadow(4.dp, shape, false))
    Box(modifier.selectable { }.shadow(4.dp, shape, clip = false))
    Box(modifier.selectable { }.shadow(4.dp, shape, `clip` = false))
    Box(modifier.selectable { }.shadow(0.dp, shape))
    Box(modifier.selectable { }.shadow(elevation = 0.dp, shape = CircleShape))
    Box(modifier.selectable { }.shadow(shape = CircleShape, elevation = 0.dp))
    Box(modifier.selectable { }.shadow(shape = CircleShape, elevation = 2.dp))
    Box(modifier.selectable { }.shadow(4.dp, shape, ambientColor = Red))
    Box(modifier.selectable { }.shadow(4.dp, shape, clip = isClipped))
    Box(modifier.selectable { }.shadow(4.dp) { })
}

@Composable
fun Thens(modifier: Modifier = Modifier) {
    Box(Modifier.toggleable { }.then(if (x) Modifier.clip(CircleShape) else Modifier))
    Box(Modifier.toggleable { }.then(if (x) clip(CircleShape) else Modifier))
    Box(Modifier.toggleable { }.then(if (x) Modifier.clip(CircleShape).padding(1.dp) else Modifier))
    Box(Modifier.toggleable { }.then(if (x) { Modifier.clip(CircleShape) } else Modifier))
    Box(Modifier.toggleable { }.then(if (x) Modifier else Modifier.border(1.dp, Red, CircleShape)))
    Box(Modifier.toggleable { }.then(if (x) Modifier.padding(run { Modifier.clip(CircleShape) }) else Modifier))
    Box(Modifier.toggleable { }.then((if (x) Modifier.clip(CircleShape) else Modifier)))
    Box(Modifier.toggleable { }.then(other = if (x) Modifier.clip(CircleShape) else Modifier))
}

@Composable
fun Arguments(modifier: Modifier = Modifier, banana: BananaModifier) {
    Box((Modifier.combinedClickable { }.clip(CircleShape)))
    Box(banana.combinedClickable { }.clip(CircleShape))
    Box(GlanceModifier.combinedClickable { }.clip(CircleShape))
    Box(GlanceModifier.then(modifier).combinedClickable { }.clip(CircleShape))
    Box(other.then(modifier).combinedClickable { }.clip(CircleShape))
    Box(Modifier.triStateToggleable { }.padding(4.dp).clip(CircleShape).clickable { })
    box(Modifier.clickable { }.clip(CircleShape))
    Box(modifier = Modifier.clickable { }.clip(CircleShape))
    Box(Modifier?.clickable { }?.clip(CircleShape))
    val local = modifier.clickable { }.clip(CircleShape)
    Box(local.clip(CircleShape).clickable { }.clip(CircleShape))
    Row {
        Box(Modifier.clickable { }.clip(CircleShape))
    }
}

@Composable
fun Custom(banana: BananaModifier) {
    Box(banana.clickable { }.clip(CircleShape))
}

fun NotComposable(modifier: Modifier = Modifier) {
    Box(Modifier.clickable { }.clip(CircleShape))
}
