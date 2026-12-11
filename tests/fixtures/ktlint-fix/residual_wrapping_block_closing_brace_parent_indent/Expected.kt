package repro

fun m1() {
    val inWeeks = if (rule.weeks.isEmpty()) {
        days
    } else {
        val weeks = rule.weeks.map {
            stringResource(WEEKS[it] ?: Res.string.parking_rules_week_last)
        }.joinToString(stringResource(Res.string.parking_rules_weeks_separator))
        stringResource(Res.string.parking_rules_days_in_weeks, weeks, days)
    }
}

fun m2() {
    if (ready) {
        val labels = items.filter {
            it.visible
        }.map { label -> "${label.name}: ${label.value} (${label.unit}) from ${label.source}" }.joinToString(", ")
        println(labels)
    }
}
