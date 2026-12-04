package extra

@Composable
fun Types(
    a: MutableList<String>?,
    b: ArrayList<Int>,
    c: SparseBooleanArray?,
    d: SparseIntArray,
    e: HashMap<String, Int>,
    f: MutableStateFlow<Int>?,
    g: kotlin.collections.MutableList<Int>,
    h: MutableList<
        Int>,
    i: MutableList,
    j: List<MutableList<Int>>,
    k: MutableSet<Int>?>,
    l: BehaviorRelay<Unit>,
    m: SparseBooleanArray??,
    n: MutableMap<String, Int> = mutableMapOf(),
) {}

class Holder @Composable constructor(list: ArrayList<Int>)

fun NotComposable(list: ArrayList<Int>) {}
