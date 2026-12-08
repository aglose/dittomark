package test.pkg

import android.annotation.SuppressLint
import android.app.Activity
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.Intent.ACTION_SEND as SEND_ALIAS
import android.content.Intent.EXTRA_STREAM as STREAM_ALIAS
import android.net.Uri
import android.provider.MediaStore
import other.pkg.OtherConsts

typealias Itt = Intent

val NONCONST_SEND = "android.intent.action.SEND"
var VAR_SEND = "android.intent.action.SEND"
const val CONST_FLAGS_OTHER_FILE_STYLE = Intent.FLAG_ACTIVITY_NEW_TASK

class Adversarial : Activity() {
    val classAction = "android.intent.action.SEND"
    var flags = 0
    var action = "x"

    // 1: other package's Intent class with the same simple name
    fun otherIntentClass(uri: Uri) {
        val i = other.pkg.Intent(Intent.ACTION_SEND)
        i.putExtra(Intent.EXTRA_STREAM, uri)
        other.pkg.startActivity(i)
    }

    // 2: aliased static imports
    fun aliasedImports(uri: Uri) {
        val intent = Intent(SEND_ALIAS)
        intent.putExtra(STREAM_ALIAS, uri)
        startActivity(intent)
    }

    // 3: typealias constructor
    fun typeAliasCtor(uri: Uri) {
        val intent = Itt(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 4: non-const top-level val action
    fun nonConstTopVal(uri: Uri) {
        val intent = Intent(NONCONST_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 5: top-level var action
    fun topVar(uri: Uri) {
        val intent = Intent(VAR_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 6: class-level non-const val action
    fun classVal(uri: Uri) {
        val intent = Intent(classAction)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 7: local var reassigned before use
    fun localVarReassigned(uri: Uri) {
        var a = Intent.ACTION_SEND
        a = Intent.ACTION_VIEW
        val intent = Intent(a)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 8: local var conditionally reassigned
    fun localVarCond(uri: Uri, b: Boolean) {
        var a = Intent.ACTION_VIEW
        if (b) a = Intent.ACTION_SEND
        val intent = Intent(a)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 9: cross-file const from another package object
    fun otherConsts(uri: Uri) {
        val intent = Intent(OtherConsts.SEND)
        intent.putExtra(OtherConsts.STREAM, uri)
        intent.addFlags(OtherConsts.NEW_TASK)
        startActivity(intent)
    }

    // 10: cross-file const READ flag
    fun otherConstsRead(uri: Uri) {
        val intent = Intent(OtherConsts.SEND)
        intent.putExtra(OtherConsts.STREAM, uri)
        intent.addFlags(OtherConsts.READ)
        startActivity(intent)
    }

    // 11: string template / concatenation
    fun templates(uri: Uri) {
        val intent = Intent("android.intent.action." + "SEND")
        intent.putExtra("${"android.intent.extra"}.STREAM", uri)
        startActivity(intent)
    }

    // 12: flags with and / xor
    fun flagAnd(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags((Intent.FLAG_GRANT_READ_URI_PERMISSION or 4) and 4)
        startActivity(intent)
    }

    fun flagXor(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION xor Intent.FLAG_GRANT_READ_URI_PERMISSION)
        startActivity(intent)
    }

    // 13: flag plus
    fun flagPlus(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK + Intent.FLAG_ACTIVITY_CLEAR_TOP)
        startActivity(intent)
    }

    // 14: same-file const flag
    fun sameFileConstFlag(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(CONST_FLAGS_OTHER_FILE_STYLE)
        startActivity(intent)
    }

    // 15: named args reversed in putExtra
    fun namedArgs(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(value = uri, name = Intent.EXTRA_STREAM)
        startActivity(intent)
    }

    // 16: alias variable
    fun aliasVar(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        val j: Intent = intent
        j.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(j)
    }

    // 17: if-expression alias
    fun ifAlias(uri: Uri, b: Boolean) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        val j = if (b) intent else null
        startActivity(j)
    }

    // 18: elvis alias
    fun elvisAlias(uri: Uri, other: Intent?) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        val j = other ?: intent
        startActivity(j)
    }

    // 19: not-null assertion argument
    fun bangBang(uri: Uri) {
        val intent: Intent? = Intent(Intent.ACTION_SEND)
        intent!!.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent!!)
    }

    // 20: cast argument
    fun castArg(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent as Intent)
    }

    // 21: parenthesized argument
    fun parenArg(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity((intent))
    }

    // 22: this inside apply
    fun applyThis(uri: Uri) {
        Intent(Intent.ACTION_SEND).apply {
            putExtra(Intent.EXTRA_STREAM, uri)
            startActivity(this)
        }
    }

    // 23: labeled this inside apply
    fun applyLabeledThis(uri: Uri) {
        Intent(Intent.ACTION_SEND).apply {
            this@apply.putExtra(Intent.EXTRA_STREAM, uri)
            this@Adversarial.startActivity(this@apply)
        }
    }

    // 24: this.flags inside apply
    fun applyThisFlags(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND).apply {
            putExtra(Intent.EXTRA_STREAM, uri)
            this.flags = Intent.FLAG_GRANT_READ_URI_PERMISSION
        }
        startActivity(intent)
    }

    // 25: it.flags inside also, and a class property named flags
    fun alsoItFlags(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND).also {
            it.putExtra(Intent.EXTRA_STREAM, uri)
            it.flags = Intent.FLAG_GRANT_READ_URI_PERMISSION
        }
        startActivity(intent)
    }

    // 26: unqualified action/flags with an outer class property of the same name, outside a scope
    fun outerProps(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        flags = Intent.FLAG_GRANT_READ_URI_PERMISSION
        action = Intent.ACTION_VIEW
        startActivity(intent)
    }

    // 27: nested apply of another intent inside the tracked apply
    fun nestedOtherApply(uri: Uri, other: Intent) {
        val intent = Intent(Intent.ACTION_SEND).apply {
            other.apply {
                putExtra(Intent.EXTRA_STREAM, uri)
            }
        }
        startActivity(intent)
    }

    // 28: nested let shadowing it
    fun nestedLet(uri: Uri) {
        Intent(Intent.ACTION_SEND).let {
            Intent().let { it.putExtra(Intent.EXTRA_STREAM, uri) }
            startActivity(it)
        }
    }

    // 29: also with named lambda parameter
    fun alsoNamed(uri: Uri) {
        Intent(Intent.ACTION_SEND).also { x ->
            x.putExtra(Intent.EXTRA_STREAM, uri)
            startActivity(x)
        }
    }

    // 30: callable reference launch
    fun callableRef(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.let(::startActivity)
    }

    // 31: other package's apply
    fun otherApply(uri: Uri) {
        val intent = with(other.pkg.OtherConsts) { Intent(Intent.ACTION_SEND) }
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 32: cloneFilter result launched
    fun cloneFilter(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent.cloneFilter())
    }

    // 33: clone cast
    fun cloneCast(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent.clone() as Intent)
    }

    // 34: copy constructor, payload on the original after the copy
    fun copyThenPayload(uri: Uri) {
        val a = Intent(Intent.ACTION_SEND)
        val b = Intent(a)
        a.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(b)
    }

    // 35: (String, Uri) constructor
    fun actionUriCtor(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND, uri)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 36: Context constructor (skipped)
    fun contextCtor(uri: Uri) {
        val intent = Intent(this, Adversarial::class.java)
        intent.action = Intent.ACTION_SEND
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 37: infix to (pair)
    fun infixPair(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        val p = intent to 1
        startActivity(intent)
    }

    // 38: string template use
    fun templateUse(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        val s = "$intent"
        startActivity(intent)
    }

    // 39: equality comparison
    fun equality(uri: Uri, o: Any) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        if (intent == o) return
        startActivity(intent)
    }

    // 40: lambda returning the intent
    fun lambdaReturn(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        val f = { intent }
        startActivity(intent)
    }

    // 41: run returning intent value
    fun runValue(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        val j = run { intent }
        j.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(j)
    }

    // 42: local function launching
    fun localFun(uri: Uri) {
        fun go() {
            val intent = Intent(Intent.ACTION_SEND)
            intent.putExtra(Intent.EXTRA_STREAM, uri)
            startActivity(intent)
        }
        go()
    }

    // 43: anonymous object
    fun anonObject(uri: Uri) {
        val r = object : Runnable {
            override fun run() {
                val intent = Intent(Intent.ACTION_SEND)
                intent.putExtra(Intent.EXTRA_STREAM, uri)
                startActivity(intent)
            }
        }
        r.run()
    }

    // 44: property initializer lambda (no enclosing method)
    val runnableProp = Runnable {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, Uri.EMPTY)
        startActivity(intent)
    }

    // 45: default parameter value
    fun defaultParam(uri: Uri, i: Intent = Intent(Intent.ACTION_SEND)) {
        i.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(i)
    }

    // 46: @SuppressLint
    @SuppressLint("MissingExplicitUriGrant")
    fun suppressedLint(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 47: @Suppress
    @Suppress("MissingExplicitUriGrant")
    fun suppressedKotlin(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 48: noinspection comment
    fun noinspection(uri: Uri) {
        //noinspection MissingExplicitUriGrant
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(intent)
    }

    // 49: getActivities with array
    fun getActivities(ctx: Context, uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        PendingIntent.getActivities(ctx, 0, arrayOf(intent), PendingIntent.FLAG_IMMUTABLE)
    }

    // 50: both actions, capture payload, write flag only
    fun bothActions(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.setAction(MediaStore.ACTION_IMAGE_CAPTURE)
        intent.putExtra(MediaStore.EXTRA_OUTPUT, uri)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
        startActivity(intent)
    }

    // 51: safe-call property assignment
    fun safeAssign(uri: Uri) {
        val intent: Intent? = Intent(Intent.ACTION_SEND)
        intent?.putExtra(Intent.EXTRA_STREAM, uri)
        intent?.flags = Intent.FLAG_GRANT_READ_URI_PERMISSION
        startActivity(intent)
    }

    // 52: chained result launch through also
    fun chainAlso(uri: Uri) {
        Intent(Intent.ACTION_SEND).putExtra(Intent.EXTRA_STREAM, uri).also { startActivity(it) }
    }

    // 53: when-branch alias
    fun whenAlias(uri: Uri, k: Int) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        val j = when (k) {
            1 -> intent
            else -> Intent()
        }
        startActivity(j)
    }

    // 54: negative / inv flags
    fun invFlags(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION.inv())
        startActivity(intent)
    }

    // 55: shl flags
    fun shlFlags(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(1 shl 28)
        startActivity(intent)
    }

    // 56: local val flag shadowing a class property
    fun localValShadow(uri: Uri) {
        val flags = Intent.FLAG_ACTIVITY_NEW_TASK
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.addFlags(flags)
        startActivity(intent)
    }

    // 57: apply with local var named flags outside lambda
    fun applyLocalFlags(uri: Uri) {
        var flags = 0
        val intent = Intent(Intent.ACTION_SEND).apply {
            putExtra(Intent.EXTRA_STREAM, uri)
            flags = Intent.FLAG_GRANT_READ_URI_PERMISSION
        }
        startActivity(intent)
    }

    // 58: putExtras(bundle) only
    fun putExtrasOnly(uri: Uri, b: android.os.Bundle) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtras(b)
        startActivity(intent)
    }

    // 59: generic helper launching via inline reified
    fun genericHelper(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        launchIt(intent)
    }

    fun <T : Intent> launchIt(t: T) {
        startActivity(t)
    }

    // 60: tracked used in a vararg spread
    fun spread(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        startActivities(arrayOf(*arrayOf(intent)))
    }
}

// 61: extension function receiver this
fun Activity.extShare(uri: Uri) {
    val intent = Intent(Intent.ACTION_SEND)
    intent.putExtra(Intent.EXTRA_STREAM, uri)
    startActivity(intent)
}

// 62: star import of other package (apply shadow)
fun shadowApply(a: Activity, uri: Uri) {
    val intent = Intent(Intent.ACTION_SEND)
    intent.putExtra(Intent.EXTRA_STREAM, uri)
    a.startActivity(intent)
}

// 63: top-level property getter
val Activity.shareProp: Unit
    get() {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, Uri.EMPTY)
        startActivity(intent)
    }

// 64: top-level run (no implicit receiver) returning the intent
fun topRun(a: Activity, uri: Uri) {
    val intent = Intent(Intent.ACTION_SEND)
    val j = run { intent }
    j.putExtra(Intent.EXTRA_STREAM, uri)
    a.startActivity(j)
}

// 65: extension-receiver run returning the intent
fun Activity.extRun(uri: Uri) {
    val intent = Intent(Intent.ACTION_SEND)
    val j = run { intent }
    j.putExtra(Intent.EXTRA_STREAM, uri)
    startActivity(j)
}

class More : Activity() {
    // 66: let with the class as implicit receiver
    fun classLet(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        val j = let { intent }
        j.putExtra(Intent.EXTRA_STREAM, uri)
        startActivity(j)
    }

    // 67: when-branch with the instance itself
    fun whenInstance(uri: Uri, k: Int) {
        val j = when (k) {
            1 -> Intent(Intent.ACTION_SEND).putExtra(Intent.EXTRA_STREAM, uri)
            else -> Intent()
        }
        startActivity(j)
    }

    // 68: when-branch block ending in a reference
    fun whenBlockRef(uri: Uri, k: Int) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        val j = when (k) {
            1 -> {
                println()
                intent
            }
            else -> Intent()
        }
        startActivity(j)
    }

    // 69: when-branch parenthesized reference
    fun whenParenRef(uri: Uri, k: Int) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        val j = when (k) {
            1 -> (intent)
            else -> Intent()
        }
        startActivity(j)
    }

    // 70: run inside a tracked apply (implicit receiver is the lambda's)
    fun runInApply(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND).apply {
            run { putExtra(Intent.EXTRA_STREAM, uri) }
        }
        startActivity(intent)
    }

    // 71: let inside a tracked apply
    fun letInApply(uri: Uri) {
        Intent(Intent.ACTION_SEND).apply {
            putExtra(Intent.EXTRA_STREAM, uri)
            let { startActivity(it) }
        }
    }

    // 72: run inside an object literal method
    fun objApply(uri: Uri) {
        val r = object : Runnable {
            override fun run() {
                val intent = Intent(Intent.ACTION_SEND)
                intent.putExtra(Intent.EXTRA_STREAM, uri)
                val j = run { intent }
                startActivity(j)
            }
        }
        r.run()
    }

    // 73: if-expression with the reference in a block
    fun ifBlockRef(uri: Uri, b: Boolean) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        val j = if (b) { println(); intent } else Intent()
        startActivity(j)
    }

    // 74: try-expression alias
    fun tryAlias(uri: Uri) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        val j = try { intent } catch (e: Exception) { Intent() }
        startActivity(j)
    }

    // 75: takeIf then let
    fun takeIfAlias(uri: Uri, b: Boolean) {
        val intent = Intent(Intent.ACTION_SEND)
        intent.putExtra(Intent.EXTRA_STREAM, uri)
        intent.takeIf { b }?.let { startActivity(it) }
    }
}
