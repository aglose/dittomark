// Inferred types through Java members: a type parameter of a Java class bound to `Boolean` is
// `Boolean!` where a Java method returns it (`AtomicReference<V>.get(): V!`), and a platform type
// is no class type to the Analysis API (`isBooleanType` is false). Run with the classpath.
package typedplatform

import java.util.Optional
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicReference

val o1 = Optional.of(true).get()
val o2 = java.lang.Boolean.valueOf("true")
val o3 = java.lang.Boolean.getBoolean("x")
val o4 = AtomicReference(true).get()
val o5 = AtomicBoolean().get()
val o6 = java.util.ArrayList<Boolean>().get(0)
val o7 = HashMap<String, Boolean>().getOrDefault("k", false)
val o8 = HashMap<String, Boolean>()["k"]
val o9 = System.getProperty("x") == null
val o10 = java.lang.Boolean.TRUE
val o11 = listOf(true).first()
val o12 = Optional.of(true).isPresent
val o13 = Optional.of(true).orElse(false)
val o14 = java.util.Objects.equals(1, 2)
val o15 = Optional.of(true).get() && true
val o16 = AtomicReference(true).get() ?: false
fun f1() = Optional.of(true).get()
fun f2() = java.lang.Boolean.valueOf("true")
fun f3() = AtomicReference(true).get()
fun f4() = AtomicReference(true).get() == true
val s1 = System.getProperty("x")
val s2 = System.getProperty("x")!!
val i1 = AtomicReference(true).get() == true
val i2 = Optional.of(true).orElse(false) || false
val i3 = AtomicReference<Boolean>(true).get()
val i4: Boolean get() = true
val i5 get() = AtomicReference(true).get()
val i6 = run { AtomicReference(true).get() }
val i7 = AtomicReference(true).get()!!
val i8 = (AtomicReference(true).get())
val i9 = if (true) AtomicReference(true).get() else false
val i10 = AtomicReference(true).get().not()
val i11 = AtomicReference(true).get().and(true)
val i12 = !AtomicReference(true).get()
val i13 = when { true -> AtomicReference(true).get() else -> false }
val i14 = listOf(AtomicReference(true).get()).first()
val i15 = o4
val i16 = f3()
val i17 = f4()
val i18 = AtomicReference(true).get() as Boolean
val i19 = try { AtomicReference(true).get() } catch (e: Exception) { false }

class Holder {
    val ref = AtomicReference(true)
    val h1 = ref.get()
    val h2 = ref.get() == true
    fun h3() = ref.get()
    fun h4(): Boolean = ref.get()
}

fun locals() {
    val l1 = AtomicReference(true).get()
    val l2 = l1
    val l3 = l1 && true
    val l4 = AtomicBoolean().get()
}
