package test

import androidx.work.OneTimeWorkRequest
import androidx.work.WorkContinuation
import androidx.work.WorkManager
import androidx.work.WorkManager as WM

typealias Cont = WorkContinuation

class WorkAdv(private val wm: WorkManager, private val nwm: WorkManager?) {
    val getter: WorkContinuation
        get() = wm.beginWith(listOf())

    fun exprBody(w: OneTimeWorkRequest) = wm.beginWith(w)
    fun exprBodyChain(w: OneTimeWorkRequest): Cont = wm.beginWith(w).then(w)

    fun scopes(w: OneTimeWorkRequest) {
        wm.beginWith(w).let { it.enqueue() }
        wm.beginWith(w).run { enqueue() }
        with(wm.beginWith(w)) { enqueue() }
        wm.beginWith(w).also { it.then(w) }
        wm.beginWith(w).apply { then(w).enqueue() }
    }

    fun nullable(w: OneTimeWorkRequest) {
        nwm?.beginWith(w)?.enqueue()
        nwm?.beginWith(w)
        val c = nwm?.beginWith(w) ?: return
        c.enqueue()
    }

    fun branches(w: OneTimeWorkRequest, flag: Boolean) {
        val c = wm.beginWith(w)
        if (flag) c.enqueue()
        val d: Cont = wm.beginWith(w)
        try {
            d.enqueue()
        } finally {
        }
        val e = if (flag) wm.beginWith(w) else wm.beginWith(w).then(w)
        e.enqueue()
        val f = when (flag) {
            true -> wm.beginWith(w)
            false -> wm.beginWith(w)
        }
        println(f)
    }

    fun lambdas(w: OneTimeWorkRequest, xs: List<Int>) {
        val c = wm.beginWith(w)
        xs.forEach { c.enqueue() }
        val g = { wm.beginWith(w) }
        g()
        xs.map { wm.beginWith(w) }
        xs.forEach { wm.beginWith(w) }
        val ref = wm.beginWith(w)
        val en = ref::enqueue
        en()
    }

    fun aliasImport(w: OneTimeWorkRequest, m: WM) {
        m.beginWith(w)
        val x = m.beginWith(w)
        val y = x
        y.enqueue()
    }

    fun local(w: OneTimeWorkRequest) {
        fun inner() = wm.beginWith(w)
        inner().enqueue()
    }
}
