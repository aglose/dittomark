package adv

// Self-recursive probes: each reports iff its first count is above zero.
@Composable fun P01(c: Boolean): Int { if (c) Text("a") else Text("b"); P01(c) }
@Composable fun P02(l: List<Int>): Int { for (x in l) Text("a"); P02(l) }
@Composable fun P03(x: String?): Int { x?.let { Text(it) }; P03(x) }
@Composable fun P04(x: String): Int { x.let { Text(it) }; P04(x) }
@Composable fun P05(x: Int?): Int { x ?: Text("a"); P05(x) }
@Composable fun P06(x: Int): Int { when (x) { 1 -> Text("a") }; P06(x) }
@Composable fun P07(x: Int): Int { when { else -> return }; P07(x) }
@Composable fun P08(x: Int): Int { with(x) { Text("a") }; P08(x) }
@Composable fun P09(): Int { run(fun() { Text("a") }); P09() }
@Composable fun P10(): Int { run { Text("a") }; P10() }
@Composable fun P11(): Int { try { Text("a") } catch (e: Exception) {}; P11() }
@Composable fun P12(c: Boolean): Int { do Text("a") while (c); P12(c) }
@Composable fun P13(c: Boolean): Int { while (c) { }; P13(c) }
@Composable fun P14(): Int { fun local() { Text("a") }; P14() }
@Composable fun P15(): Int { @Composable fun Local() { Text("a") }; P15() }
@Composable fun P16(): Int { val f = fun() { Text("a") }; P16() }
@Composable fun P17(): Int { Text("a"); return; P17() }
@Composable fun P18(): Int { Text("a"); return@P18; P18() }
@Composable fun P19(c: Boolean): Int { if (c) { Text("a"); return }; P19(c) }
@Composable fun P20(c: Boolean): Int { if (c) { Text("a"); Text("b"); return }; P20(c) }
@Composable fun P21(c: Boolean): Int { Text("x"); if (c) { return }; P21(c) }
@Composable fun P22(c: Boolean): Int { if (c) { Text("a") }; return; P22(c) }
@Composable fun P23(x: Int?): Int { x ?: return; P23(x) }
@Composable fun P24(x: Int?): Int { x?.also { Text("a") }?.let { Text("b") }; P24(x) }
@Composable fun P25(): Int { run label@{ Text("a") }; P25() }
@Composable fun P26(): Int { run @Foo { Text("a") }; P26() }
@Composable fun P27(m: Modifier): Int { Foo(modifier = m); P27(m) }
@Composable fun P28(): Int { Dialog { Text("a") }; P28() }
@Composable fun P29(): Int { Text("a").also { }; P29() }
@Composable fun P30(c: Boolean, d: Boolean): Int { if (c) Text("a") else if (d) Text("b") else return; P30(c, d) }
@Composable fun P31(x: Int): Int { when (x) { 1, 2 -> Text("a"); in 3..4 -> { Text("b"); Text("c") }; is Int -> return }; P31(x) }
@Composable fun P32(l: List<Int>): Int { for (x in l) { if (x > 1) return }; P32(l) }
@Composable fun P33(l: List<Int>): Int { l.forEach { Text("a") }; P33(l) }
@Composable fun P34(): Int { (Text("a")); P34() }
@Composable fun P35(): Int { @Suppress("x") Text("a"); P35() }
@Composable fun P36(): Int { lbl@ Text("a"); P36() }
@Composable fun P37(): Int { val x = Text("a"); P37() }
@Composable fun P38(): Int { run({ }) { Text("a") }; P38() }
@Composable fun P39(): Int { run { Text("a") } ?: Text("b"); P39() }
@Composable fun P40(x: Int?): Int { x?.run(fun() { Text("a") }); P40(x) }
@Composable fun P41(x: Any?): Int { x as? Int ?: Text("a"); P41(x) }
@Composable fun P42(c: Boolean): Int { if (c) Text("a") else { Text("b"); return }; P42(c) }
@Composable fun P43(): Int { object { fun f() { Text("a") } }; P43() }
@Composable fun P44(c: Boolean): Int { if (c) { run { Text("a") }; return }; P44(c) }
@Composable fun P45(x: Int): Int { when (x) { 1 if x > 0 -> Text("a"); else -> {} }; P45(x) }
@Composable fun P46(): Int { apply { Text("a") }; P46() }
@Composable fun P47(): Int { also { Text("a") }; P47() }
@Composable fun P48(): Int { `run` { Text("a") }; P48() }
@Composable fun P49(): Int { Text("a"); Text("b"); return; P49() }
@Composable fun P50(): Int { LazyColumn { item { Text("a") } }; P50() }

// Same names at different depths: the last in breadth-first order wins.
class Shadow {
    @Composable
    fun Named() {}
}

@Composable
fun Named() {
    Text("a")
}

@Composable
fun CallsNamed(): Int {
    Named()
    return 1
}

@Composable
fun OtherName() {
    Text("a")
}

class Deeper {
    @Composable
    fun OtherName() {
        Text("b")
    }
}

@Composable
fun CallsOtherName(): Int {
    OtherName()
    return 1
}

// Constructors.
class Widget {
    @Composable
    constructor(x: Int) {
        Text("a")
    }
}

@Composable
fun CallsWidget(): Int {
    Widget(1)
    return 1
}

// Anonymous functions are reported at their start.
val anon = /** doc */ @Composable fun(): Int {
    Text("a")
    return 1
}

fun host() {
    foo(
        // comment
        @Composable fun(): Int {
            Text("a")
            return 1
        }
    )
}

// Receivers and expression bodies are skipped.
@Composable
fun Modifier.WithReceiver(): Int {
    Text("a")
    return 1
}

@Composable
fun Expression(): Int = run {
    Text("a")
    1
}

interface Api {
    @Composable
    fun Abstract(): Int
}

@Composable
fun UnitNullable(): Unit? {
    Text("a")
    return null
}

@Composable
fun BackticksCall(): Int {
    `Named`()
    return 1
}

@Composable
fun LocalCaller(): Int {
    @Composable
    fun Inner() {
        Text("a")
    }
    Inner()
    return 1
}

@Composable
fun MutualA(c: Boolean): Int {
    if (c) Text("a")
    MutualB(c)
    return 1
}

@Composable
fun MutualB(c: Boolean): Int {
    if (c) Text("b")
    MutualA(c)
    return 1
}
