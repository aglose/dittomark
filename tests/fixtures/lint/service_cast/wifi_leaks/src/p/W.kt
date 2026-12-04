package p

import android.app.Activity
import android.app.Application
import android.content.Context

fun Context.top1() = getSystemService(Context.WIFI_SERVICE)
fun Context.top2() { getSystemService(Context.WIFI_SERVICE) }
fun top3(c: Context) { with(c) { getSystemService(Context.WIFI_SERVICE) } }
fun top4(c: Context) = c.getSystemService(Context.WIFI_SERVICE)

class Holder(private val pc: Context, val vc: Context, private val pa: Activity, val va: Activity, private val papp: Application) {
    internal val ic: Context = pc
    protected val prc: Context = pc
    lateinit var lc: Context
    @JvmField val jc: Context = pc
    private var pvc: Context = pc
    private val gc: Context get() = pc
    fun m(ctx: Context) {
        pc.getSystemService(Context.WIFI_SERVICE)
        vc.getSystemService(Context.WIFI_SERVICE)
        pa.getSystemService(Context.WIFI_SERVICE)
        va.getSystemService(Context.WIFI_SERVICE)
        papp.getSystemService(Context.WIFI_SERVICE)
        ic.getSystemService(Context.WIFI_SERVICE)
        prc.getSystemService(Context.WIFI_SERVICE)
        lc.getSystemService(Context.WIFI_SERVICE)
        jc.getSystemService(Context.WIFI_SERVICE)
        pvc.getSystemService(Context.WIFI_SERVICE)
        gc.getSystemService(Context.WIFI_SERVICE)
        this.pc.getSystemService(Context.WIFI_SERVICE)
        val l1: Application = papp
        l1.getSystemService(Context.WIFI_SERVICE)
        val l2: Application = makeApp()
        l2.getSystemService(Context.WIFI_SERVICE)
        val l3: Activity = pa
        l3.getSystemService(Context.WIFI_SERVICE)
        val l4 = ctx
        l4.getSystemService(Context.WIFI_SERVICE)
        listOf(1).forEach { x: Int -> ctx.getSystemService(Context.WIFI_SERVICE) }
        val lam = { c: Context -> c.getSystemService(Context.WIFI_SERVICE) }
        fun local(c2: Context) = c2.getSystemService(Context.WIFI_SERVICE)
        ctx.getSystemService(Context.WIFI_SERVICE).let { }
    }
    fun makeApp(): Application = papp
    fun Context.ext() { getSystemService(Context.WIFI_SERVICE) }
    val pp = pc.getSystemService(Context.WIFI_SERVICE)
    init { pc.getSystemService(Context.WIFI_SERVICE) }
    val getter: Any get() = pc.getSystemService(Context.WIFI_SERVICE)
}

class App2 : Application() {
    fun ok() { getSystemService(Context.WIFI_SERVICE) }
    fun okExpr() = getSystemService(Context.WIFI_SERVICE)
}

interface Iface { fun d(c: Context) { c.getSystemService(Context.WIFI_SERVICE) } }
