package repro

fun l1() {
    Column {
        Row {
            AtlasRoundButton(
                Icons.Filled.ChevronLeft,
                stringResource(Res.string.atlas_day_previous),
                { onDay(day - 1) },
                Modifier.testTag("atlas_day_previous"),
                enabled =
                    day > history.firstDay,
            )
        }
    }
}

fun l2() {
    Column {
        Row {
            Button(
                onClick = { onEarlier?.invoke() },
                modifier = Modifier.testTag("trips_earlier").padding(horizontal = 12.dp),
                enabled =
                    onEarlier != null,
            ) {
                Text("Earlier")
            }
        }
    }
}

fun l3() {
    runCatching { uriHandler.openUri("https://www.example.com/maps/search/?api=1&query=$latitude,$longitude&zoom=17&more=1") }
}
