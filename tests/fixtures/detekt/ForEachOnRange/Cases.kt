package cases

fun ranges() {
    (1..10).forEach {
        println(it)
    }
    (1.rangeTo(10)).forEach {
        println(it)
    }
    (1..<10).forEach {
        println(it)
    }
    (1 until 10).forEach {
        println(it)
    }
    (1.until(10)).forEach {
        println(it)
    }
    ((1 until 10).reversed()).forEach {
        println(it)
    }
    (10 downTo 1).forEach {
        println(it)
    }
    (10.downTo(1)).forEach {
        println(it)
    }
    (10 downTo 1 step 2).forEach {
        println(it)
    }
    (10.downTo(1).step(2)).forEach {
        println(it)
    }
    (10.downTo(1).step(2).reversed()).forEach {
        println(it)
    }
    ((10 downTo 1 step 2).reversed()).forEach {
        println(it)
    }
    ((10 downTo 1 step 2).reversed() step 2).forEach {
        println(it)
    }
    (1..10).reversed().forEach {
        println(it)
    }
    (1..10).reversed().step(2).forEach {
        println(it)
    }
}

fun otherTypes() {
    (1L..10L).forEach {
        println(it)
    }
    (1U..10U).forEach {
        println(it)
    }
    ('0'..'9').forEach {
        println(it)
    }
}

fun otherMethod() {
    (1..10).isEmpty()
    (1..10).forEachIndexed { _, _ -> }
    (1..10).map { it }
}

fun onList() {
    listOf(1, 2, 3).forEach {
        println(it)
    }
    listOf(1, 2, 3).also { 1..10 }.forEach {
        println(it)
    }
}

fun shapes(range: IntRange, nullable: IntRange?) {
    range.forEach { println(it) }
    1.rangeTo(10).forEach { println(it) }
    1.rangeTo(10)?.forEach { println(it) }
    (1..10)?.forEach { println(it) }
    (((1..10))).forEach { println(it) }
    (1..10).forEach(::println)
    (1..10).forEach({ println(it) })
    (1..10).`forEach` { println(it) }
    nullable?.reversed()?.forEach { println(it) }
    (1..10)?.reversed().forEach { println(it) }
    (1..10).reversed()?.forEach { println(it) }
    (1..10).toList().filter { it > 2 }.forEach { println(it) }
    (1..10).first.rangeTo(3).forEach { println(it) }
    (0 until 10 step 2).reversed().forEach { println(it) }
    ((1..10) + (20..30)).forEach { println(it) }
    (listOf(1) + (20..30)).forEach { println(it) }
    (range step 2).forEach { println(it) }
    (range.step(2)).forEach { println(it) }
    (range as IntRange).forEach { println(it) }
    ((1..10) as IntRange).forEach { println(it) }
    (range ?: 1..10).forEach { println(it) }
    (1..10 ?: range).forEach { println(it) }
    (if (true) 1..10 else 2..3).forEach { println(it) }
    (label@ (1..10)).forEach { println(it) }
    (1..10).downTo.forEach { println(it) }
    (1..10).let { it }.forEach { println(it) }
    range.first.until(range.last).forEach { println(it) }
    1 .. 10
    forEach { println(it) }
}

fun forEach(block: (Int) -> Unit) {}

val IntRange.downTo: IntRange get() = this

class Holder(val range: IntRange) {
    fun run() {
        this.range.forEach { println(it) }
        (0..range.last).forEach { i ->
            (0 until i).forEach { j -> println(j) }
        }
    }
}
