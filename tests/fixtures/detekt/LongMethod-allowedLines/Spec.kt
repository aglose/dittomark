package fixtures.longmethod

fun longMethod() { // 6 lines
    println()
    println()
    println()
    println()

    fun nestedLongMethod() { // 6 lines
        println()
        println()
        println()
        println()
    }
}

fun methodOk() { // 3 lines
    println()
    fun localMethodOk() { // 4 lines
        println()
        println()
    }
}

fun methodWithParams(
    param1: String
) { // 4 lines
    println()
    println()
}

fun longMethodWithParams(
    param1: String
) { // 6 lines
    println()
    println()
    println()
    println()
}

fun longMethodCall(
    x1: Int,
    x2: Int,
    y1: Int,
    y2: Int
) { // 8 lines
    listOf(
        x1,
        y1,
        x2,
        y2
    )
}

fun longMethodParams2(
    param1: String
) { // 6 lines
    println()
    println()
    println()
    println()

    fun nestedLongMethod2(
        param1: String
    ) { // 6 lines
        println()
        println()
        println()
        println()
    }
}

fun longMethodParams3(
    param1: String
) { // 5 lines
    println()
    println()
    println()

    fun nestedLongMethod3(
        param1: String
    ) { // 6 lines
        println()
        println()
        println()
        println()
    }
}
