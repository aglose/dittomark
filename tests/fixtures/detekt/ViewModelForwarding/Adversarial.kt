package p

@Composable
fun A(vm: MyViewModel, p: MyPresenter, `bq`: OtherViewModel, n: MyViewModel?, other: Int, @Ann an: AViewModel) {
    Foo(vm)
    Foo(vm, vm, p)
    Foo(viewModel = vm)
    Foo(*vm)
    Foo((vm))
    Foo(`vm`)
    Foo(bq)
    Foo(n)
    Foo(an)
    foo(vm)
    `Foo`(vm)
    LaunchedEffect(vm) { }
    KeyedEffect(vm)
    x.Foo(vm)
    x?.Foo(vm)
    Foo(vm) { }
    Foo { vm }
    Foo(vm)(vm)
    Foo(vm)[0]
    "${Foo(vm)}"
    vm.let { Foo(it) }
    vm.also { Foo(it); Bar(this) }
    vm.run { Foo(this); Bar(it) }
    vm.apply { Foo(this) }
    vm?.let { Foo(it) }
    with(vm) { Foo(this); Foo(it) }
    with(receiver = vm) { Foo(this) }
    with(vm, { Foo(this) })
    with(vm) l@{ Foo(this) }
    with(vm) @Ann { Foo(this) }
    vm.let l@{ Foo(it) }
    vm.let { x -> Foo(x) }
    vm.let { Column { Foo(it) } }
    vm.let { if (c) Foo(it) }
    vm.let { with(it) { Foo(this) } }
    with(vm) { run { Foo(this) } }
    with(vm) { vm.run { Foo(this) } }
    vm.let { Foo(it) }.run { Foo(this) }
    run { Foo(this) }.let { Foo(it) }
    vm.`let` { Foo(it) }
    vm.let({ Foo(it) })
    vm.let { Foo(it) } ; Foo(it)
    p.let { Foo(it) }
    n.let { Foo(it) }
    other.let { Foo(it) }
    vm.let { it -> Foo(it) }
    vm.let { Foo(this@A) }
    Foo(this)
    with(vm) { Foo(this@with) }
    @Composable fun Inner(vm2: BViewModel) { Foo(vm); Foo(vm2) }
    val l = { Foo(vm) }
    class L { fun g() { Foo(vm) } }
    Ǆoo(vm)
    𝐀oo(vm)
    ⒶFoo(vm)
}

@Composable fun B(vm: MyViewModel) = Foo(vm)
@Composable override fun C(vm: MyViewModel) { Foo(vm) }
@Composable actual fun D(vm: MyViewModel) { Foo(vm) }
interface I { @Composable fun E(vm: MyViewModel) { Foo(vm) } }
class K @Composable constructor(vm: MyViewModel) {
    @Composable constructor(vm: MyViewModel, x: Int) : this(vm) { Foo(vm) }
    init { Foo(vm) }
}
val anon = @Composable fun(vm: MyViewModel) { Foo(vm) }
@Composable fun MyViewModel.Ext() { Foo(this) }
@Composable fun Multi(vm: MyViewModel
) { Foo(vm) }
@Composable fun Nl(vm: My
  .ViewModel) { Foo(vm) }
@Composable fun Generic(vm: Holder<MyViewModel>, vm2: Holder<X>.MyViewModel) { Foo(vm); Foo(vm2) }
@Composable fun Dyn(vm: dynamic) { Foo(vm) }
@Composable fun Fn(vm: () -> MyViewModel) { Foo(vm) }
