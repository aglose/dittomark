package cases.more

class L1 { private  lateinit  var a: String ; @Suppress("x") lateinit var b: String }
class L2 { val x = run { lateinit var inner: String } }
class L3 { fun f() { val x = run { lateinit var inner: String } } }
fun l4() { val (a, b) = run { lateinit var inner: String; 1 to 2 } }
class L5(val p: String = run { lateinit var inner: String; "" })
class L6 { var x: String = ""
   set(value) { lateinit var inSetter: String } }
class L7 {
    @Suppress("x")
    /** kdoc after annotation */
    lateinit var a: String

    @field:Suppress("x") @get:Suppress("y")
    protected
    lateinit
    var b: String

    val c = 1; lateinit var d: String

    /** doc */ // line
    /* block */
    lateinit var e: String

    // one

    // two
    lateinit var f: String
    /* trailing-on-previous? */ lateinit var g: String
}
class L8 { fun f() {
    // local comment
    lateinit var a: String
    /** local doc */
    lateinit var b: String
    foo(); lateinit var c: String
} }
class L9 { lateinit var a: String; lateinit var b: String }
lateinit var `lateinit`: String
class L10 { lateinit override var a: String; override lateinit var b: String; lateinit private var c: String }
