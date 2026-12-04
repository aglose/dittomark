package p

@Composable
fun A() {
    val a = viewModel()
    val b: VM = hiltViewModel<VM>()
    var c = viewModel(key = "x")
    val d by viewModel()
    val (e, f) = viewModel()
    val g = x.viewModel()
    val h = viewModel() ?: z
    val i = (viewModel())
    val `j` = viewModel()
    val k = `viewModel`()
    val l = metroViewModel { }
    val m = run { viewModel() }
    val n = run { val o = viewModel(); o }
    NavHost(nav) { composable("a") { val p = viewModel() }; val q = viewModel() }
    Foo { composable { val r = viewModel() } }
    x.composable { val s = viewModel() }
    @Composable fun Inner() { val t = viewModel() }
    NavHost { @Composable fun InNav() { val u = viewModel() } }
    class L { val v = viewModel(); fun f() { val w = viewModel() } }
    object : Any() { val y = viewModel() }
    for (i in 0..1) { val z = viewModel() }
    val aa = composable(viewModel()) // property's call is composable(..)
    val bb = viewModel<VM>
    val cc = viewModel()()
    val dd: VM
        get() = viewModel()
    val ee = viewModel(); val ff = injectedViewModel()
    /** doc */ val gg = viewModel()
    // line
    val hh = viewModel()
    @Ann val ii = viewModel()
    when (val jj = viewModel()) { else -> {} }
    try { val kk = viewModel() } catch (e: Exception) { val ll = viewModel() }
}

@Composable fun B() = run { val a = viewModel() }
@Composable override fun C() { val a = viewModel() }
@Composable actual fun D() { val a = viewModel() }
interface I { @Composable fun E() { val a = viewModel() } }
class K @Composable constructor() {
    @Composable constructor(x: Int) : this() { val a = viewModel() }
    init { val b = viewModel() }
}
val anon = @Composable fun() { val a = viewModel() }
@Composable fun F(x: VM = viewModel()) { }
fun notComposable() { val a = viewModel() }
