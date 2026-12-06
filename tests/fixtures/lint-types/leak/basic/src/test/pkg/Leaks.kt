package test.pkg

import android.app.Activity
import android.app.Application
import android.app.Fragment
import android.content.Context
import android.content.Loader
import android.os.AsyncTask
import android.view.View
import android.widget.TextView

annotation class ApplicationContext

var topContext: Context? = null
var appContext: Context? = null
var myApplicationCtx: Context? = null
var appContextView: View? = null
lateinit var topView: View
val topLazyView: View by lazy { TODO() }
var topActivity: Activity? = null
var topApplication: Application? = null
val topString: String = ""
var holder: Holder? = null
var plain: Plain? = null
val list: List<View> = emptyList()
val topGetter: View get() = TODO()
@ApplicationContext var annotated: Context? = null
@field:ApplicationContext var annotatedField: Context? = null
private var privateTop: TextView? = null
val inferred = View(null)
var pair: Pair<View, View>? = null
var holderList: HolderList? = null

class Holder { var view: View? = null; val n = 1 }
class HolderList { val views: List<View> = emptyList() }
class Plain { val n = 1 }
open class Base { var baseView: View? = null }
class Derived : Base() { val own = 1 }
var derived: Derived? = null

class Outer {
    companion object {
        var sContext: Context? = null
        @JvmStatic var sView: TextView? = null
        @JvmField var jfView: TextView? = null
        const val NAME = "x"
        var sHolder: Holder? = null
    }
    var instanceView: View? = null

    inner class InnerTask : AsyncTask<Void, Void, Void>() {
        override fun doInBackground(vararg params: Void?): Void? = null
    }
    class NestedTask(val context: Context, private val other: View) : AsyncTask<Void, Void, Void>() {
        var view: View? = null
        var applicationContext: Context? = null
        override fun doInBackground(vararg params: Void?): Void? = null
    }
    fun anon() {
        val t = object : AsyncTask<Void, Void, Void>() {
            var v: View? = null
            override fun doInBackground(vararg params: Void?): Void? = null
        }
        t.execute()
    }
    inner class InnerLoader(c: Context) : Loader<String>(c)
    val anonProp = object : AsyncTask<Void, Void, Void>() {
        override fun doInBackground(vararg params: Void?): Void? = null
    }
}

object Singleton {
    var context: Context? = null
    var fragment: Fragment? = null
    fun anonInObject() {
        object : AsyncTask<Void, Void, Void>() {
            override fun doInBackground(vararg params: Void?): Void? = null
        }.execute()
    }
    @JvmStatic fun anonInJvmStatic() {
        object : AsyncTask<Void, Void, Void>() {
            override fun doInBackground(vararg params: Void?): Void? = null
        }.execute()
    }
}

fun topFun() {
    object : AsyncTask<Void, Void, Void>() {
        override fun doInBackground(vararg params: Void?): Void? = null
    }.execute()
}

val topAnon = object : AsyncTask<Void, Void, Void>() {
    override fun doInBackground(vararg params: Void?): Void? = null
}

class Task2 : AsyncTask<Void, Void, Void>() {
    lateinit var activity: Activity
    val app: Application? = null
    companion object { var sTask: Context? = null }
    override fun doInBackground(vararg params: Void?): Void? = null
}

class AppHolder(context: Context) {
    companion object { var ctx: Context? = null }
    init { ctx = context.applicationContext }
}
class AppHolder2(context: Context) {
    companion object { var ctx: Context? = null }
    init { ctx = context.getApplicationContext() }
}
class AppHolder3 {
    companion object { var ctx: Context? = null }
    constructor(context: Context) { ctx = context.getApplicationContext() }
}

abstract class MyTask : AsyncTask<Void, Void, Void>()
class Outer2 {
    inner class Sub : MyTask() {
        override fun doInBackground(vararg params: Void?): Void? = null
    }
}
