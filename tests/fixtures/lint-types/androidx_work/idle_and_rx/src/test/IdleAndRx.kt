package test

import android.annotation.SuppressLint
import android.content.Context
import androidx.work.Constraints
import androidx.work.Constraints.Builder
import androidx.work.Data
import androidx.work.RxWorker
import androidx.work.WorkerParameters
import io.reactivex.Single

const val ENABLED = true
const val DISABLED = false

class CustomBuilder {
    fun setRequiresDeviceIdle(b: Boolean): CustomBuilder = this
    fun setRequiresCharging(b: Boolean): CustomBuilder = this
}

class FakeWorker {
    fun setProgress(d: Data) {}
}

class MyRxWorker(ctx: Context, params: WorkerParameters) : RxWorker(ctx, params) {
    override fun createWork(): Single<Result> {
        setProgress(Data.EMPTY)
        this.setProgress(Data.EMPTY)
        setCompletableProgress(Data.EMPTY)
        return Single.just(Result.success())
    }

    @SuppressLint("UseRxSetProgress2")
    fun suppressed() {
        setProgress(Data.EMPTY)
    }
}

fun externalRxCall(w: MyRxWorker, fake: FakeWorker) {
    w.setProgress(Data.EMPTY)
    w.setCompletableProgress(Data.EMPTY)
    fake.setProgress(Data.EMPTY)
}

fun idlePositive() {
    val c1 = Constraints.Builder()
        .setRequiresDeviceIdle(true)
        .setRequiresCharging(true)
        .build()

    val c2 = Constraints.Builder()
        .setRequiresCharging(true)
        .setRequiresDeviceIdle(true)
        .build()

    val b = Constraints.Builder()
    b.setRequiresDeviceIdle(ENABLED)
    b.setRequiresCharging(ENABLED)

    Constraints.Builder().apply {
        setRequiresDeviceIdle(true)
        setRequiresCharging(true)
    }

    val c3 = Builder().setRequiresDeviceIdle(true).setRequiresCharging(true).build()
}

fun idleNegative(flag: Boolean) {
    val ok1 = Constraints.Builder().setRequiresDeviceIdle(true).setRequiresCharging(false).build()
    val ok2 = Constraints.Builder().setRequiresDeviceIdle(DISABLED).setRequiresCharging(true).build()
    val ok3 = Constraints.Builder().setRequiresDeviceIdle(flag).setRequiresCharging(true).build()

    // Different builder identifiers
    val b1 = Constraints.Builder()
    val b2 = Constraints.Builder()
    b1.setRequiresDeviceIdle(true)
    b2.setRequiresCharging(true)

    // Unrelated builder
    CustomBuilder().setRequiresDeviceIdle(true).setRequiresCharging(true)
}

@SuppressLint("IdleBatteryChargingConstraints")
fun idleSuppressed() {
    Constraints.Builder().setRequiresDeviceIdle(true).setRequiresCharging(true).build()
}
