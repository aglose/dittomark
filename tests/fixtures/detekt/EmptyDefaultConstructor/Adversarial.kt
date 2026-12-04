package cases2

class P1()
class P2 constructor()
class P3 public constructor()
class P4 internal constructor()
class P5 protected constructor()
class P6 private constructor()
class P7 @Inject constructor()
class P8 @[Inject] constructor()
class P9 /* c */ ()
class P10 /** doc */ constructor()
class P11() { constructor(x: Int) : this() }
class P12() { constructor(x: Int) : this(*arrayOf()) }
class P13() { constructor(x: Int) : super() }
class P14() { constructor(x: Int) }
class P15() { inner class In() { constructor(x: Int) : this() } }
class P16() { companion object { } ; constructor(x: Int) : this () }
enum class P17() { A, B }
enum class P18() { A(), B { } }
annotation class P19()
data class P20()
expect class P21()
actual class P22()
class P23 actual constructor()
open class P24()
class P25<T>()
class P26() : Base()
class P27 constructor() : Base()
object O1 { class In() }
fun loc() { class L() }
class P28(val x: Any = object { inner class Hidden() {} })
class P29 { class N() }
val a = object : Any() { inner class N() }
interface P30 { class N() }
class P31 private public constructor()
class P32 internal public constructor()
class P33 public private constructor()
class P34 public protected constructor()
class P35 protected public constructor()
class P36 internal protected constructor()
class P37 @Suppress("x") public constructor()
class P38 public @Suppress("x") constructor()
open class Base
annotation class Inject
