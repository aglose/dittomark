package test.pkg

import android.content.Context
import androidx.work.WorkerParameters

private class ViaOtherFile(c: Context, p: WorkerParameters) : AbstractWorker(c, p) {
    override suspend fun doWork(): Result = Result.success()
}

private class NotAWorker : Runnable {
    override fun run() {}
}

private object NotAWorkerEither
