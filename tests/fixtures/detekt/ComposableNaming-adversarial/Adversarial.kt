package adv

class lowerClass {
    /** KDoc on the constructor. */
    @Composable
    constructor(x: Int) {
    }

    // a plain comment
    @Composable constructor(x: String) {
    }

    @Composable constructor(x: Long) : this(1)
}

class UpperClass @Composable constructor() {
    @Composable constructor(x: Int) : this() {}
}

class lowerPrimary /** doc */ @Composable constructor() {
}

val anon = /** doc */ @Composable fun(): Int { return 1 }

val anon2 = @Composable fun() {}

fun host() {
    listOf(1).forEach(
        // comment before
        @Composable fun(x: Int) {}
    )

    @Composable
    fun localLower() {
    }

    @Composable
    fun LocalUpperReturning(): Int {
        return 1
    }

    val o = object {
        @Composable
        fun inObjectLiteral() {}
    }
}

interface Api {
    @Composable
    fun abstractLower()

    @Composable
    fun AbstractReturning(): String
}

@Composable
fun `backticked lower`() {}

@Composable
fun `Backticked Upper`(): Int {
    return 1
}

@Composable
fun ÉtéReturning(): Int {
    return 1
}

@Composable
fun éte() {}

@Composable
fun _underscore() {}

@Composable
fun ǅigraph(): Int {
    return 1
}

@Composable
fun UnitNullable(): Unit? {
    return null
}

@Composable
fun QualifiedUnit(): kotlin.Unit {
}

@Composable
fun Generic(): List<Int> {
    return emptyList()
}

@Composable
fun SomePresenter(): Int {
    return 1
}

@Composable
fun SomePresenterX(): Int {
    return 1
}

@Composable
suspend fun lowerSuspend() {}

@Composable
inline fun <reified T> lowerInline() {}

@Suppress("ComposableNaming")
@Composable
fun suppressed() {}

@Suppress("Compose:ComposableNaming")
@Composable
fun suppressedRuleSet() {}

@Suppress("detekt:ComposableNaming")
@Composable
fun suppressedDetekt() {}

val suppressedExpr = @Suppress("ComposableNaming") object {
    @Composable
    fun inSuppressedObject() {}
}

class Holder {
    @Composable
    operator fun invoke() {}

    @Composable
    override fun toString(): String {
        return ""
    }

    @Composable
    fun String.withReceiver() {}

    @Composable
    fun Modifier?.nullableReceiver() {}
}

@Composable
fun lowerExpression() = Unit

@[Composable]
fun groupedLower() {}

@Composable()
fun parenthesizedAnnotation() {}

@androidx.compose.runtime.Composable
fun qualifiedAnnotation() {}

@get:Composable
val prop: Int get() = 1

context(scope: Foo)
@Composable
fun withContext() {}

enum class E {
    A {
        @Composable
        fun inEnumEntry() {}
    }
}
