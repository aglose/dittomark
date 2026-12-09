package test.pkg

import android.annotation.SuppressLint
import androidx.annotation.AnyThread
import androidx.annotation.MainThread
import androidx.annotation.UiThread
import androidx.annotation.WorkerThread

class InterprocBasic {
    // Direct 1-hop: UiThread -> WorkerThread (check if reported by interprocedural!)
    @UiThread
    fun directUiToWorker() {
        workerLeaf()
    }

    // 2-hop: UiThread -> mid -> WorkerThread
    @UiThread
    fun twoHopUiToWorker() {
        midToWorker()
    }

    fun midToWorker() {
        workerLeaf()
    }

    @WorkerThread
    fun workerLeaf() {}

    // Reverse 2-hop: WorkerThread -> mid -> UiThread
    @WorkerThread
    fun twoHopWorkerToUi() {
        midToUi()
    }

    fun midToUi() {
        uiLeaf()
    }

    @UiThread
    fun uiLeaf() {}

    // Safe: same thread
    @UiThread
    fun safeUiToUi() {
        midToUi()
    }

    @WorkerThread
    fun safeWorkerToWorker() {
        midToWorker()
    }

    // Check MainThread (does WrongThreadInterprocedural check MainThread?)
    @MainThread
    fun mainToWorker() {
        midToWorker()
    }

    // Check AnyThread
    @AnyThread
    fun anyToWorker() {
        midToWorker()
    }

    // Lambda flow
    @UiThread
    fun lambdaViolation() {
        runBlock { workerLeaf() }
    }

    fun runBlock(block: () -> Unit) {
        block()
    }

    // Annotated parameter
    fun callParamOnUi(@UiThread r: () -> Unit) {
        r()
    }

    fun passWorkerLambda() {
        callParamOnUi { workerLeaf() }
    }

    // Suppressed
    @SuppressLint("WrongThreadInterprocedural")
    @UiThread
    fun suppressed() {
        midToWorker()
    }

    companion object {
        @UiThread
        fun companionEntry() {
            InterprocBasic().midToWorker()
        }
    }
}

@UiThread
class UiAnnotatedClass {
    fun entry() {
        InterprocBasic().midToWorker()
    }
}

fun topLevelMid() {
    InterprocBasic().workerLeaf()
}

@UiThread
fun topLevelUi() {
    topLevelMid()
}
