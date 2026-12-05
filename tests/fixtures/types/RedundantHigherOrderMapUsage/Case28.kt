package c28

fun List<Int>.test() {
    map { it }
    this.map { it }
    this@test.map { it }
    with(this) { map { it } }
    run { map { x -> x } }
}
