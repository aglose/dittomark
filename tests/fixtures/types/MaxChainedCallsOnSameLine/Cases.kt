package maxchained

import kotlin.math.abs

object Obj {
    fun a(): Obj = this
    val prop: Obj get() = this
}

class Holder {
    companion object {
        fun create(): Holder = Holder()
    }
    fun f(): Holder = this
    val p: Holder get() = this
    fun block(fn: () -> Unit): Holder { fn(); return this }
}

fun test(h: Holder, nh: Holder?) {
    // 5 calls (at default threshold 5 -> OK; >2 -> reported in config-max2)
    val ok5 = h.f().f().f().f().f()
    // 6 calls (exceeds default 5 -> reported)
    val bad6 = h.f().f().f().f().f().f()
    // Safe qualified + !!
    val badSafe6 = nh?.f()?.f()?.f()!!.f().f().f()
    // Package / class / companion receivers do not count!
    val pkgOk = kotlin.math.abs(-1)
    val comp5 = Holder.create().f().f().f().f() // 5 calls (Holder.create = 1 + 4)
    val comp6 = Holder.create().f().f().f().f().f() // 6 calls
    val obj5 = Obj.a().a().a().a().a() // 5 calls (Obj.a = 1 + 4)
    val obj6 = Obj.a().a().a().a().a().a() // 6 calls
    val prop6 = Obj.prop.a().a().a().a().a() // 6 calls

    // Wrapped onto new lines -> resets count
    val wrapped = h.f().f().f().f()
        .f().f().f()

    // Lambda receiver newline trick in getReceiverEndPosition:
    val lambdaOk = h.f().f().f().f().block {
        println("hi")
    }.f().f()

    val lambdaBad = h.f().f().f().f().block { println("hi") }.f() // 6 calls on same line!

    // Inner chain inside argument
    val nestedArg = h.f().f(
    )
    println("$ok5 $bad6 $badSafe6 $pkgOk $comp5 $comp6 $obj5 $obj6 $prop6 $wrapped $lambdaOk $lambdaBad $nestedArg")
}

@Suppress("MaxChainedCallsOnSameLine")
fun suppressed(h: Holder) = h.f().f().f().f().f().f()
