package cases

annotation class Ignored

@Ignored
@Suppress("ARule")
class A

@Ignored
class B {
    @Suppress("ARule")
    fun f() = Unit
}

fun skipped() {
    @Suppress("ARule")
    val x = 1
}

fun kept() {
    @Suppress("ARule")
    val x = 1
}

@Suppress("ForbiddenSuppress")
class C {
    @Suppress("ARule")
    fun f() = Unit
}

@Suppress("all")
fun all() {
    @Suppress("ARule")
    val y = 1
}
