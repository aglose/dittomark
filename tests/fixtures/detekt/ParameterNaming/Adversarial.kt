package p

fun interface Handler { fun handle() }
fun interface CHandler { @Composable fun handle() }
typealias Alias = () -> Unit
typealias AliasOfHandler = Handler
typealias Forward = Later
typealias Later = () -> Unit
typealias Generic<T> = (T) -> Unit
typealias NullAlias = (() -> Unit)?

class Outer {
    fun interface Inner { fun x() }
    typealias NotAllowedButParsed = Inner
}

@Composable
fun A(
    onClicked: () -> Unit,
    `onTapped`: () -> Unit,
    onSaved: suspend () -> Unit,
    onPressed: (() -> Unit)?,
    onLoaded: ((Int) -> Unit),
    onHandled: Handler,
    onHandled2: Handler?,
    onAliased: Alias,
    onForwarded: Forward,
    onLatered: Later,
    onGenericed: Generic<Int>,
    onQualified: p.Handler,
    onNullAliased: NullAlias,
    onInnered: Outer.Inner,
    onInner2ed: Inner,
    onNotAllowedButParsed: NotAllowedButParsed,
    onFunction0ed: Function0<Unit>,
    onComposed: @Composable () -> Unit,
    onReceivered: Int.() -> Unit,
    vararg onVarargs: () -> Unit,
    onembed: () -> Unit,
    onEmbed: () -> Unit,
    onWokeAndBroke: () -> Unit,
    onLeft: () -> Unit,
    onCleft: () -> Unit,
    on: () -> Unit,
    onFocusChanged: () -> Unit,
    onDone: () -> Unit,
    onX: Int = run { 1 },
    /** doc */ onDocumented: () -> Unit,
    @Ann onAnnotated: () -> Unit,
    onBeen: () -> Unit,
    onCHandled: CHandler,
    onDynamic: dynamic,
    onParenNullable: (Handler)?,
    onDoubleNullable: (() -> Unit)??,
)

class C @Composable constructor(val onCtored: () -> Unit) {
    @Composable constructor(onSecondaried: () -> Unit, x: Int) : this(onSecondaried)
}

val anon = @Composable fun(onAnoned: () -> Unit) {}

fun host() {
    @Composable fun Local(onLocaled: () -> Unit) {}
    val o = object { @Composable fun InObj(onObjed: () -> Unit) {} }
}

@Composable fun NoComposable2(onX: () -> Unit) { 
    fun notComposable(onNested: () -> Unit) {}
}
interface I { @Composable fun InI(onInterfaced: () -> Unit) }
