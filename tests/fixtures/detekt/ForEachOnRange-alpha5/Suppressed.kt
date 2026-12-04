package suppressed

// detekt 2.0.0-alpha.5 has ForEachOnRange in the performance rule set.
@Suppress("performance")
fun bySet() {
    (1..10).forEach { println(it) }
}

@Suppress("performance:ForEachOnRange")
fun bySetAndId() {
    (1..10).forEach { println(it) }
}

@Suppress("standard-library")
fun byLaterSet() {
    (1..10).forEach { println(it) }
}

@Suppress("standard-library:ForEachOnRange")
fun byLaterSetAndId() {
    (1..10).forEach { println(it) }
}
