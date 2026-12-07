package test.pkg

import android.app.Fragment
import android.app.FragmentManager
import android.app.FragmentTransaction
import android.content.SharedPreferences
import android.os.Parcel
import android.view.VelocityTracker

fun topMake(): Parcel = Parcel.obtain()
fun topMake2() = Parcel.obtain()
fun topChain(fm: FragmentManager, f: Fragment) = fm.beginTransaction().add(0, f)
fun topEditChain(p: SharedPreferences) = p.edit().putInt("a", 1)
fun topLambda(fm: FragmentManager) = listOf(1).map { fm.beginTransaction() }

object Obj {
    fun make(): Parcel = Parcel.obtain()
}

class ExprBody(private val fm: FragmentManager, private val f: Fragment, private val p: SharedPreferences) {
    val tracker: VelocityTracker
        get() = VelocityTracker.obtain()
    val tracker2: VelocityTracker
        get() {
            return VelocityTracker.obtain()
        }

    fun make(): Parcel = Parcel.obtain()
    fun chain(): FragmentTransaction = fm.beginTransaction().add(0, f)
    fun chainEdit() = p.edit().putInt("a", 1)
    fun ifBody(flag: Boolean) = if (flag) Parcel.obtain() else null
    fun lambdaBody() = run { Parcel.obtain() }
    fun lambdaInList() = listOf(1).map { Parcel.obtain() }
    fun lambdaLast(): List<Parcel> {
        return listOf(1).map { Parcel.obtain() }
    }
    fun lambdaForEach() {
        listOf(1).forEach { Parcel.obtain() }
    }
    fun lambdaForEachEdit() {
        listOf(1).forEach { p.edit() }
    }
    fun lambdaVal() {
        val g = { Parcel.obtain() }
        g()
    }
    fun lambdaValEdit() {
        val g = { p.edit().putInt("a", 1) }
        g()
    }

    companion object {
        fun make(): Parcel = Parcel.obtain()
        fun make2() = Parcel.obtain()
    }
}
