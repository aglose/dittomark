package test.pkg

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.ListenableWorker
import androidx.work.Worker
import androidx.work.WorkerParameters

private class PrivateWorker(c: Context, p: WorkerParameters) : Worker(c, p) {
    override fun doWork(): Result = Result.success()
}

internal class InternalWorker(c: Context, p: WorkerParameters) : CoroutineWorker(c, p) {
    override suspend fun doWork(): Result = Result.success()
}

class PublicWorker(c: Context, p: WorkerParameters) : CoroutineWorker(c, p) {
    override suspend fun doWork(): Result = Result.success()
}

abstract class AbstractWorker(c: Context, p: WorkerParameters) : CoroutineWorker(c, p)

private class FromAbstract(c: Context, p: WorkerParameters) : AbstractWorker(c, p) {
    override suspend fun doWork(): Result = Result.success()
}

class Outer {
    private class NestedPrivate(c: Context, p: WorkerParameters) : Worker(c, p) {
        override fun doWork(): Result = Result.success()
    }
    protected class NestedProtected(c: Context, p: WorkerParameters) : Worker(c, p) {
        override fun doWork(): Result = Result.success()
    }
    class NestedPublic(c: Context, p: WorkerParameters) : Worker(c, p) {
        override fun doWork(): Result = Result.success()
    }
    inner class InnerW(c: Context, p: WorkerParameters) : Worker(c, p) {
        override fun doWork(): Result = Result.success()
    }
}

private class Wrapper {
    class InPrivate(c: Context, p: WorkerParameters) : Worker(c, p) {
        override fun doWork(): Result = Result.success()
    }
}
