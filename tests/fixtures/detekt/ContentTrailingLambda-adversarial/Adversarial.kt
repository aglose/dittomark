package adv

@Composable
fun Nullable(content: (@Composable () -> Unit)?, x: Int) {}

@Composable
fun Nullable2(content: @Composable (() -> Unit)?, x: Int) {}

@Composable
fun DoubleAnnotation(content: @Foo (@Composable () -> Unit), x: Int) {}

@Composable
fun ReturnsInt(content: @Composable () -> Int, x: Int) {}

@Composable
fun Suspend(content: suspend @Composable () -> Unit, x: Int) {}

@Composable
fun WithReceiver(content: @Composable RowScope.() -> Unit, x: Int) {}

@Composable
fun Backticked(`content`: @Composable () -> Unit, x: Int) {}

@Composable
fun TwoContents(content: @Composable () -> Unit, content: @Composable () -> Unit, x: Int) {}

@Composable
fun TwoContentsOneComposable(content: @Composable () -> Unit, content: () -> Unit, x: Int) {}

@Composable
fun SameAsLast(content: @Composable () -> Unit, x: Int, content: () -> Unit) {}

@Composable
fun Potatoes(content: Potato, x: Int) {}

@Composable
fun NullablePotato(content: Potato?, x: Int) {}

@Composable
fun AnnotatedPlum(content: @Composable Plum, x: Int) {}

@Composable
fun AnnotatedNullablePlum(content: @Composable Plum?, x: Int) {}

@Composable
fun QualifiedPotato(content: a.b.Potato, x: Int) {}

@Composable
fun GenericPotato(content: Potato<Int>, x: Int) {}

@Composable
fun Vararg(vararg content: @Composable () -> Unit, x: Int) {}

/** doc */
@Composable
fun KDocParam(
    /** content doc */
    content: @Composable () -> Unit,
    x: Int,
) {}

class Ctor @Composable constructor(content: @Composable () -> Unit, x: Int) {
    @Composable
    constructor(content: @Composable () -> Unit, y: String) : this(content, 1)
}

val anon = @Composable fun(content: @Composable () -> Unit, x: Int) {}

fun interface Slot {
    @Composable
    fun Content()
}

typealias SlotAlias = @Composable () -> Unit
typealias SlotAlias2 = SlotAlias
typealias NullableSlotAlias = SlotAlias?

@Composable
fun FunInterface(content: Slot, x: Int) {}

@Composable
fun Alias(content: SlotAlias, x: Int) {}

@Composable
fun Alias2(content: SlotAlias2, x: Int) {}

@Composable
fun NullableAlias(content: NullableSlotAlias, x: Int) {}

class Outer {
    fun interface InnerSlot {
        @Composable
        fun Content()
    }

    @Composable
    fun Uses(content: InnerSlot, x: Int) {}
}
