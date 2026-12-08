package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.annotation.DoNotRetain
import androidx.compose.runtime.annotation.DoNotRetain as NoKeep
import androidx.compose.runtime.retain.retain
import kotlinx.coroutines.flow.MutableStateFlow

const val WHY = "constant reason"

@DoNotRetain
class Plain

@DoNotRetain("positional reason")
class Positional

@DoNotRetain(explanation = "named reason")
class Named

@DoNotRetain(explanation = "")
class Empty

@DoNotRetain(WHY)
class FromConst

@DoNotRetain("multi" + "part")
class Concat

@DoNotRetain("with \"escape\" and \$dollar")
class Escaped

@DoNotRetain("""raw reason""")
class Raw

@NoKeep("aliased")
class Aliased

@androidx.compose.runtime.annotation.DoNotRetain("qualified")
class Qualified

@DoNotRetain("open base")
open class Base

class Child : Base()

class GrandChild : Child()

@DoNotRetain("interface")
interface Marker

class Implements : Marker

interface SubMarker : Marker

class ImplementsSub : SubMarker

class Both : Base(), Marker

class Unmarked

class Box<T>(val t: T)

@DoNotRetain("generic")
class GenericMarked<T>

class Outer {
    @DoNotRetain("nested")
    class Nested
}

fun makeChild(): Child = Child()

@Composable
fun Use(p: Plain, b: Base, flag: Boolean) {
    retain { Plain() }
    retain { Positional() }
    retain { Named() }
    retain { Empty() }
    retain { FromConst() }
    retain { Concat() }
    retain { Escaped() }
    retain { Raw() }
    retain { Aliased() }
    retain { Qualified() }
    retain { Base() }
    retain { Child() }
    retain { GrandChild() }
    retain { Implements() }
    retain { ImplementsSub() }
    retain { Both() }
    retain { Unmarked() }
    retain { Box(Plain()) }
    retain { listOf(Plain()) }
    retain { listOf(Child()) }
    retain { mutableListOf(Named()) }
    retain { mapOf(Named() to Unmarked()) }
    retain { "a" to Named() }
    retain { listOf(listOf(Named())) }
    retain { MutableStateFlow(Named()) }
    retain { arrayOf(Named()) }
    retain { GenericMarked<String>() }
    retain { Outer.Nested() }
    retain { makeChild() }
    retain<Any> { Plain() }
    retain { if (flag) Plain() else null }
    retain { p }
    retain { b }
    retain(p) { 1 }
    retain(Named(), Positional()) { 1 }
    retain(Child()) { 1 }
    retain(listOf(Named())) { 1 }
    retain(Unmarked()) { 1 }
    retain(Named()) { Positional() }
    retain(calculation = { Named() })
    androidx.compose.runtime.retain.retain { Named() }
}

@Suppress("RetainingDoNotRetainType")
@Composable
fun Suppressed() {
    retain { Plain() }
}
