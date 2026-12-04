package p

@Composable
fun A(
    a: State<Int>,
    b: State<Int>?,
    c: State<Int>??,
    d: IntState?,
    e: IntState??,
    f: State <Int>,
    g: State<Int /* x */>,
    h: State<Int /*
    */>,
    i: @Ann State<Int>,
    j: (State<Int>),
    k: androidx.compose.runtime.State<Int>,
    l: MutableState<Int>,
    m: State<State<Int>?>,
    `n n`: State<Int>,
    /** doc */ o: State<Int>,
    // line
    p: State<Int>,
    q: /* c */ State<Int>,
    r:
        // c
        State<Int>,
    s: List<String>,
    t: List<String>?,
    u: Map<String, List<Int>>,
    v: Set<*>,
    w: MutableList<String>,
    x: kotlin.collections.List<String>,
    y: List<String /*
    */>,
    `élan`: List<String>,
    `z z`: List<String>,
    vararg aa: List<Int>,
    bb: /* c */ List<Int>,
    cc: /** d */ List<Int>,
    dd:
        // c
        List<Int>,
    ee: (List<Int>),
    ff: List<Int>??,
    gg: @Ann List<Int>,
    hh: suspend List<Int>,
    ǆx: List<Int>,
    ßx: List<Int>,
    ŉx: List<Int>,
    ﬀx: List<Int>,
    _x: List<Int>,
    `1x`: List<Int>,
)

class C @Composable constructor(val a: State<Int>, val b: List<Int>) {
    @Composable constructor(c: Set<Int>) : this(TODO(), TODO())
}

val anon = @Composable fun(a: State<Int>, b: Map<Int, Int>) {}

@Composable fun Body(x: Int) {
    @Composable fun Local(a: State<Int>, b: List<Int>) {}
    val l = { a: List<Int> -> }
}
