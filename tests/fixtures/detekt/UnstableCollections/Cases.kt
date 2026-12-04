package fixtures.unstablecollections

import androidx.compose.runtime.Composable

// From the original's tests: reported at the type, with the type in the message.
@Composable
fun Something(a: List<String>) {}

@Composable
fun Something(a: Set<String>) {}

@Composable
fun Something(a: Map<String, Int>) {}

@Composable
fun Something(a: ImmutableList<String>, b: ImmutableSet<String>, c: ImmutableMap<String, Int>) {}

@Composable
fun Something(a: StringList, b: StringSet, c: StringToIntMap) {}

// The whole type text against `Set<.*>\??`, `List<.*>\??`, `Map<.*>\??`.
@Composable
fun Shapes(
    a: List<String>?,
    b: Map<String, List<Int>>?,
    c: List<*>,
    d: kotlin.collections.List<Int>,
    e: @Foo List<Int>,
    f: List<
        Int>,
    g: MutableList<Int>,
    h: List,
    i: (List<Int>),
    j: List<Int>.() -> Unit,
    k: Set<Int>??,
    `l`: Set<Int>,
    mItems: Map<Int, Set<Int>>,
    vararg n: List<Int>,
    oRange: List< Int >,
    _under: List<Int>,
    Upper: List<Int>,
) {}

fun NotComposable(a: List<String>) {}

class Holder @Composable constructor(val items: List<Int>)

@Composable
@Suppress("UnstableCollections")
fun Suppressed(a: List<String>) {}
