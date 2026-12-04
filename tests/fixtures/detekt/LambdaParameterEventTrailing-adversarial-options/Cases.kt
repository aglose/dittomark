package adv

@Composable fun CustomMod(modifier: MyModifier = MyModifier, onClick: () -> Unit) { Box() }
@Composable fun DeniedText(modifier: Modifier = Modifier, onClick: () -> Unit) { Text("a") }
@Composable fun DeniedTextWithModifier(modifier: Modifier = Modifier, onClick: () -> Unit) { Text("a", modifier = modifier) }
@Composable fun InsideDenied(modifier: Modifier = Modifier, onClick: () -> Unit) { Text { Box() } }
@Composable fun Glance(modifier: GlanceModifier = GlanceModifier, onClick: () -> Unit) { Box() }
