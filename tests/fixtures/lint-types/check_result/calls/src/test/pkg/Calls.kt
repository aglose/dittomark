package test.pkg

import androidx.annotation.CheckResult

class Api {
    @CheckResult
    fun compute(): Int = 1

    @CheckResult(suggest = "#other")
    fun suggested(): Int = 2

    fun plain(): Int = 3

    @CheckResult
    fun unit() {
    }

    @CheckResult
    suspend fun later(): Int = 4

    @CheckResult
    suspend fun laterUnit() {
    }

    @CheckResult
    fun checkSomePermission(): Boolean = true

    @CheckResult
    fun <T> generic(t: T): T = t

    @CheckResult
    fun nothing(): Nothing = throw IllegalStateException()

    @CheckResult
    fun maybe(): Int? = null

    fun self() {
        compute()
        this.compute()
        plain()
    }

    companion object {
        @CheckResult
        fun make(): Api = Api()

        @JvmStatic
        @CheckResult
        fun makeStatic(): Api = Api()
    }
}

object Single {
    @CheckResult
    fun value(): Int = 5
}

@CheckResult
fun top(): String = "x"

@CheckResult
fun String.ext(): String = this

@CheckResult
fun withArgs(a: Int, b: String = "b", vararg c: Int): Int = a

fun statements(api: Api) {
    api.compute()
    api.suggested()
    api.plain()
    api.unit()
    api.checkSomePermission()
    api.generic(1)
    api.generic(Unit)
    api.maybe()
    top()
    "a".ext()
    withArgs(1)
    withArgs(1, "c", 2, 3)
    withArgs(b = "c", a = 2)
    Api.make()
    Api.makeStatic()
    Api.Companion.make()
    Single.value()
    test.pkg.top()
    (api.compute())
    api?.compute()
    api!!.compute()
}

fun used(api: Api): Int {
    val x = api.compute()
    var y: Int
    y = api.compute()
    y += api.compute()
    println(api.compute())
    if (api.compute() > 1) {
        y = 2
    }
    api.compute().toString()
    api.compute() + 1
    -api.compute()
    api.compute() as Number
    api.compute() is Int
    api.maybe() ?: 0
    api.maybe()!!
    api.compute().let { }
    val s = "${api.compute()}"
    val l = listOf(api.compute())
    l[api.compute()]
    when (api.compute()) {
        1 -> y = 3
    }
    while (api.compute() > y) {
        y++
    }
    for (i in 0..api.compute()) {
    }
    return api.compute() + x
}

fun control(api: Api, flag: Boolean) {
    if (flag) api.compute() else api.plain()
    if (flag) {
        api.compute()
    } else {
        api.compute()
        api.plain()
    }
    val v = if (flag) api.compute() else 0
    val w = if (flag) {
        api.compute()
        api.compute()
    } else {
        0
    }
    when (flag) {
        true -> api.compute()
        else -> {
            api.compute()
        }
    }
    val z = when (flag) {
        true -> api.compute()
        else -> {
            api.compute()
            1
        }
    }
    try {
        api.compute()
    } catch (e: Exception) {
        api.compute()
    } finally {
        api.compute()
    }
    val t = try {
        api.compute()
    } catch (e: Exception) {
        0
    }
    for (i in 0..1) api.compute()
    for (i in 0..1) {
        api.compute()
    }
    while (flag) api.compute()
    do {
        api.compute()
    } while (flag)
    println(v + w + z + t)
}

fun expressionBody(api: Api) = api.compute()

fun expressionBodyUnit(api: Api): Unit = run { api.compute() }

fun blockReturn(api: Api): Int {
    return api.compute()
}

fun lastStatement(api: Api) {
    api.compute()
}

fun ifLast(api: Api, flag: Boolean) {
    if (flag) api.compute()
}

val property = Api().compute()

val getter: Int
    get() = Api().compute()

val getterBlock: Int
    get() {
        Api().compute()
        return 1
    }

class Init(api: Api) {
    val field = api.compute()

    init {
        api.compute()
    }

    constructor(api: Api, other: Int) : this(api) {
        api.compute()
    }
}

suspend fun coroutines(api: Api) {
    api.later()
    api.laterUnit()
    val x = api.later()
}

fun labeled(api: Api) {
    listOf(1).forEach loop@{
        api.compute()
        return@loop
    }
}

@Suppress("CheckResult")
fun suppressed(api: Api) {
    api.compute()
}

fun suppressedInside(api: Api) {
    @Suppress("CheckResult")
    api.compute()
    //noinspection CheckResult
    api.compute()
    api.compute() // not suppressed
}
