package extra

fun Modifier.direct(): Modifier = composed { this }

fun Modifier.block(): Modifier {
    return composed { this }
}

fun Modifier.labeled(): Modifier {
    run {
        return@run composed { this }
    }
    return composed { this }
}

fun Modifier.nested(): Modifier {
    if (true) return composed { this }
    return this
}

fun Modifier.parenthesized(): Modifier = (composed { this })

fun Modifier.qualified(): Modifier = composed { this }.then(Modifier)

fun GlanceModifier.glance(): GlanceModifier = composed { this }

@Composable
fun Modifier.composable(): Modifier = composed { this }

fun Modifier?.nullableReceiver(): Modifier = composed { Modifier }

fun androidx.compose.ui.Modifier.qualifiedReceiver(): Modifier = composed { this }

fun Other.notModifier(): Modifier = composed { Modifier }

fun Modifier.otherCall(): Modifier = composedOf { this }

val x = fun Modifier.() = composed { this }
