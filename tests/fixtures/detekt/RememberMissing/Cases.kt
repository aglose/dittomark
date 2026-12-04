package fixtures.remembermissing

import androidx.compose.runtime.Composable

// Outside of a composable: not reported.
val msof = mutableStateOf("X")
val dsof = derivedStateOf("X")

// From the original's tests.
@Composable
fun MyComposable() {
    val something = mutableStateOf("X")
}

@Composable
fun MyComposable(something: State<String> = mutableStateOf("X")) {
}

@Composable
fun MyComposable2() {
    val something = derivedStateOf { "X" }
}

@Composable
fun MyComposable2(something: State<String> = derivedStateOf { "X" }) {
}

@Composable
fun Remembered(
    something: State<String> = remember { mutableStateOf("X") },
    other: State<String> = rememberSaveable { derivedStateOf { "X" } },
) {
    val a = remember { mutableStateOf("X") }
    val b by remember { mutableStateOf("Y") }
    val c = rememberSaveable { mutableStateOf("X") }
    val d by retain { derivedStateOf { "Y" } }
    val e = remember { mutableIntListOf() }
}

@Composable
fun Collections() {
    val a = mutableIntListOf()
    val b = mutableLongListOf()
    val c = mutableFloatListOf()
    val d = mutableIntSetOf()
    val e = mutableLongSetOf()
    val f = mutableFloatSetOf()
    val g = mutableIntIntMapOf()
    val h = mutableLongLongMapOf()
    val i = mutableFloatFloatMapOf()
    val j = mutableIntLongMapOf()
    val k = mutableIntFloatMapOf()
    val l = mutableLongIntMapOf()
    val m = mutableLongFloatMapOf()
    val n = mutableFloatIntMapOf()
    val o = mutableFloatLongMapOf()
    val p = mutableIntStateOf(0)
    val q = mutableFloatStateOf(0f)
    val r = mutableDoubleStateOf(0.0)
    val s = mutableLongStateOf(0L)
}

// Not in the list.
@Composable
fun NotInTheList() {
    val a = mutableStateListOf<Int>()
    val b = mutableStateMapOf<Int, Int>()
    val c = mutableListOf<Int>()
    val d = MutableStateOf("X")
    val e = mutableIntListOf
}

// The nearest remember-ish call decides; qualified and other receivers do not count.
@Composable
fun NotRemembered() {
    val a = Remember { mutableStateOf("X") }
    val b = foo.remember { mutableStateOf("X") }
    val c = mutableStateOf("X").also { remember { it } }
    val d = foo.mutableStateOf("X")
    val e = mutableStateOf<String>("X")
    val f by mutableStateOf("X")
    val g = remember(mutableStateOf("key")) { 1 }
}

// Nested declarations: reported for each composable around them.
@Composable
fun Outer() {
    @Composable
    fun Inner() {
        val a = mutableStateOf("X")
    }
    val b = object {
        val c = mutableStateOf("X")
    }
    LazyColumn {
        item { val d = mutableStateOf("X") }
    }
}

class Holder {
    @Composable
    constructor() {
        val a = mutableStateOf(1)
    }

    @Composable
    fun Member() = mutableStateOf(1)

    val prop: Int
        @Composable get() {
            val x = mutableStateOf(1)
            return 1
        }
}

val anonymous = @Composable fun() {
    val x = mutableStateOf(1)
}

@Composable
@Suppress("RememberMissing")
fun Suppressed() {
    val something = mutableStateOf("X")
}
