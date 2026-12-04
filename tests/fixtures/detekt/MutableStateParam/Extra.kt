package extra

@Composable
fun Types(
    a: MutableState<Int>?,
    b: MutableIntState,
    c: MutableFloatState?,
    d: MutableDoubleState,
    e: MutableLongState,
    f: MutableIntList,
    g: MutableFloatFloatMap?,
    h: MutableState<
        Int>,
    i: State<Int>,
    j: MutableState,
    k: androidx.compose.runtime.MutableState<Int>,
    l: MutableBooleanState,
    m: MutableStateFlow<Int>,
) {}

class Holder @Composable constructor(state: MutableState<Int>)
