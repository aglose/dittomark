package p13

@Suppress("UNREACHABLE_CODE")
fun s1(): Int {
    return 1
    bar()
}

@Suppress("unreachable_code")
fun s2(): Int {
    return 1
    bar()
}

@Suppress("warnings")
fun s3(x: String): Int {
    x?.length
    x!!
    x ?: bar()
    return 1
    bar()
}

@Suppress("WARNINGS")
fun s4(x: String): Int {
    x?.length
    return 1
    bar()
}

@Suppress("USELESS_ELVIS")
fun s5(x: String): Int {
    x ?: bar()
    return 1
    bar()
}

@Suppress("UNNECESSARY_SAFE_CALL")
fun s6(x: String) {
    x?.length
    x!!
}

@Suppress("UNNECESSARY_NOT_NULL_ASSERTION")
fun s7(x: String) {
    x?.length
    x!!
}

fun s8(x: String): Int {
    @Suppress("USELESS_ELVIS")
    val y = x ?: bar()
    val z = @Suppress("USELESS_ELVIS") (x ?: bar())
    @Suppress("UNREACHABLE_CODE")
    run {
        return 1
        bar()
    }
    return 2
}

@Suppress("UnreachableCode")
fun s9(): Int {
    return 1
    bar()
}

class S10 {
    @Suppress("UNNECESSARY_SAFE_CALL")
    val p: Int? = "a"?.length

    @Suppress("UNREACHABLE_CODE")
    fun m(): Int {
        return 1
        bar()
    }

    val q: Int? = "a"?.length
}

@Suppress("UNREACHABLE_CODE", "UNNECESSARY_SAFE_CALL")
class S11 {
    fun m(x: String): Int {
        x?.length
        x!!
        return 1
        bar()
    }
}

fun s12(x: String?, y: String) {
    @Suppress("UNSAFE_CALL")
    x!!
    @Suppress("UNNECESSARY_NOT_NULL_ASSERTION")
    y!!
    @Suppress("UNNECESSARY_SAFE_CALL")
    y?.length
    y?.length
}

@Suppress("UNUSED_EXPRESSION", "kotlin:S1234")
fun s13(): Int {
    return 1
    bar()
}

@SuppressWarnings("UNREACHABLE_CODE")
fun s14(): Int {
    return 1
    bar()
}

@kotlin.Suppress("UNREACHABLE_CODE")
fun s15(): Int {
    return 1
    bar()
}

@Suppress(names = ["UNREACHABLE_CODE"])
fun s16(): Int {
    return 1
    bar()
}

@Suppress("Unreachable_Code")
fun s17(): Int {
    return 1
    bar()
}

fun s18(x: String, @Suppress("USELESS_ELVIS") d: Int = x.length ?: 1): Int {
    val f = @Suppress("UNREACHABLE_CODE") fun(): Int {
        return 1
        bar()
    }
    val g = {
        @Suppress("UNNECESSARY_SAFE_CALL")
        x?.length
    }
    return 1
}
