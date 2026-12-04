package p

enum class E {
    @Preview annotation A,
    @MyPreview annotation PreviewB,
    C,
}

@Preview
annotation class Bad

@Preview annotation class PreviewOk

@Preview
@Composable
fun TopPublic() {}

object Holder {
    @Preview
    @Composable
    fun InObject() {}

    val lit = object {
        @Preview
        @Composable
        fun InLiteral() {}
    }

    init {
        val lit2 = object {
            @Preview @Composable fun InInitLiteral() {}
        }
    }
}

class K {
    companion object {
        @Preview @Composable fun InCompanion() {}
    }
    @Preview @Composable protected fun Prot() {}
    @Preview @Composable internal fun Inter() {}
    @Preview @Composable public fun Pub() {}
    @Preview @Composable private fun Priv() {}
    inner class In {
        @Preview @Composable fun InInner() {}
    }
}

enum class En {
    X {
        @Preview @Composable fun InEntry() {}
    };
    @Preview @Composable fun InEnumBody() {}
}

interface I {
    @Preview @Composable fun InInterface()
}

fun outer() {
    @Preview @Composable fun Local() {}
    class LocalC {
        @Preview @Composable fun InLocalClass() {}
    }
    val o = object {
        @Preview @Composable fun InLocalLiteral() {}
    }
    run {
        @Preview @Composable fun InLambda() {}
    }
}

val anon = @Preview @Composable fun() {}
val anon2 = @Preview @Composable private fun() {}

val prop: Int
    get() {
        @Preview @Composable fun InGetter() {}
        return 1
    }

fun defaults(x: Any = object { @Preview @Composable fun InDefault() {} }) {}

class Ctor @Preview @Composable constructor() {
    @Preview @Composable constructor(x: Int) : this()
    @Preview @Composable private constructor(x: String) : this()
}

class CtorPrivate @Preview @Composable private constructor()

/** doc */
@Preview @Composable
fun `backticked name`() {}

@Preview @Composable
fun `WithPreview`() {}

@PreviewWrapper @Preview @Composable fun Wrapped() {}

@androidx.compose.ui.tooling.preview.Preview @Composable fun Qualified() {}

@Preview @androidx.compose.runtime.Composable fun QualComposable() {}

@[Preview Composable] fun Grouped() {}

