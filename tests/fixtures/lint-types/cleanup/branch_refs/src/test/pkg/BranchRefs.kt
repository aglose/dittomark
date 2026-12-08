package test.pkg

import android.app.FragmentManager
import android.content.SharedPreferences

// How lint's DataFlowAnalyzer tracks a value through if / when / try branches and scope calls
// without an explicit receiver.
class BranchRefs(private val prefs: SharedPreferences, private val fm: FragmentManager) {
    fun ifDirectRef(c: Boolean) {
        val x = prefs.edit()
        val e = if (c) x else null
        e?.apply()
    }

    fun ifBlockRef(c: Boolean) {
        val e = if (c) { val x = prefs.edit(); x } else null
        e?.apply()
    }

    fun ifBlockInstance(c: Boolean) {
        val e = if (c) { println(); prefs.edit() } else null
        e?.apply()
    }

    fun whenRef(k: Int) {
        val x = prefs.edit()
        val e = when (k) {
            1 -> x
            else -> null
        }
        e?.apply()
    }

    fun whenParenRef(k: Int) {
        val x = prefs.edit()
        val e = when (k) {
            1 -> (x)
            else -> null
        }
        e?.apply()
    }

    fun whenInstance(k: Int) {
        val e = when (k) {
            1 -> prefs.edit()
            else -> null
        }
        e?.apply()
    }

    fun tryRef() {
        val e = try { val x = prefs.edit(); x } catch (t: Throwable) { null }
        e?.apply()
    }

    fun tryInstance() {
        val e = try { prefs.edit() } catch (t: Throwable) { null }
        e?.apply()
    }

    fun txWhenRef(k: Int) {
        val x = fm.beginTransaction()
        val t = when (k) {
            1 -> x
            else -> null
        }
        t?.commit()
    }

    fun classRun() {
        val x = prefs.edit()
        val e = run { x }
        e.apply()
    }

    fun classLet() {
        val x = prefs.edit()
        val e = let { x }
        e.apply()
    }
}

fun topRun(prefs: SharedPreferences) {
    val x = prefs.edit()
    val e = run { x }
    e.apply()
}

fun SharedPreferences.extRun() {
    val x = edit()
    val e = run { x }
    e.apply()
}
