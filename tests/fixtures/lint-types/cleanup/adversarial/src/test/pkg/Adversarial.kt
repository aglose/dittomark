package test.pkg

import android.app.Fragment
import android.app.FragmentManager
import android.app.FragmentTransaction
import android.content.ContentResolver
import android.content.Context
import android.content.SharedPreferences
import android.content.res.TypedArray
import android.database.Cursor
import android.database.sqlite.SQLiteDatabase
import android.net.Uri
import android.os.Parcel
import android.util.AttributeSet
import android.view.MotionEvent
import android.view.VelocityTracker
import android.content.SharedPreferences.Editor as Ed

typealias Prefs = SharedPreferences
typealias PrefEditor = SharedPreferences.Editor
typealias Tx = FragmentTransaction

class Holder(val c: Cursor)

fun Cursor.use(n: Int): Int = n + count

fun SharedPreferences.Editor.commit(flag: Boolean) {
    if (flag) commit() else apply()
}

class Adversarial(
    private val context: Context,
    private val prefs: Prefs,
    private val nullablePrefs: SharedPreferences?,
    private val db: SQLiteDatabase,
    private val resolver: ContentResolver,
    private val fm: FragmentManager,
    private val fragment: Fragment,
    private val uri: Uri,
    private val attrs: AttributeSet,
) {
    private var field: Cursor? = null
    private val tracker = VelocityTracker.obtain()
    private val trackerGetter: VelocityTracker
        get() = VelocityTracker.obtain()

    init {
        val p = Parcel.obtain()
        p.writeInt(1)
    }

    companion object {
        fun make(): Parcel = Parcel.obtain()
        val shared = Parcel.obtain()
        fun leak() {
            val p = Parcel.obtain()
            p.writeInt(2)
        }
    }

    inner class Inner {
        fun leakInner() {
            val e = prefs.edit()
            e.putInt("x", 1)
        }
        fun okInner() {
            prefs.edit().putInt("x", 1).apply()
        }
    }

    class Nested(private val p: SharedPreferences) {
        fun leakNested() {
            p.edit()
        }
    }

    // ---- prefs ----
    fun typealiasEditor() {
        val e: PrefEditor = prefs.edit()
        e.putInt("a", 1)
        val e2: Ed = prefs.edit()
        e2.apply()
    }

    fun withScope() {
        with(prefs) {
            edit().putInt("a", 1).apply()
        }
        with(prefs) {
            edit().putInt("a", 1)
        }
        prefs.run { edit().putInt("b", 2) }
    }

    fun letAndRun() {
        prefs.edit().let { it.putInt("a", 1); it.apply() }
        prefs.edit().run { putInt("a", 1); commit() }
        prefs.edit().also { it.putInt("a", 1) }.apply()
        prefs.edit().takeIf { true }?.apply()
    }

    fun safeAndElvis() {
        nullablePrefs?.edit()?.putInt("a", 1)?.apply()
        nullablePrefs?.edit()?.putInt("a", 1)
        val e = nullablePrefs?.edit() ?: return
        e.apply()
        val e3 = nullablePrefs?.edit() ?: return
        e3.putInt("x", 3)
    }

    fun copies() {
        val a = prefs.edit()
        val b = a
        b.apply()
        val c: SharedPreferences.Editor
        c = prefs.edit()
        c.commit()
    }

    fun lambdaCommit(items: List<Int>) {
        val e = prefs.edit()
        items.forEach { e.putInt("k$it", it) }
        items.forEach { _ -> e.apply() }
        val e2 = prefs.edit()
        val later = { e2.apply() }
        later()
    }

    fun branches(flag: Boolean, n: Int) {
        val e = prefs.edit()
        if (flag) e.apply() else e.commit()
        val e2 = prefs.edit()
        when (n) {
            1 -> e2.apply()
            else -> {}
        }
        val e3 = prefs.edit()
        try {
            e3.putInt("a", 1)
        } finally {
            e3.apply()
        }
        val e4 = prefs.edit()
        if (flag) return
        e4.apply()
    }

    fun extensionSameName(flag: Boolean) {
        val e = prefs.edit()
        e.commit(flag)
        prefs.edit().commit(true)
    }

    fun commitUses(flag: Boolean): Any {
        prefs.edit().commit()
        prefs.edit().putInt("a", 1).commit().also { }
        val x = run { prefs.edit().commit() }
        if (flag) {
            prefs.edit().commit()
        } else prefs.edit().commit()
        try {
            prefs.edit().commit()
        } catch (t: Throwable) {
            prefs.edit().commit()
        }
        listOf(1).forEach { prefs.edit().putInt("x", it).commit() }
        listOf(1).map { prefs.edit().putInt("x", it).commit() }
        prefs.edit().commit() as Any
        prefs.edit()?.commit()
        (prefs.edit().commit())
        return x
    }

    fun commitInWhen(n: Int) {
        when (n) {
            1 -> prefs.edit().commit()
            2 -> { prefs.edit().commit() }
            else -> Unit
        }
        val r = when (n) { 1 -> prefs.edit().commit() else -> false }
        println(r)
    }

    // ---- transactions ----
    fun tx(flag: Boolean) {
        fm.beginTransaction().apply { add(0, fragment) }.commit()
        with(fm.beginTransaction()) {
            add(0, fragment)
            commit()
        }
        fm.beginTransaction().also { it.add(0, fragment) }.let { it.commit() }
        val t: Tx = fm.beginTransaction()
        if (flag) t.commit() else t.commitNow()
        run { fm.beginTransaction() }.commit()
        val t2 = fm.beginTransaction()
        t2.add(0, fragment)
        if (flag) return
        t2.commit()
        fm.beginTransaction().apply { add(0, fragment) }
        fm.beginTransaction().run { add(0, fragment) }
    }

    fun txEscape(): FragmentTransaction = fm.beginTransaction()
    fun txEscape2() = fm.beginTransaction().add(0, fragment)
    fun txLambda() = listOf(1).map { fm.beginTransaction() }

    // ---- recycle ----
    fun typedArrays(ids: IntArray) {
        val a = context.obtainStyledAttributes(attrs, ids)
        a.use { it.getInt(0, 0) }
        context.obtainStyledAttributes(attrs, ids).let {
            try {
                it.getInt(0, 0)
            } finally {
                it.recycle()
            }
        }
        val b: TypedArray = context.obtainStyledAttributes(ids)
        b.getInt(0, 0)
        context.obtainStyledAttributes(ids).apply { recycle() }
        context.resources.obtainAttributes(attrs, ids).also { it.recycle() }
        context.obtainStyledAttributes(ids)
    }

    fun cursors(): Cursor? {
        db.rawQuery("x", null)?.use { it.count }
        db.query("t", null, null, null, null, null, null)?.close()
        val c = resolver.query(uri, null, null, null, null) ?: return null
        c.close()
        val c2 = resolver.query(uri, null, null, null, null)
        c2?.let { it.close() }
        val c3 = db.rawQuery("x", null)
        with(c3) { close() }
        val c4 = db.rawQuery("x", null)
        c4.use(3)
        val c5 = db.rawQuery("x", null)
        Holder(c5)
        field = db.rawQuery("x", null)
        this.field = db.rawQuery("y", null)
        val c6 = db.rawQuery("x", null)
        val arr = arrayOf(c6)
        println(arr)
        val c7 = db.rawQuery("x", null)
        if (c7.count > 0) {
            c7.close()
        }
        val c8 = db.rawQuery("x", null)
        if (c8.count == 0) return null
        c8.close()
        return db.rawQuery("z", null)
    }

    fun motion(ev: MotionEvent) {
        MotionEvent.obtain(ev).also { dispatch(it) }
        val m = MotionEvent.obtain(ev)
        dispatch(m)
        val m2 = MotionEvent.obtain(ev)
        m2.action
        val m3 = MotionEvent.obtainNoHistory(ev)
        m3.recycle()
        val f = { MotionEvent.obtain(ev) }
        f()
        fun local() {
            val p = Parcel.obtain()
            p.writeInt(1)
        }
        local()
    }

    private fun dispatch(e: MotionEvent) {}

    fun streams() {
        resolver.openInputStream(uri)?.use { it.read() }
        resolver.openInputStream(uri)?.bufferedReader()?.readText()
        val s = resolver.openInputStream(uri)
        s?.read()
        resolver.openOutputStream(uri)?.close()
    }
}
