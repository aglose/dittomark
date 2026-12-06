package test

import android.annotation.SuppressLint
import androidx.work.ExistingWorkPolicy
import androidx.work.OneTimeWorkRequest
import androidx.work.WorkContinuation
import androidx.work.WorkManager

class FakeManager {
    fun beginWith(x: Int): FakeManager = this
    fun then(x: Int): FakeManager = this
    fun combine(xs: List<FakeManager>): FakeManager = this
}

class Holder {
    var saved: WorkContinuation? = null

    fun positiveCases(wm: WorkManager, w1: OneTimeWorkRequest, w2: OneTimeWorkRequest) {
        // Statement without local var
        wm.beginWith(w1)
        // Local var without enqueue
        val c1 = wm.beginWith(w1)
        // Unique work without enqueue
        val u1 = wm.beginUniqueWork("u", ExistingWorkPolicy.KEEP, w1)
        // Chained then: beginWith is consumed by then, only then is reported with var name
        val chain = wm.beginWith(w1).then(w2)
        // Standalone combine not enqueued
        val c2 = wm.beginWith(w1)
        val comb = WorkContinuation.combine(listOf(c2))
        // Storing in field does not enqueue
        saved = wm.beginWith(w1)
        // Unqualified inside with(wm)
        with(wm) {
            val inner = beginWith(w1)
        }
    }

    fun returningAny(wm: WorkManager, w1: OneTimeWorkRequest): Any {
        return wm.beginWith(w1)
    }

    fun negativeCases(wm: WorkManager, w1: OneTimeWorkRequest, w2: OneTimeWorkRequest, fake: FakeManager) {
        wm.beginWith(w1).enqueue()
        wm.beginWith(w1).then(w2).enqueue()
        wm.beginUniqueWork("u", ExistingWorkPolicy.REPLACE, w1).enqueue()

        val c = wm.beginWith(w1)
        c.enqueue()

        val cAlso = wm.beginWith(w1)
        cAlso.also { it.enqueue() }

        val cApply = wm.beginWith(w1)
        cApply.apply { enqueue() }

        val a = wm.beginWith(w1)
        val b = wm.beginWith(w2)
        val list = mutableListOf<WorkContinuation>()
        list.add(a)
        list.add(b)
        WorkContinuation.combine(list).enqueue()

        val d = wm.beginWith(w1)
        val wrapped = listOf(d)
        WorkContinuation.combine(wrapped).enqueue()

        // Unrelated class
        fake.beginWith(1).then(2)
    }

    fun returnsContinuationExplicit(wm: WorkManager, w1: OneTimeWorkRequest): WorkContinuation {
        return wm.beginWith(w1)
    }

    fun returnsContinuationInferred(wm: WorkManager, w1: OneTimeWorkRequest) = wm.beginWith(w1)

    @SuppressLint("EnqueueWork")
    fun suppressed(wm: WorkManager, w1: OneTimeWorkRequest) {
        val s = wm.beginWith(w1)
    }
}
