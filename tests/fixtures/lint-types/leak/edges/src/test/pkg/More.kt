package test.pkg

import android.app.Activity
import android.content.Context
import android.os.AsyncTask
import android.view.View
import android.widget.TextView

class Two { var a: TextView? = null; var b: Activity? = null }
var two: Two? = null
class CtorFirst(val v: View) { var c: Context? = null }
var ctorFirst: CtorFirst? = null
open class B1 { var fromBase: Context? = null }
class D1 : B1() { var own: View? = null }
var d1: D1? = null
class WithCompanion { companion object { var cv: View? = null }; var iv: Activity? = null }
var withCompanion: WithCompanion? = null

/** Doc. */
var documented: View? = null

// comment
var commented: View? = null

class TaskInit(ctx: Context) : AsyncTask<Void, Void, Void>() {
    var c: Context? = null
    var c2: Context? = null
    var c3: Context = ctx.applicationContext
    var c4: Context = ctx.getApplicationContext()
    init { c = ctx.getApplicationContext() }
    constructor(ctx: Context, x: Int) : this(ctx) { c2 = ctx.getApplicationContext() }
    override fun doInBackground(vararg params: Void?): Void? = null
}

object ObjInit : AsyncTask<Void, Void, Void>() {
    var oc: Context? = null
    init { oc = null }
    override fun doInBackground(vararg params: Void?): Void? = null
}

object ObjApp {
    var appCtx: Context? = null
    var ctx2: Context? = null
    init { ctx2 = foo().getApplicationContext() }
    fun foo(): Context = TODO()
}

class Locals {
    fun f() {
        class LocalTask : AsyncTask<Void, Void, Void>() {
            override fun doInBackground(vararg params: Void?): Void? = null
        }
        LocalTask().execute()
        val r = Runnable {
            object : AsyncTask<Void, Void, Void>() {
                override fun doInBackground(vararg params: Void?): Void? = null
            }.execute()
        }
    }
    val getterAnon get() = object : AsyncTask<Void, Void, Void>() {
        override fun doInBackground(vararg params: Void?): Void? = null
    }
    companion object {
        @JvmStatic fun s() {
            object : AsyncTask<Void, Void, Void>() {
                override fun doInBackground(vararg params: Void?): Void? = null
            }.execute()
        }
        fun ns() {
            object : AsyncTask<Void, Void, Void>() {
                override fun doInBackground(vararg params: Void?): Void? = null
            }.execute()
        }
    }
}

fun topLocal() {
    class LocalTask2 : AsyncTask<Void, Void, Void>() {
        var lv: View? = null
        override fun doInBackground(vararg params: Void?): Void? = null
    }
}

interface Iface { companion object { var ifv: View? = null } }

var withField: View? = null
    get() = field
var noFieldVar: View?
    get() = null
    set(value) {}
class Gen<T>(val t: T)
var gen: Gen<View>? = null
var fn: ((View) -> Unit)? = null
var arr: Array<View>? = null
private val ctxRef = Two::class
class Holder9 { val ctx: Context? = null }
var h9a: Holder9? = null; var h9b: Holder9? = null
object Outerish { object Inner { var deep: View? = null } }
@JvmInline value class Wrapped(val view: View)
var wrapped: Wrapped? = null
