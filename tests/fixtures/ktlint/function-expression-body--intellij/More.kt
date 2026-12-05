package cases

val anon = fun(): Int { return 1 }

val anon2 = fun() {
    throw Exception()
}

fun outer() {
    fun inner(): Int {
        return /* inside */ 2
    }
    listOf(1).forEach {
        fun deeper(): String {
            return "d"
        }
    }
}

fun lambdas(): Int {
    return listOf(1).map { return@map it }.size
}

fun objects(): Any {
    return object {
        fun x(): Int {
            return 1
        }
    }
}

fun kdoc(): Int {
    /** doc */
    return 1
}

fun thrown() {
    throw Exception();
}

fun empty() {}

fun twoSemis(): Int {
    ;return 1
}

interface I {
    fun d(): Int {
        return 3
    }
}

fun throwTyped(): Unit {
    throw Exception() // why
}

fun multiline(): Int {
    return 1 +
        2
}
