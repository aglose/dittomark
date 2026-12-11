package p

class AnnA {
    val a = 1

    // comment about b
    @Suppress("X")
    var b = 2
}

fun annLocal() {
    val a = 1

    // comment about b
    @Suppress("X")
    var b = 2
    println(a + b)
}

fun annTwoComments() {
    val a = 1

    // first
    // second
    @Suppress("X")
    var b = 2
    println(a + b)
}

fun annLocalFun() {
    fun inner() = 1

    // comment
    @Suppress("X")
    fun inner2() = 2
    println(inner() + inner2())
}

fun annNested(list: List<Int>) {
    list.forEach { item ->
        val rows = mutableListOf<List<Int>>()

        // currentRow is reassigned when a new row is started
        @Suppress("DoubleMutabilityForCollection")
        var currentRow = mutableListOf<Int>()
        currentRow.add(item)
        rows.add(currentRow)
    }
}

fun annKdoc() {
    val a = 1

    /** doc of b */
    @Suppress("X")
    var b = 2
    println(a + b)
}

fun annBlankAlready() {
    val a = 1

    // comment about b
    @Suppress("X")
    var b = 2
    println(a + b)
}
