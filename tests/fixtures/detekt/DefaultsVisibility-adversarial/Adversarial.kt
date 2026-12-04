package adv

private internal object TwoDefaults

@Composable
fun Two(x: Int = TwoDefaults.x) {}

internal private object TwoBDefaults

@Composable
fun TwoB(x: Int = TwoBDefaults.x) {}

protected internal object ThreeDefaults

@Composable
fun Three(x: Int = ThreeDefaults.x) {}

enum class Entries {
    EntryDefaults;
}

@Composable
private fun Entry() {
    EntryDefaults
}

private object TemplateDefaults

@Composable
fun Template() {
    "$TemplateDefaults"
}

private object NamedArgDefaults

@Composable
fun NamedArg() {
    foo(NamedArgDefaults = 1)
}

private object AnnotationDefaults

@Composable
fun Annotation() {
    @AnnotationDefaults val x = 1
}

private object CallableRefDefaults

@Composable
fun CallableRef() {
    val x = ::CallableRefDefaults
}

private object LabelDefaults

@Composable
fun Label() {
    run LabelDefaults@{ return@LabelDefaults }
}

private object KDocRefDefaults

/** See [KDocRefDefaults]. */
@Composable
fun KDocRef() {
    /** [KDocRefDefaults] */
    val x = 1
}

private object TypeArgDefaults

@Composable
fun TypeArg() {
    foo<TypeArgDefaults>()
}

private object SuperDefaults

@Composable
fun Super() {
    val o = object : SuperDefaults() {}
}

private object ExpressionBodyDefaults

@Composable
fun ExpressionBody() = ExpressionBodyDefaults.x

private object BacktickDefaults

@Composable
fun Backtick() {
    `BacktickDefaults`.x
}

private object QualifiedDefaults

@Composable
fun Qualified() {
    adv.QualifiedDefaults.x
}

object LocalUserDefaults

fun host() {
    @Composable
    fun LocalUser() {
        LocalUserDefaults
    }
}

fun host2() {
    object LocalObjDefaults

    @Composable
    fun LocalObj() {
        LocalObjDefaults
    }
}

class Wrapper {
    private companion object CompanionDefaults

    @Composable
    fun Companion() {
        CompanionDefaults
    }
}

private class Ctor2Defaults

class Ctor2 @Composable constructor(x: Int = Ctor2Defaults.x) {
    @Composable
    constructor(y: String) : this(1) {
        Ctor2Defaults
    }
}

private object AnonDefaults

val anon = @Composable fun() {
    AnonDefaults
}

private object `Spaced Defaults`

@Composable
fun `Spaced `() {
    `Spaced Defaults`
}

private object SetterDefaults

@Composable
fun Setter() {
    SetterDefaults.x = 1
    SetterDefaults += 1
}

private object InLambdaDefaults

@Composable
fun InLambda() {
    run { InLambdaDefaults }
}

protected object ProtectedDefaults

@Composable
internal fun Protected() {
    ProtectedDefaults
}

private object PublicKeywordDefaults

@Composable
public fun PublicKeyword() {
    PublicKeywordDefaults
}

private object MultiDefaults

@Composable
private fun Multi() {
    MultiDefaults
}

@Composable
internal fun Multi(x: Int = MultiDefaults.x) {
}

@Composable
fun Multi(x: String) {
}

protected public object FourDefaults

@Composable
fun Four(x: Int = FourDefaults.x) {}

internal public object FiveDefaults

@Composable
fun Five(x: Int = FiveDefaults.x) {}

public private object SixDefaults

@Composable
fun Six(x: Int = SixDefaults.x) {}

private protected object SevenDefaults

@Composable
fun Seven(x: Int = SevenDefaults.x) {}

private object EightDefaults

@Composable
protected internal fun Eight(x: Int = EightDefaults.x) {}

private object NineDefaults

@Composable
internal protected fun Nine(x: Int = NineDefaults.x) {}

private object TenDefaults

@Composable
public internal fun Ten(x: Int = TenDefaults.x) {}
